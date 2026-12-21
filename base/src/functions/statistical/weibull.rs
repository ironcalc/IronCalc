use crate::expressions::types::CellReferenceIndex;
use crate::{
    calc_result::CalcResult, expressions::parser::Node, expressions::token::Error, model::Model,
};

impl<'a> Model<'a> {
    // WEIBULL.DIST(x, alpha, beta, cumulative)
    pub(crate) fn fn_weibull_dist(
        &mut self,
        args: &[Node],
        cell: CellReferenceIndex,
    ) -> CalcResult {
        if args.len() != 4 {
            return CalcResult::new_args_number_error(cell);
        }

        let x = match self.get_number(&args[0], cell) {
            Ok(f) => f,
            Err(e) => return e,
        };

        let alpha = match self.get_number(&args[1], cell) {
            Ok(f) => f,
            Err(e) => return e,
        };

        let beta = match self.get_number(&args[2], cell) {
            Ok(f) => f,
            Err(e) => return e,
        };

        let cumulative = match self.get_boolean(&args[3], cell) {
            Ok(b) => b,
            Err(e) => return e,
        };

        if x < 0.0 || alpha <= 0.0 || beta <= 0.0 {
            return CalcResult::Error {
                error: Error::NUM,
                origin: cell,
                message: "Invalid parameters for WEIBULL.DIST".to_string(),
            };
        }

        // With t = (x / beta)^alpha the distribution is 1 - e^-t, and its
        // density alpha / beta (x / beta)^(alpha - 1) e^-t = alpha t e^-t / x
        let scaled = x / beta;
        let t = scaled.powf(alpha);
        let result = if cumulative {
            -(-t).exp_m1()
        } else if scaled == 0.0 {
            // The power alone: it is 0 for alpha > 1 and infinite below 1
            alpha / beta * scaled.powf(alpha - 1.0)
        } else {
            let density = alpha / x * t * (-t).exp();
            if density.is_finite() && density > 0.0 {
                density
            } else {
                // Something overflowed, or underflowed, on the way: the
                // same in logarithms
                (alpha.ln() + alpha * scaled.ln() - x.ln() - t).exp()
            }
        };

        if !result.is_finite() {
            return CalcResult::Error {
                error: Error::NUM,
                origin: cell,
                message: "Invalid result for WEIBULL.DIST".to_string(),
            };
        }

        CalcResult::Number(result)
    }
}
