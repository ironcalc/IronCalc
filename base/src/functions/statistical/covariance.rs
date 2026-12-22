use crate::expressions::types::CellReferenceIndex;
use crate::{
    calc_result::CalcResult, expressions::parser::Node, expressions::token::Error, model::Model,
};

impl<'a> Model<'a> {
    /// The two arguments of a covariance, evaluated. When both are ranges of
    /// the same shape their bottom-right corners are brought in to what
    /// `paired_used_corners` reads.
    fn paired_in_used_area(
        &mut self,
        first: &Node,
        second: &Node,
        cell: CellReferenceIndex,
    ) -> Result<(CalcResult, CalcResult), CalcResult> {
        let first = self.evaluate_node_in_context(first, cell);
        let second = self.evaluate_node_in_context(second, cell);
        match (first, second) {
            (
                CalcResult::Range {
                    left: left1,
                    right: right1,
                },
                CalcResult::Range {
                    left: left2,
                    right: right2,
                },
            ) => {
                let (right1, right2) =
                    self.paired_used_corners((left1, right1), (left2, right2), cell)?;
                Ok((
                    CalcResult::Range {
                        left: left1,
                        right: right1,
                    },
                    CalcResult::Range {
                        left: left2,
                        right: right2,
                    },
                ))
            }
            pair => Ok(pair),
        }
    }

    /// The values of one argument of a covariance, `None` for what is not a
    /// number. A single number is a sample of one.
    fn covariance_values(
        &mut self,
        argument: CalcResult,
        cell: CellReferenceIndex,
    ) -> Result<Vec<Option<f64>>, CalcResult> {
        match argument {
            CalcResult::Range { left, right } => self.values_from_range(left, right),
            CalcResult::Array(array) => self.values_from_array(array).map_err(|error| {
                CalcResult::new_error(Error::VALUE, cell, format!("Error in array: {error:?}"))
            }),
            CalcResult::Number(value) => Ok(vec![Some(value)]),
            CalcResult::EmptyCell => Ok(vec![None]),
            error @ CalcResult::Error { .. } => Err(error),
            _ => Err(CalcResult::new_error(
                Error::VALUE,
                cell,
                "Arguments must be ranges, arrays or numbers".to_string(),
            )),
        }
    }

    /// The pairs of numbers of the two arguments of a covariance, position by
    /// position. A pair with text, a boolean or an empty cell on either side
    /// is left out.
    fn covariance_pairs(
        &mut self,
        args: &[Node],
        cell: CellReferenceIndex,
    ) -> Result<Vec<(f64, f64)>, CalcResult> {
        if args.len() != 2 {
            return Err(CalcResult::new_args_number_error(cell));
        }

        // Two whole columns are read only as far as the used area: the pairs
        // left out are pairs of empty cells, which carry no weight here.
        let (first, second) = self.paired_in_used_area(&args[0], &args[1], cell)?;
        let values1 = self.covariance_values(first, cell)?;
        let values2 = self.covariance_values(second, cell)?;

        if values1.len() != values2.len() {
            return Err(CalcResult::new_error(
                Error::NA,
                cell,
                "Arrays must be of the same size".to_string(),
            ));
        }

        Ok(values1
            .into_iter()
            .zip(values2)
            .filter_map(|pair| match pair {
                (Some(x), Some(y)) => Some((x, y)),
                _ => None,
            })
            .collect())
    }

    pub(crate) fn fn_covariance_p(
        &mut self,
        args: &[Node],
        cell: CellReferenceIndex,
    ) -> CalcResult {
        let pairs = match self.covariance_pairs(args, cell) {
            Ok(pairs) => pairs,
            Err(error) => return error,
        };
        if pairs.is_empty() {
            return CalcResult::new_error(
                Error::DIV,
                cell,
                "COVARIANCE.P has no paired numeric data points".to_string(),
            );
        }
        CalcResult::Number(sum_of_products(&pairs) / pairs.len() as f64)
    }

    pub(crate) fn fn_covariance_s(
        &mut self,
        args: &[Node],
        cell: CellReferenceIndex,
    ) -> CalcResult {
        let pairs = match self.covariance_pairs(args, cell) {
            Ok(pairs) => pairs,
            Err(error) => return error,
        };
        if pairs.len() < 2 {
            return CalcResult::new_error(
                Error::DIV,
                cell,
                "COVARIANCE.S requires at least two paired data points".to_string(),
            );
        }
        CalcResult::Number(sum_of_products(&pairs) / (pairs.len() as f64 - 1.0))
    }
}

/// The sum of (x - mean x) (y - mean y) over the pairs.
fn sum_of_products(pairs: &[(f64, f64)]) -> f64 {
    let n = pairs.len() as f64;
    let mean_x = pairs.iter().map(|(x, _)| x).sum::<f64>() / n;
    let mean_y = pairs.iter().map(|(_, y)| y).sum::<f64>() / n;
    pairs.iter().map(|(x, y)| (x - mean_x) * (y - mean_y)).sum()
}
