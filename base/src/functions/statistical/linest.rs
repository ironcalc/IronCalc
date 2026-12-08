use crate::cast::calc_result_to_array_node;
use crate::expressions::parser::ArrayNode;
use crate::expressions::types::CellReferenceIndex;
use crate::{
    calc_result::CalcResult, expressions::parser::Node, expressions::token::Error, model::Model,
};

// ─── Least squares solver ────────────────────────────────────────────────────

/// A column is removed from the model as collinear when what is left of it, once the
/// columns chosen before it are taken out, is at most this fraction of its own size.
const COLLINEARITY_TOLERANCE: f64 = 5e-7;

/// Least squares solution of D·β ≈ y.
struct LeastSquares {
    /// Coefficient of each column of D, 0 for the columns not in the model
    beta: Vec<f64>,
    /// (D'D)⁻¹ over the columns in the model, 0 in the rows and columns of the others
    inverse: Vec<Vec<f64>>,
    /// Number of columns in the model (degrees of freedom)
    kept: usize,
    /// Residual sum of squares
    ss_res: f64,
}

/// Solves the least squares problem with a Householder QR decomposition of the design
/// matrix, given by its `columns`:
/// * With `intercept_first` the first column (the intercept) always goes first. After that
///   the column with the largest part left goes next (column pivoting).
/// * A column whose part left is at most `COLLINEARITY_TOLERANCE` times its own size
///   (`sizes`) is removed: its coefficient and its standard error are 0 and it does not
///   count in the degrees of freedom.
/// * A column of size 0 (all zeros, or constant once centered) is never removed.
//    It stays in the model with coefficient 0, counts in the degrees of freedom and
///   takes a component of y into the regression sum of squares.
fn least_squares(
    mut columns: Vec<Vec<f64>>,
    sizes: &[f64],
    mut y: Vec<f64>,
    intercept_first: bool,
) -> LeastSquares {
    let n = y.len();
    let k = columns.len();
    let mut remaining: Vec<usize> = (0..k).collect();
    // Columns in the order they enter the decomposition: order[t] is the column of row t of R
    let mut order: Vec<usize> = Vec::with_capacity(k);

    for row in 0..n {
        let part_left = |column: &[f64]| norm(&column[row..]);
        let next = if intercept_first && row == 0 {
            0
        } else {
            remaining.retain(|&j| {
                let size = sizes[j];
                !(size > 0.0 && part_left(&columns[j]) <= COLLINEARITY_TOLERANCE * size)
            });
            // The first column with the largest part left
            let mut best: Option<(usize, f64)> = None;
            for &j in &remaining {
                let left = part_left(&columns[j]);
                if best.is_none_or(|(_, best_left)| left > best_left) {
                    best = Some((j, left));
                }
            }
            match best {
                Some((j, _)) => j,
                None => break,
            }
        };
        remaining.retain(|&j| j != next);
        order.push(next);

        // Householder reflection H = I - 2vv'/v'v that zeroes columns[next] below `row`.
        // Taking the sign of 0 as negative, which matters for the constant columns.
        let s = norm(&columns[next][row..]);
        if s > 0.0 {
            let mut v = columns[next][row..].to_vec();
            v[0] += if v[0] > 0.0 { s } else { -s };
            let vv = dot(&v, &v);
            for column in columns.iter_mut().chain(std::iter::once(&mut y)) {
                let factor = 2.0 * dot(&v, &column[row..]) / vv;
                for (value, vi) in column[row..].iter_mut().zip(&v) {
                    *value -= factor * vi;
                }
            }
        }
        if remaining.is_empty() {
            break;
        }
    }

    // R is upper triangular: R[r][t] = columns[order[t]][r]. Columns with a zero on the
    // diagonal stay out of the solution.
    let kept = order.len();
    let pivots: Vec<usize> = (0..kept).filter(|&t| columns[order[t]][t] != 0.0).collect();
    let r = |row: usize, t: usize| columns[order[t]][row];

    // Back substitution R·β = Q'y
    let mut beta = vec![0.0; k];
    for (i, &t) in pivots.iter().enumerate().rev() {
        let rest: f64 = pivots[i + 1..]
            .iter()
            .map(|&u| r(t, u) * beta[order[u]])
            .sum();
        beta[order[t]] = (y[t] - rest) / r(t, t);
    }

    // R⁻¹ over the pivots, then (D'D)⁻¹ = R⁻¹R⁻ᵀ
    let m = pivots.len();
    let mut r_inverse = vec![vec![0.0; m]; m];
    for i in (0..m).rev() {
        let diagonal = r(pivots[i], pivots[i]);
        r_inverse[i][i] = 1.0 / diagonal;
        for c in i + 1..m {
            let sum: f64 = (i + 1..=c)
                .map(|u| r(pivots[i], pivots[u]) * r_inverse[u][c])
                .sum();
            r_inverse[i][c] = -sum / diagonal;
        }
    }
    let mut inverse = vec![vec![0.0; k]; k];
    for a in 0..m {
        for b in 0..m {
            inverse[order[pivots[a]]][order[pivots[b]]] =
                (0..m).map(|c| r_inverse[a][c] * r_inverse[b][c]).sum();
        }
    }

    LeastSquares {
        beta,
        inverse,
        kept,
        ss_res: y[kept.min(n)..].iter().map(|v| v * v).sum(),
    }
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

fn norm(a: &[f64]) -> f64 {
    dot(a, a).sqrt()
}

// ─── Data collection ─────────────────────────────────────────────────────────

struct RegressionData {
    /// Y values (n × 1)
    y: Vec<f64>,
    /// X matrix (n rows × p cols): one row per observation, one column per variable
    x: Vec<Vec<f64>>,
    /// Number of X columns
    p: usize,
    /// Layout of known_y's, used to read new_x's the same way
    orientation: Orientation,
    /// Number of columns of known_y's, the shape of the fitted values
    y_columns: usize,
}

/// Points where TREND and GROWTH predict, one row per observation.
struct PredictionPoints {
    observations: Vec<Vec<f64>>,
    /// Number of columns of the output array
    columns: usize,
}

/// Layout of known_y's, which decides how known_x's is read.
#[derive(Clone, Copy)]
enum Orientation {
    /// known_y's is a single column: each column of known_x's is a variable
    Column,
    /// known_y's is a single row: each row of known_x's is a variable
    Row,
    /// known_y's has several rows and columns: known_x's must have the same shape
    /// and is a single variable
    Grid,
}

impl Orientation {
    fn of(rows: usize, columns: usize) -> Orientation {
        if columns == 1 {
            Orientation::Column
        } else if rows == 1 {
            Orientation::Row
        } else {
            Orientation::Grid
        }
    }
}

impl<'a> Model<'a> {
    /// Collect Y and X data for regression functions.
    /// `x_arg`: None → auto-generate x = 1, 2, ..., n
    fn collect_regression_data(
        &mut self,
        y_arg: &Node,
        x_arg: Option<&Node>,
        cell: CellReferenceIndex,
    ) -> Result<RegressionData, CalcResult> {
        let y_matrix = self.collect_matrix_from_node(y_arg, cell)?;
        let y_rows = y_matrix.len();
        let y_columns = y_matrix.first().map_or(0, Vec::len);
        let orientation = Orientation::of(y_rows, y_columns);

        let y: Vec<f64> = y_matrix.into_iter().flatten().collect();
        let n = y.len();

        let x: Vec<Vec<f64>> = match non_empty_arg(x_arg) {
            // Auto-generate x = 1, 2, ..., n as a single variable
            None => (1..=n).map(|i| vec![i as f64]).collect(),
            Some(x_node) => {
                let x_matrix = self.collect_matrix_from_node(x_node, cell)?;
                match x_observations(x_matrix, orientation, y_rows, y_columns) {
                    Some(x) => x,
                    None => {
                        return Err(CalcResult::new_error(
                            Error::REF,
                            cell,
                            "Regression: known_x's does not match the shape of known_y's"
                                .to_string(),
                        ))
                    }
                }
            }
        };
        let p = x.first().map_or(0, Vec::len);

        Ok(RegressionData {
            y,
            x,
            p,
            orientation,
            y_columns,
        })
    }

    /// Collect the points where TREND and GROWTH predict.
    /// When new_x's is omitted they are the known_x's, and the output has the shape of known_y's.
    fn collect_prediction_points(
        &mut self,
        new_x_arg: Option<&Node>,
        data: RegressionData,
        cell: CellReferenceIndex,
    ) -> Result<PredictionPoints, CalcResult> {
        let new_x_node = match non_empty_arg(new_x_arg) {
            Some(node) => node,
            None => {
                return Ok(PredictionPoints {
                    observations: data.x,
                    columns: data.y_columns,
                })
            }
        };
        let new_x = self.collect_matrix_from_node(new_x_node, cell)?;
        let rows = new_x.len();
        let columns = new_x.first().map_or(0, Vec::len);

        let points = if data.p == 1 {
            // A single variable: predict every value and keep the shape of new_x's
            Some(PredictionPoints {
                observations: new_x.into_iter().flatten().map(|v| vec![v]).collect(),
                columns,
            })
        } else {
            // Several variables: new_x's is read in the same layout as known_x's
            match data.orientation {
                Orientation::Column => (columns == data.p).then_some(PredictionPoints {
                    observations: new_x,
                    columns: 1,
                }),
                Orientation::Row => (rows == data.p).then(|| PredictionPoints {
                    observations: transpose(&new_x),
                    columns,
                }),
                // known_x's in a grid is always a single variable
                Orientation::Grid => None,
            }
        };

        points.ok_or_else(|| {
            CalcResult::new_error(
                Error::REF,
                cell,
                "Regression: new_x's does not match the number of variables in known_x's"
                    .to_string(),
            )
        })
    }

    /// Collect all values from a node as a 2D matrix (rows × cols).
    /// Every value must be a number: returns #VALUE! for text, booleans
    /// and empty cells in known_y's, known_x's and new_x's.
    fn collect_matrix_from_node(
        &mut self,
        arg: &Node,
        cell: CellReferenceIndex,
    ) -> Result<Vec<Vec<f64>>, CalcResult> {
        match self.evaluate_node_in_context(arg, cell) {
            CalcResult::Range { left, right } => {
                let mut matrix = Vec::new();
                for row in left.row..=right.row {
                    let mut matrix_row = Vec::new();
                    for column in left.column..=right.column {
                        let value = self.evaluate_cell(CellReferenceIndex {
                            sheet: left.sheet,
                            row,
                            column,
                        });
                        match value {
                            CalcResult::Number(v) => matrix_row.push(v),
                            error @ CalcResult::Error { .. } => return Err(error),
                            _ => return Err(non_numeric_error(cell)),
                        }
                    }
                    matrix.push(matrix_row);
                }
                Ok(matrix)
            }
            CalcResult::Array(array) => {
                let mut matrix = Vec::new();
                for row in array {
                    let mut matrix_row = Vec::new();
                    for item in row {
                        match item {
                            ArrayNode::Number(v) => matrix_row.push(v),
                            ArrayNode::Error(error) => {
                                return Err(CalcResult::new_error(
                                    error,
                                    cell,
                                    "Regression: error in data array".to_string(),
                                ))
                            }
                            ArrayNode::Boolean(_) | ArrayNode::String(_) | ArrayNode::Empty => {
                                return Err(non_numeric_error(cell))
                            }
                        }
                    }
                    matrix.push(matrix_row);
                }
                Ok(matrix)
            }
            CalcResult::Number(n) => Ok(vec![vec![n]]),
            error @ CalcResult::Error { .. } => Err(error),
            _ => Err(non_numeric_error(cell)),
        }
    }
}

// ─── Regression core ─────────────────────────────────────────────────────────

/// Result of the core linear regression.
struct RegResult {
    /// Coefficients in output order: [β_p, β_{p-1}, ..., β_1, β_0]
    /// (last x column first, intercept last, or omitted if const=FALSE)
    coeffs: Vec<f64>,
    /// Standard errors in the same order (only if stats=TRUE)
    std_errors: Option<Vec<f64>>,
    r_squared: Option<f64>,
    se_y: Option<f64>,
    f_stat: Option<f64>,
    df_res: Option<f64>,
    ss_reg: Option<f64>,
    ss_res: Option<f64>,
}

/// Core linear regression for any number of predictors.
/// Design matrix columns: [1, x_1, x_2, ..., x_p] (or [x_1, ..., x_p] if !const_term).
fn linear_regression(
    y: &[f64],
    x: &[Vec<f64>],
    p: usize,
    const_term: bool,
    compute_stats: bool,
) -> Option<RegResult> {
    let n = y.len();
    let k = p + const_term as usize; // number of parameters

    if k == 0 {
        return None;
    }

    // With an intercept the x columns are centered on their means. That does not change the
    // fit, only the intercept (recovered below), and loses much less precision with values
    // like years or dates. A constant column is exactly 0 once centered.
    let raw_columns: Vec<Vec<f64>> = (0..p)
        .map(|j| x.iter().map(|row| row[j]).collect())
        .collect();
    let means: Vec<f64> = if const_term {
        raw_columns
            .iter()
            .map(|column| column.iter().sum::<f64>() / n as f64)
            .collect()
    } else {
        vec![0.0; p]
    };
    let x_columns: Vec<Vec<f64>> = raw_columns
        .into_iter()
        .zip(&means)
        .map(|(column, &mean)| {
            if !const_term {
                column
            } else if column.iter().all(|&v| v == column[0]) {
                vec![0.0; n]
            } else {
                column.iter().map(|v| v - mean).collect()
            }
        })
        .collect();
    let sizes: Vec<f64> = std::iter::repeat_n(0.0, const_term as usize)
        .chain(x_columns.iter().map(|column| norm(column)))
        .collect();
    let columns: Vec<Vec<f64>> = std::iter::repeat_n(vec![1.0; n], const_term as usize)
        .chain(x_columns)
        .collect();

    let solution = least_squares(columns, &sizes, y.to_vec(), const_term);
    // beta[0] = intercept of the centered model (if const), beta[1..] = β_1..β_p
    let beta = &solution.beta;

    // Intercept of the original model: β_0 = β_0c - Σ β_j·x̄_j, that is c·β with
    // c = [1, -x̄_1, ..., -x̄_p]
    let intercept_weights: Vec<f64> = std::iter::once(1.0)
        .chain(means.iter().map(|mean| -mean))
        .collect();
    let intercept = if const_term {
        dot(&intercept_weights, beta)
    } else {
        0.0
    };

    // Output order: reverse x coefficients, intercept last.
    // When const=FALSE the intercept is forced to 0, but we still output a
    // p+1 wide array with 0 in the intercept column.
    let coeffs: Vec<f64> = {
        let mut out: Vec<f64> = beta[const_term as usize..].iter().rev().cloned().collect();
        out.push(intercept);
        out
    };

    if !compute_stats {
        return Some(RegResult {
            coeffs,
            std_errors: None,
            r_squared: None,
            se_y: None,
            f_stat: None,
            df_res: None,
            ss_reg: None,
            ss_res: None,
        });
    }

    let ss_res = solution.ss_res;
    // Each column removed for collinearity adds one degree of freedom
    let df = n as f64 - solution.kept as f64;

    let ss_tot: f64 = if const_term {
        let mean = y.iter().sum::<f64>() / n as f64;
        y.iter().map(|yi| (yi - mean).powi(2)).sum()
    } else {
        y.iter().map(|yi| yi.powi(2)).sum()
    };

    let ss_reg = ss_tot - ss_res;
    let r_sq = if ss_tot > 0.0 {
        1.0 - ss_res / ss_tot
    } else {
        1.0
    };
    let r_sq = r_sq.clamp(0.0, 1.0);

    // With no degrees of freedom left the fit is exact
    let var_y = if df > 0.0 { ss_res / df } else { 0.0 };
    let se_y = var_y.sqrt();

    // Number of x predictors kept in the model (not counting the intercept).
    // F is undefined (#NUM!) with df = 0 or when it is not finite, like 0/0 for a constant y.
    let df_model = (solution.kept - const_term as usize) as f64;
    let f_stat = if df > 0.0 {
        (ss_reg / df_model) / (ss_res / df)
    } else {
        f64::NAN
    };

    // Standard errors: sqrt(se_y² · (D'D)⁻¹_{j,j}) for the slopes. The intercept is c·β,
    // so its variance is se_y² · c'(D'D)⁻¹c.
    let inverse = &solution.inverse;
    let se_beta: Vec<f64> = (0..k)
        .map(|j| {
            let variance = if const_term && j == 0 {
                let quadratic_form: f64 = (0..k)
                    .map(|r| intercept_weights[r] * dot(&inverse[r], &intercept_weights))
                    .sum();
                // Rounding can make it slightly negative when the true value is 0
                var_y * quadratic_form.max(0.0)
            } else {
                var_y * inverse[j][j]
            };
            variance.sqrt()
        })
        .collect();

    // Reorder standard errors to match coefficients output order.
    // const=FALSE: intercept se is #N/A (represented as NaN here).
    let std_errors: Vec<f64> = {
        let mut out: Vec<f64> = se_beta[const_term as usize..]
            .iter()
            .rev()
            .cloned()
            .collect();
        out.push(if const_term { se_beta[0] } else { f64::NAN });
        out
    };

    Some(RegResult {
        coeffs,
        std_errors: Some(std_errors),
        r_squared: Some(r_sq),
        se_y: Some(se_y),
        f_stat: Some(f_stat),
        df_res: Some(df),
        ss_reg: Some(ss_reg),
        ss_res: Some(ss_res),
    })
}

/// Build LINEST/LOGEST output array from a RegResult.
/// ncols = coeffs.len() (one column per coefficient)
fn build_output_array(reg: RegResult, stats: bool) -> CalcResult {
    let ncols = reg.coeffs.len();

    let row0: Vec<ArrayNode> = reg.coeffs.iter().map(|&v| ArrayNode::Number(v)).collect();

    if !stats {
        return CalcResult::Array(vec![row0]);
    }

    // Row 1: standard errors
    let row1: Vec<ArrayNode> = reg
        .std_errors
        .as_deref()
        .unwrap_or(&vec![f64::NAN; ncols])
        .iter()
        .map(|&v| {
            if v.is_nan() {
                ArrayNode::Error(Error::NA)
            } else {
                ArrayNode::Number(v)
            }
        })
        .collect();

    // Row 2: [R², se_y, #N/A, ...]
    let mut row2 = vec![ArrayNode::Error(Error::NA); ncols];
    row2[0] = ArrayNode::Number(reg.r_squared.unwrap_or(f64::NAN));
    if ncols > 1 {
        let se = reg.se_y.unwrap_or(f64::NAN);
        row2[1] = if se.is_nan() {
            ArrayNode::Error(Error::NA)
        } else {
            ArrayNode::Number(se)
        };
    }

    // Row 3: [F, df, #N/A, ...]
    let mut row3 = vec![ArrayNode::Error(Error::NA); ncols];
    row3[0] = match reg.f_stat {
        Some(f) if f.is_finite() => ArrayNode::Number(f),
        _ => ArrayNode::Error(Error::NUM),
    };
    if ncols > 1 {
        row3[1] = match reg.df_res {
            Some(df) if !df.is_nan() => ArrayNode::Number(df),
            _ => ArrayNode::Error(Error::NA),
        };
    }

    // Row 4: [SS_reg, SS_res, #N/A, ...]
    let mut row4 = vec![ArrayNode::Error(Error::NA); ncols];
    row4[0] = match reg.ss_reg {
        Some(v) if !v.is_nan() => ArrayNode::Number(v),
        _ => ArrayNode::Error(Error::NA),
    };
    if ncols > 1 {
        row4[1] = match reg.ss_res {
            Some(v) if !v.is_nan() => ArrayNode::Number(v),
            _ => ArrayNode::Error(Error::NA),
        };
    }

    CalcResult::Array(vec![row0, row1, row2, row3, row4])
}

// ─── Public function implementations ─────────────────────────────────────────

impl<'a> Model<'a> {
    // LINEST(known_y's, [known_x's], [const], [stats])
    pub(crate) fn fn_linest(&mut self, args: &[Node], cell: CellReferenceIndex) -> CalcResult {
        if !(1..=4).contains(&args.len()) {
            return CalcResult::new_args_number_error(cell);
        }
        let const_arg = match eval_bool_arg(self, args.get(2), cell, true) {
            Ok(b) => b,
            Err(e) => return e,
        };
        let stats_arg = match eval_bool_arg(self, args.get(3), cell, false) {
            Ok(b) => b,
            Err(e) => return e,
        };
        lift_bool_args(self, &[const_arg, stats_arg], cell, |model, flags| {
            model.linest_with(args, flags[0], flags[1], cell)
        })
    }

    fn linest_with(
        &mut self,
        args: &[Node],
        const_term: bool,
        stats: bool,
        cell: CellReferenceIndex,
    ) -> CalcResult {
        let data = match self.collect_regression_data(&args[0], args.get(1), cell) {
            Ok(d) => d,
            Err(e) => return e,
        };

        match linear_regression(&data.y, &data.x, data.p, const_term, stats) {
            Some(reg) => build_output_array(reg, stats),
            None => CalcResult::new_error(Error::NUM, cell, "LINEST: singular matrix".to_string()),
        }
    }

    // LOGEST(known_y's, [known_x's], [const], [stats])
    // Fits y = b * m1^x1 * m2^x2 * ... via linear regression on ln(y).
    pub(crate) fn fn_logest(&mut self, args: &[Node], cell: CellReferenceIndex) -> CalcResult {
        if !(1..=4).contains(&args.len()) {
            return CalcResult::new_args_number_error(cell);
        }
        let const_arg = match eval_bool_arg(self, args.get(2), cell, true) {
            Ok(b) => b,
            Err(e) => return e,
        };
        let stats_arg = match eval_bool_arg(self, args.get(3), cell, false) {
            Ok(b) => b,
            Err(e) => return e,
        };
        lift_bool_args(self, &[const_arg, stats_arg], cell, |model, flags| {
            model.logest_with(args, flags[0], flags[1], cell)
        })
    }

    fn logest_with(
        &mut self,
        args: &[Node],
        const_term: bool,
        stats: bool,
        cell: CellReferenceIndex,
    ) -> CalcResult {
        let mut data = match self.collect_regression_data(&args[0], args.get(1), cell) {
            Ok(d) => d,
            Err(e) => return e,
        };

        // Transform y → ln(y); return #NUM! if any y ≤ 0
        for yi in &data.y {
            if *yi <= 0.0 {
                return CalcResult::new_error(
                    Error::NUM,
                    cell,
                    "LOGEST: all known_y values must be positive".to_string(),
                );
            }
        }
        data.y = data.y.iter().map(|&v| v.ln()).collect();

        match linear_regression(&data.y, &data.x, data.p, const_term, stats) {
            Some(mut reg) => {
                // Transform coefficients: exp(each)
                for c in &mut reg.coeffs {
                    *c = c.exp();
                }
                // Stats rows (rows 1-4) are about the log-linear fit, not transformed
                build_output_array(reg, stats)
            }
            None => CalcResult::new_error(Error::NUM, cell, "LOGEST: singular matrix".to_string()),
        }
    }

    // TREND(known_y's, [known_x's], [new_x's], [const])
    // Returns an array of predicted y values from linear regression.
    pub(crate) fn fn_trend(&mut self, args: &[Node], cell: CellReferenceIndex) -> CalcResult {
        if !(1..=4).contains(&args.len()) {
            return CalcResult::new_args_number_error(cell);
        }
        let const_arg = match eval_bool_arg(self, args.get(3), cell, true) {
            Ok(b) => b,
            Err(e) => return e,
        };
        lift_bool_args(self, &[const_arg], cell, |model, flags| {
            model.trend_with(args, flags[0], cell)
        })
    }

    fn trend_with(
        &mut self,
        args: &[Node],
        const_term: bool,
        cell: CellReferenceIndex,
    ) -> CalcResult {
        let data = match self.collect_regression_data(&args[0], args.get(1), cell) {
            Ok(d) => d,
            Err(e) => return e,
        };

        let reg = match linear_regression(&data.y, &data.x, data.p, const_term, false) {
            Some(r) => r,
            None => {
                return CalcResult::new_error(
                    Error::NUM,
                    cell,
                    "TREND: singular matrix".to_string(),
                )
            }
        };

        // Rebuild beta in internal order: [β_0, β_1, ..., β_p]
        let beta = reconstruct_beta(&reg.coeffs, const_term, data.p);

        let points = match self.collect_prediction_points(args.get(2), data, cell) {
            Ok(p) => p,
            Err(e) => return e,
        };

        prediction_array(&points, |x_row| predict(&beta, x_row, const_term))
    }

    // GROWTH(known_y's, [known_x's], [new_x's], [const])
    // Returns predicted values from exponential regression: y = b * m^x.
    pub(crate) fn fn_growth(&mut self, args: &[Node], cell: CellReferenceIndex) -> CalcResult {
        if !(1..=4).contains(&args.len()) {
            return CalcResult::new_args_number_error(cell);
        }
        let const_arg = match eval_bool_arg(self, args.get(3), cell, true) {
            Ok(b) => b,
            Err(e) => return e,
        };
        lift_bool_args(self, &[const_arg], cell, |model, flags| {
            model.growth_with(args, flags[0], cell)
        })
    }

    fn growth_with(
        &mut self,
        args: &[Node],
        const_term: bool,
        cell: CellReferenceIndex,
    ) -> CalcResult {
        let mut data = match self.collect_regression_data(&args[0], args.get(1), cell) {
            Ok(d) => d,
            Err(e) => return e,
        };

        for yi in &data.y {
            if *yi <= 0.0 {
                return CalcResult::new_error(
                    Error::NUM,
                    cell,
                    "GROWTH: all known_y values must be positive".to_string(),
                );
            }
        }
        data.y = data.y.iter().map(|&v| v.ln()).collect();

        let reg = match linear_regression(&data.y, &data.x, data.p, const_term, false) {
            Some(r) => r,
            None => {
                return CalcResult::new_error(
                    Error::NUM,
                    cell,
                    "GROWTH: singular matrix".to_string(),
                )
            }
        };

        let beta_log = reconstruct_beta(&reg.coeffs, const_term, data.p);

        let points = match self.collect_prediction_points(args.get(2), data, cell) {
            Ok(p) => p,
            Err(e) => return e,
        };

        prediction_array(&points, |x_row| predict(&beta_log, x_row, const_term).exp())
    }
}

// ─── Helpers ─────────────────────────────────────────────────────────────────

/// A boolean argument (const or stats) once evaluated.
enum BoolArg {
    /// A single value
    Single(bool),
    /// An array constant with several values
    Lifted(Vec<Vec<ArrayNode>>),
}

/// Evaluate an optional boolean argument: `default` when absent or omitted (`EmptyArg`),
/// `Lifted` for an array constant with several values, otherwise a single value coerced with `cast_to_bool`.
fn eval_bool_arg(
    model: &mut Model<'_>,
    arg: Option<&Node>,
    cell: CellReferenceIndex,
    default: bool,
) -> Result<BoolArg, CalcResult> {
    let node = match arg {
        None => return Ok(BoolArg::Single(default)),
        Some(n) => n,
    };
    let value = match model.evaluate_node_in_context(node, cell) {
        CalcResult::EmptyArg => return Ok(BoolArg::Single(default)),
        // A multi-cell range: we only look at its top-left cell
        CalcResult::Range { left, .. } => model.evaluate_cell(left),
        // An array constant with several values: the function is computed once per value
        CalcResult::Array(array)
            if array.len() > 1 || array.first().is_some_and(|r| r.len() > 1) =>
        {
            return Ok(BoolArg::Lifted(array));
        }
        CalcResult::Array(array) => match array.first().and_then(|row| row.first()) {
            Some(node) => array_node_to_calc_result(node, cell),
            None => CalcResult::EmptyCell,
        },
        other => other,
    };
    // Booleans, numbers, "TRUE"/"FALSE" and errors. An empty cell is FALSE, not the
    // default, and any other text is #VALUE!
    model.cast_to_bool(value, cell).map(BoolArg::Single)
}

/// Computes `compute` with the values of the boolean arguments `flags`.
/// When some of them are array constants we lifts the function over them: the result has
/// the broadcast shape of those arrays, and each element is the top-left value of the result
/// computed with the values at that position. Positions beyond a shorter array are #N/A.
fn lift_bool_args(
    model: &mut Model<'_>,
    flags: &[BoolArg],
    cell: CellReferenceIndex,
    mut compute: impl FnMut(&mut Model<'_>, &[bool]) -> CalcResult,
) -> CalcResult {
    let mut rows = 1;
    let mut columns = 1;
    for flag in flags {
        if let BoolArg::Lifted(array) = flag {
            rows = rows.max(array.len());
            columns = columns.max(array.first().map_or(0, Vec::len));
        }
    }
    if rows == 1 && columns == 1 {
        let values: Vec<bool> = flags
            .iter()
            .map(|flag| matches!(flag, BoolArg::Single(true)))
            .collect();
        return compute(model, &values);
    }

    let mut result = Vec::with_capacity(rows);
    for row in 0..rows {
        let mut result_row = Vec::with_capacity(columns);
        for column in 0..columns {
            let element = match lifted_values(model, flags, row, column, cell) {
                Ok(values) => top_left(compute(model, &values)),
                Err(error) => calc_result_to_array_node(error),
            };
            result_row.push(element);
        }
        result.push(result_row);
    }
    CalcResult::Array(result)
}

/// The values of the boolean arguments at (`row`, `column`) of the lifted result.
fn lifted_values(
    model: &mut Model<'_>,
    flags: &[BoolArg],
    row: usize,
    column: usize,
    cell: CellReferenceIndex,
) -> Result<Vec<bool>, CalcResult> {
    let mut values = Vec::with_capacity(flags.len());
    for flag in flags {
        let value = match flag {
            BoolArg::Single(value) => *value,
            BoolArg::Lifted(array) => {
                let element = broadcast_index(array.len(), row)
                    .and_then(|r| array.get(r))
                    .and_then(|array_row| {
                        broadcast_index(array_row.len(), column).and_then(|c| array_row.get(c))
                    });
                match element {
                    Some(node) => {
                        model.cast_to_bool(array_node_to_calc_result(node, cell), cell)?
                    }
                    None => {
                        return Err(CalcResult::new_error(
                            Error::NA,
                            cell,
                            "Regression: array argument is too short".to_string(),
                        ))
                    }
                }
            }
        };
        values.push(value);
    }
    Ok(values)
}

/// The index into a dimension of `length` for the position `index` of a broadcast result.
/// A dimension of length 1 is repeated; a shorter one has no element there.
fn broadcast_index(length: usize, index: usize) -> Option<usize> {
    if length == 1 {
        Some(0)
    } else if index < length {
        Some(index)
    } else {
        None
    }
}

/// The top-left value of a result, as an array element.
fn top_left(result: CalcResult) -> ArrayNode {
    match result {
        CalcResult::Array(array) => match array
            .into_iter()
            .next()
            .and_then(|row| row.into_iter().next())
        {
            Some(node) => node,
            None => ArrayNode::Error(Error::NA),
        },
        other => calc_result_to_array_node(other),
    }
}

fn array_node_to_calc_result(node: &ArrayNode, cell: CellReferenceIndex) -> CalcResult {
    match node {
        ArrayNode::Number(n) => CalcResult::Number(*n),
        ArrayNode::Boolean(b) => CalcResult::Boolean(*b),
        ArrayNode::String(s) => CalcResult::String(s.clone()),
        ArrayNode::Error(e) => CalcResult::new_error(e.clone(), cell, String::new()),
        ArrayNode::Empty => CalcResult::EmptyCell,
    }
}

/// Rearranges known_x's so that each row is one observation and each column one variable.
/// Returns None if its shape does not match known_y's (y_rows × y_columns).
fn x_observations(
    x: Vec<Vec<f64>>,
    orientation: Orientation,
    y_rows: usize,
    y_columns: usize,
) -> Option<Vec<Vec<f64>>> {
    let x_rows = x.len();
    let x_columns = x.first().map_or(0, Vec::len);
    match orientation {
        Orientation::Column => (x_rows == y_rows).then_some(x),
        Orientation::Row => (x_columns == y_columns).then(|| transpose(&x)),
        Orientation::Grid => (x_rows == y_rows && x_columns == y_columns)
            .then(|| x.into_iter().flatten().map(|v| vec![v]).collect()),
    }
}

/// Predicts every observation and lays the values out as the output array.
fn prediction_array(points: &PredictionPoints, predict_one: impl Fn(&[f64]) -> f64) -> CalcResult {
    let values: Vec<ArrayNode> = points
        .observations
        .iter()
        .map(|x_row| ArrayNode::Number(predict_one(x_row)))
        .collect();
    let rows = values
        .chunks(points.columns.max(1))
        .map(<[ArrayNode]>::to_vec)
        .collect();
    CalcResult::Array(rows)
}

fn transpose(matrix: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let columns = matrix.first().map_or(0, Vec::len);
    (0..columns)
        .map(|c| matrix.iter().map(|row| row[c]).collect())
        .collect()
}

/// We treat an empty argument, as in `TREND(y, , new_x)`, as if it had been omitted.
fn non_empty_arg(arg: Option<&Node>) -> Option<&Node> {
    arg.filter(|node| !matches!(node, Node::EmptyArgKind))
}

fn non_numeric_error(cell: CellReferenceIndex) -> CalcResult {
    CalcResult::new_error(
        Error::VALUE,
        cell,
        "Regression: data must be numeric".to_string(),
    )
}

/// Reconstruct internal beta vector [β_0, β_1, ..., β_p] from the coefficients.
fn reconstruct_beta(coeffs: &[f64], const_term: bool, p: usize) -> Vec<f64> {
    // coeffs is: [β_p, β_{p-1}, ..., β_1, β_0] (if const) or [β_p, ..., β_1]
    let mut beta = vec![0.0_f64; p + const_term as usize];
    if const_term {
        // intercept is the last element of coeffs
        beta[0] = *coeffs.last().unwrap_or(&0.0);
        // x coefficients are reversed
        for j in 0..p {
            beta[j + 1] = coeffs[p - 1 - j];
        }
    } else {
        for j in 0..p {
            beta[j] = coeffs[p - 1 - j];
        }
    }
    beta
}

/// Predict y for a single x row given beta in internal order.
fn predict(beta: &[f64], x_row: &[f64], const_term: bool) -> f64 {
    let mut pred = if const_term { beta[0] } else { 0.0 };
    let x_start = const_term as usize;
    for (j, &xj) in x_row.iter().enumerate() {
        if x_start + j < beta.len() {
            pred += beta[x_start + j] * xj;
        }
    }
    pred
}
