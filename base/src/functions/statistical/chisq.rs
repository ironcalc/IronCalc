use super::incomplete_gamma::{gamma_density, incomplete_gamma, inverse_incomplete_gamma};
use crate::expressions::parser::ArrayNode;
use crate::expressions::types::CellReferenceIndex;
use crate::{
    calc_result::{CalcResult, Range},
    expressions::parser::Node,
    expressions::token::Error,
    model::Model,
};
const MAX_DEGREES_OF_FREEDOM: f64 = 10_000_000_000.0;

impl<'a> Model<'a> {
    // CHISQ.DIST(x, deg_freedom, cumulative)
    pub(crate) fn fn_chisq_dist(&mut self, args: &[Node], cell: CellReferenceIndex) -> CalcResult {
        if args.len() != 3 {
            return CalcResult::new_args_number_error(cell);
        }

        let x = match self.get_number(&args[0], cell) {
            Ok(f) => f,
            Err(e) => return e,
        };

        let df = match self.get_number(&args[1], cell) {
            Ok(f) => f.trunc(),
            Err(e) => return e,
        };

        let cumulative = match self.get_boolean(&args[2], cell) {
            Ok(b) => b,
            Err(e) => return e,
        };

        if x < 0.0 {
            return CalcResult::new_error(
                Error::NUM,
                cell,
                "x must be >= 0 in CHISQ.DIST".to_string(),
            );
        }
        // if degrees of freedom < 1 or > 10^10 → #NUM!
        if !(1.0..=MAX_DEGREES_OF_FREEDOM).contains(&df) {
            return CalcResult::new_error(
                Error::NUM,
                cell,
                "degrees of freedom must be in [1, 10^10] in CHISQ.DIST".to_string(),
            );
        }

        // A chi-squared variable with df degrees of freedom is twice a gamma
        // variable of shape df / 2
        let result = if cumulative {
            incomplete_gamma(0.5 * df, 0.5 * x).0
        } else {
            0.5 * gamma_density(0.5 * df, 0.5 * x)
        };

        if result.is_nan() || result.is_infinite() {
            return CalcResult::new_error(
                Error::NUM,
                cell,
                "Invalid result for CHISQ.DIST".to_string(),
            );
        }

        CalcResult::Number(result)
    }

    // CHISQ.DIST.RT(x, deg_freedom)
    pub(crate) fn fn_chisq_dist_rt(
        &mut self,
        args: &[Node],
        cell: CellReferenceIndex,
    ) -> CalcResult {
        if args.len() != 2 {
            return CalcResult::new_args_number_error(cell);
        }

        let x = match self.get_number(&args[0], cell) {
            Ok(f) => f,
            Err(e) => return e,
        };

        let df_raw = match self.get_number(&args[1], cell) {
            Ok(f) => f,
            Err(e) => return e,
        };

        let df = df_raw.trunc();

        if x < 0.0 {
            return CalcResult::new_error(
                Error::NUM,
                cell,
                "x must be >= 0 in CHISQ.DIST.RT".to_string(),
            );
        }

        // if degrees of freedom < 1 or > 10^10 → #NUM!
        if !(1.0..=MAX_DEGREES_OF_FREEDOM).contains(&df) {
            return CalcResult::new_error(
                Error::NUM,
                cell,
                "degrees of freedom must be in [1, 10^10] in CHISQ.DIST.RT".to_string(),
            );
        }

        // Right-tail probability: P(X > x)
        let result = incomplete_gamma(0.5 * df, 0.5 * x).1;

        if result.is_nan() || result.is_infinite() || result < 0.0 {
            return CalcResult::new_error(
                Error::NUM,
                cell,
                "Invalid result for CHISQ.DIST.RT".to_string(),
            );
        }

        CalcResult::Number(result)
    }

    // CHISQ.INV(probability, deg_freedom)
    pub(crate) fn fn_chisq_inv(&mut self, args: &[Node], cell: CellReferenceIndex) -> CalcResult {
        if args.len() != 2 {
            return CalcResult::new_args_number_error(cell);
        }

        let p = match self.get_number(&args[0], cell) {
            Ok(f) => f,
            Err(e) => return e,
        };

        let df = match self.get_number(&args[1], cell) {
            Ok(f) => f.trunc(),
            Err(e) => return e,
        };

        // if probability < 0 or > 1 → #NUM!
        if !(0.0..=1.0).contains(&p) {
            return CalcResult::new_error(
                Error::NUM,
                cell,
                "probability must be in [0,1] in CHISQ.INV".to_string(),
            );
        }

        // if degrees of freedom < 1 or > 10^10 → #NUM!
        if !(1.0..=MAX_DEGREES_OF_FREEDOM).contains(&df) {
            return CalcResult::new_error(
                Error::NUM,
                cell,
                "degrees of freedom must be in [1, 10^10] in CHISQ.INV".to_string(),
            );
        }

        let x = 2.0 * inverse_incomplete_gamma(0.5 * df, p, 1.0 - p);

        if x.is_nan() || x.is_infinite() || x < 0.0 {
            return CalcResult::new_error(
                Error::NUM,
                cell,
                "Invalid result for CHISQ.INV".to_string(),
            );
        }

        CalcResult::Number(x)
    }

    // CHISQ.INV.RT(probability, deg_freedom)
    pub(crate) fn fn_chisq_inv_rt(
        &mut self,
        args: &[Node],
        cell: CellReferenceIndex,
    ) -> CalcResult {
        if args.len() != 2 {
            return CalcResult::new_args_number_error(cell);
        }

        let p = match self.get_number(&args[0], cell) {
            Ok(f) => f,
            Err(e) => return e,
        };

        let df_raw = match self.get_number(&args[1], cell) {
            Ok(f) => f,
            Err(e) => return e,
        };

        let df = df_raw.trunc();

        // if probability < 0 or > 1 → #NUM!
        if !(0.0..=1.0).contains(&p) {
            return CalcResult::new_error(
                Error::NUM,
                cell,
                "probability must be in [0,1] in CHISQ.INV.RT".to_string(),
            );
        }
        // if degrees of freedom < 1 or > 10^10 → #NUM!
        if !(1.0..=MAX_DEGREES_OF_FREEDOM).contains(&df) {
            return CalcResult::new_error(
                Error::NUM,
                cell,
                "degrees of freedom must be in [1, 10^10] in CHISQ.INV.RT".to_string(),
            );
        }

        // Right-tail inverse: p = P(X > x)
        let x = 2.0 * inverse_incomplete_gamma(0.5 * df, 1.0 - p, p);

        if x.is_nan() || x.is_infinite() || x < 0.0 {
            return CalcResult::new_error(
                Error::NUM,
                cell,
                "Invalid result for CHISQ.INV.RT".to_string(),
            );
        }

        CalcResult::Number(x)
    }

    /// The values of every area of a union of references, one area after the
    /// other. See [`Model::values_from_range`].
    pub(crate) fn values_from_union(
        &mut self,
        areas: &[Range],
    ) -> Result<Vec<Option<f64>>, CalcResult> {
        let mut values = Vec::new();
        for area in areas {
            values.extend(self.values_from_range(area.left, area.right)?);
        }
        Ok(values)
    }

    pub(crate) fn values_from_range(
        &mut self,
        left: CellReferenceIndex,
        right: CellReferenceIndex,
    ) -> Result<Vec<Option<f64>>, CalcResult> {
        let mut values = Vec::new();
        for row_offset in 0..=(right.row - left.row) {
            for col_offset in 0..=(right.column - left.column) {
                let cell_ref = CellReferenceIndex {
                    sheet: left.sheet,
                    row: left.row + row_offset,
                    column: left.column + col_offset,
                };
                let cell_value = self.evaluate_cell(cell_ref);
                match cell_value {
                    CalcResult::Number(v) => {
                        values.push(Some(v));
                    }
                    error @ CalcResult::Error { .. } => return Err(error),
                    _ => {
                        values.push(None);
                    }
                }
            }
        }
        Ok(values)
    }

    /// `values_from_range` for a function that skips empty cells (LARGE,
    /// SMALL): a whole column or row is read only as far as the sheet's used
    /// area, since the cells past it are all empty (`clip_to_used_area`).
    pub(crate) fn values_from_used_range(
        &mut self,
        left: CellReferenceIndex,
        right: CellReferenceIndex,
        cell: CellReferenceIndex,
    ) -> Result<Vec<Option<f64>>, CalcResult> {
        let (row, column) = self
            .clip_to_used_area(left.sheet, left.row, left.column, right.row, right.column)
            .map_err(|message| CalcResult::new_error(Error::ERROR, cell, message))?;
        let right = CellReferenceIndex {
            sheet: left.sheet,
            row,
            column,
        };
        self.values_from_range(left, right)
    }

    /// `values_from_range` for a function that pairs the values of a range with
    /// those of another range or array in reading order and skips a pair with
    /// an empty cell (the paired T.TEST). The rows below the sheet's used area
    /// are left out, but a range more than one row tall keeps its full width:
    /// cut at the used width, the cells after the cut would move up in reading
    /// order and be paired out of place. A range one row tall is cut at the
    /// used width, which only shortens it.
    pub(crate) fn values_from_used_rows(
        &mut self,
        left: CellReferenceIndex,
        right: CellReferenceIndex,
        cell: CellReferenceIndex,
    ) -> Result<Vec<Option<f64>>, CalcResult> {
        let (row, column) = self
            .clip_to_used_area(left.sheet, left.row, left.column, right.row, right.column)
            .map_err(|message| CalcResult::new_error(Error::ERROR, cell, message))?;
        let column = if left.row == right.row {
            column
        } else {
            right.column
        };
        let right = CellReferenceIndex {
            sheet: left.sheet,
            row,
            column,
        };
        self.values_from_range(left, right)
    }

    /// The bottom-right corners to read two ranges of the same shape to, for a
    /// function that pairs their cells position by position and gives a pair
    /// of empty cells no weight. A whole column or row is read only as far as
    /// the used area of its sheet, and both ranges as far as the longer of the
    /// two, so the pairs stay aligned and only pairs of two empty cells are
    /// left out. Ranges of different shapes are read whole.
    pub(crate) fn paired_used_corners(
        &mut self,
        (left1, right1): (CellReferenceIndex, CellReferenceIndex),
        (left2, right2): (CellReferenceIndex, CellReferenceIndex),
        cell: CellReferenceIndex,
    ) -> Result<(CellReferenceIndex, CellReferenceIndex), CalcResult> {
        if right1.row - left1.row != right2.row - left2.row
            || right1.column - left1.column != right2.column - left2.column
        {
            return Ok((right1, right2));
        }
        let mut clip = |left: CellReferenceIndex, right: CellReferenceIndex| {
            self.clip_to_used_area(left.sheet, left.row, left.column, right.row, right.column)
                .map_err(|message| CalcResult::new_error(Error::ERROR, cell, message))
        };
        let (row1, column1) = clip(left1, right1)?;
        let (row2, column2) = clip(left2, right2)?;
        let height = (row1 - left1.row).max(row2 - left2.row);
        let width = (column1 - left1.column).max(column2 - left2.column);
        let corner = |left: CellReferenceIndex| CellReferenceIndex {
            sheet: left.sheet,
            row: left.row + height,
            column: left.column + width,
        };
        Ok((corner(left1), corner(left2)))
    }

    pub(crate) fn values_from_array(
        &mut self,
        array: Vec<Vec<ArrayNode>>,
    ) -> Result<Vec<Option<f64>>, Error> {
        let mut values = Vec::new();
        for row in array {
            for item in row {
                match item {
                    ArrayNode::Number(f) => {
                        values.push(Some(f));
                    }
                    ArrayNode::Error(error) => {
                        return Err(error);
                    }
                    _ => {
                        values.push(None);
                    }
                }
            }
        }
        Ok(values)
    }

    // CHISQ.TEST(actual_range, expected_range)
    pub(crate) fn fn_chisq_test(&mut self, args: &[Node], cell: CellReferenceIndex) -> CalcResult {
        if args.iter().any(|arg| matches!(arg, Node::EmptyArgKind)) {
            return CalcResult::new_error(
                Error::VALUE,
                cell,
                "CHISQ.TEST needs two ranges".to_string(),
            );
        }
        // The degrees of freedom come from the shape of the ranges, whatever
        // is in them, so whole columns are read whole.
        let (width, height, actual, expected) = match self.fn_get_two_matrices_unclipped(args, cell)
        {
            Ok(v) => v,
            Err(r) => return r,
        };

        let total = width * height;
        if total <= 1 {
            return CalcResult::new_error(
                Error::NA,
                cell,
                "CHISQ.TEST requires at least two data points".to_string(),
            );
        }

        // Only numbers count: text, booleans and empty cells are skipped.
        // A range without any number is a division by zero.
        if actual.iter().all(Option::is_none) || expected.iter().all(Option::is_none) {
            return CalcResult::new_error(
                Error::DIV,
                cell,
                "No numbers in CHISQ.TEST data".to_string(),
            );
        }

        // A pair counts when both of its values are numbers. Negative values
        // are not rejected, only a negative statistic is.
        let mut chi2 = 0.0;
        for pair in actual.iter().zip(&expected) {
            let (Some(observed), Some(expected)) = pair else {
                continue;
            };
            if *expected == 0.0 {
                return CalcResult::new_error(
                    Error::DIV,
                    cell,
                    "Zero expected value in CHISQ.TEST".to_string(),
                );
            }
            let diff = observed - expected;
            chi2 += (diff * diff) / expected;
        }

        if chi2 < 0.0 {
            return CalcResult::new_error(
                Error::NUM,
                cell,
                "Negative statistic in CHISQ.TEST".to_string(),
            );
        }

        let df = if width > 1 && height > 1 {
            (width - 1) * (height - 1)
        } else {
            total - 1
        };

        let p = incomplete_gamma(0.5 * df as f64, 0.5 * chi2).1;
        if p.is_nan() {
            return CalcResult::new_error(
                Error::NUM,
                cell,
                "Invalid result for CHISQ.TEST".to_string(),
            );
        }

        CalcResult::Number(p)
    }
}
