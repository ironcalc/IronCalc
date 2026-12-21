use super::incomplete_beta::{beta_density, incomplete_beta};

use crate::expressions::types::CellReferenceIndex;
use crate::{
    calc_result::CalcResult, expressions::parser::Node, expressions::token::Error, model::Model,
};

/// (P(X <= k), P(X > k)) for the number X of successes in n trials, each of
/// probability p: 1 - I_p(k + 1, n - k).
fn binomial_cdf(n: f64, k: f64, p: f64) -> (f64, f64) {
    if k >= n {
        return (1.0, 0.0);
    }
    incomplete_beta(n - k, k + 1.0, 1.0 - p, p)
}

/// P(X = k): C(n, k) p^k (1 - p)^(n - k), which is 1 / (n + 1) times the
/// density at p of the beta distribution of parameters k + 1 and n - k + 1.
pub(super) fn binomial_pmf(n: f64, k: f64, p: f64) -> f64 {
    beta_density(k + 1.0, n - k + 1.0, p, 1.0 - p) / (n + 1.0)
}

/// BINOM.DIST, BINOM.DIST.RANGE and BINOM.INV take fewer trials than this:
/// 2^31 - 1, the largest signed 32-bit integer.
const MAX_TRIALS: f64 = 2147483647.0;

impl<'a> Model<'a> {
    pub(crate) fn fn_binom_dist(&mut self, args: &[Node], cell: CellReferenceIndex) -> CalcResult {
        if args.len() != 4 {
            return CalcResult::new_args_number_error(cell);
        }

        // number_s. Rounded down, not towards zero: anything negative,
        // however small, is out of range
        let number_s = match self.get_number(&args[0], cell) {
            Ok(f) => f.floor(),
            Err(e) => return e,
        };

        // trials
        let trials = match self.get_number(&args[1], cell) {
            Ok(f) => f.trunc(),
            Err(e) => return e,
        };

        // probability_s
        let p = match self.get_number(&args[2], cell) {
            Ok(f) => f,
            Err(e) => return e,
        };

        // cumulative (logical)
        let cumulative = match self.get_boolean(&args[3], cell) {
            Ok(b) => b,
            Err(e) => return e,
        };

        // Domain checks
        if trials < 0.0
            || number_s < 0.0
            || number_s > trials
            || p.is_nan()
            || !(0.0..=1.0).contains(&p)
        {
            return CalcResult::new_error(
                Error::NUM,
                cell,
                "Invalid parameters for BINOM.DIST".to_string(),
            );
        }

        // The number of trials has to be below 2^31 - 1
        if trials >= MAX_TRIALS {
            return CalcResult::new_error(
                Error::NUM,
                cell,
                "Number of trials too large".to_string(),
            );
        }

        let prob = if cumulative {
            binomial_cdf(trials, number_s, p).0
        } else {
            binomial_pmf(trials, number_s, p)
        };

        if prob.is_nan() || prob.is_infinite() {
            return CalcResult::new_error(
                Error::NUM,
                cell,
                "Invalid result for BINOM.DIST".to_string(),
            );
        }

        CalcResult::Number(prob)
    }

    pub(crate) fn fn_binom_dist_range(
        &mut self,
        args: &[Node],
        cell: CellReferenceIndex,
    ) -> CalcResult {
        if args.len() < 3 || args.len() > 4 {
            return CalcResult::new_args_number_error(cell);
        }

        // trials
        let trials = match self.get_number(&args[0], cell) {
            Ok(f) => f.trunc(),
            Err(e) => return e,
        };

        // probability_s
        let p = match self.get_number(&args[1], cell) {
            Ok(f) => f,
            Err(e) => return e,
        };

        // number_s (lower), rounded down so that a small negative is out of range
        let number_s = match self.get_number(&args[2], cell) {
            Ok(f) => f.floor(),
            Err(e) => return e,
        };

        // number_s2 (upper, optional)
        let number_s2 = if args.len() == 4 {
            match self.get_number(&args[3], cell) {
                Ok(f) => f.floor(),
                Err(e) => return e,
            }
        } else {
            number_s
        };

        if trials < 0.0
            || number_s < 0.0
            || number_s2 < 0.0
            || number_s > number_s2
            || number_s2 > trials
            || p.is_nan()
            || !(0.0..=1.0).contains(&p)
        {
            return CalcResult::new_error(
                Error::NUM,
                cell,
                "Invalid parameters for BINOM.DIST.RANGE".to_string(),
            );
        }

        if trials >= MAX_TRIALS {
            return CalcResult::new_error(
                Error::NUM,
                cell,
                "Number of trials too large".to_string(),
            );
        }

        // P(lower <= X <= upper), as a difference of the smaller tails
        let (below, from_lower) = if number_s == 0.0 {
            (0.0, 1.0)
        } else {
            binomial_cdf(trials, number_s - 1.0, p)
        };
        let (up_to_upper, above) = binomial_cdf(trials, number_s2, p);
        let prob = if below > 0.5 {
            from_lower - above
        } else {
            up_to_upper - below
        };

        if prob.is_nan() || prob.is_infinite() {
            return CalcResult::new_error(
                Error::NUM,
                cell,
                "Invalid result for BINOM.DIST.RANGE".to_string(),
            );
        }

        CalcResult::Number(prob)
    }

    pub(crate) fn fn_binom_inv(&mut self, args: &[Node], cell: CellReferenceIndex) -> CalcResult {
        if args.len() != 3 {
            return CalcResult::new_args_number_error(cell);
        }

        // trials
        let trials = match self.get_number(&args[0], cell) {
            Ok(f) => f.trunc(),
            Err(e) => return e,
        };

        // probability_s
        let p = match self.get_number(&args[1], cell) {
            Ok(f) => f,
            Err(e) => return e,
        };

        // alpha
        let alpha = match self.get_number(&args[2], cell) {
            Ok(f) => f,
            Err(e) => return e,
        };

        if trials < 0.0
            || trials >= MAX_TRIALS
            || p.is_nan()
            || p <= 0.0
            || p >= 1.0
            || alpha.is_nan()
            || alpha <= 0.0
            || alpha >= 1.0
        {
            return CalcResult::new_error(
                Error::NUM,
                cell,
                "Invalid parameters for BINOM.INV".to_string(),
            );
        }

        let n = trials as u64;

        // Smallest k with CDF(k) >= alpha
        let (mut lo, mut hi) = (0u64, n);
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if binomial_cdf(trials, mid as f64, p).0 >= alpha {
                hi = mid;
            } else {
                lo = mid + 1;
            }
        }

        CalcResult::Number(lo as f64)
    }

    pub(crate) fn fn_negbinom_dist(
        &mut self,
        args: &[Node],
        cell: CellReferenceIndex,
    ) -> CalcResult {
        if args.len() != 4 {
            return CalcResult::new_args_number_error(cell);
        }

        // Rounded down, not towards zero: anything negative, however small,
        // is out of range
        let number_f = match self.get_number(&args[0], cell) {
            Ok(f) => f.floor(),
            Err(e) => return e,
        };
        let number_s = match self.get_number(&args[1], cell) {
            Ok(f) => f.trunc(),
            Err(e) => return e,
        };
        let probability_s = match self.get_number(&args[2], cell) {
            Ok(f) => f,
            Err(e) => return e,
        };
        let cumulative = match self.get_boolean(&args[3], cell) {
            Ok(b) => b,
            Err(e) => return e,
        };

        if number_f < 0.0 || number_s < 1.0 || probability_s <= 0.0 || probability_s >= 1.0 {
            return CalcResult::Error {
                error: Error::NUM,
                origin: cell,
                message: "Invalid parameter for NEGBINOM.DIST".to_string(),
            };
        }

        // Guard against absurdly large failures that won't fit in u64
        if number_f > (u64::MAX as f64) {
            return CalcResult::Error {
                error: Error::NUM,
                origin: cell,
                message: "Invalid parameter for NEGBINOM.DIST".to_string(),
            };
        }

        // With r = number_s successes wanted: the probability of at most f
        // failures before them is I_p(r, f + 1), and that of exactly f is
        // C(f + r - 1, f) p^r (1 - p)^f, which is p / (r + f) times the
        // density of the beta distribution of the same parameters
        let complement = 1.0 - probability_s;
        let result = if cumulative {
            incomplete_beta(number_s, number_f + 1.0, probability_s, complement).0
        } else {
            beta_density(number_s, number_f + 1.0, probability_s, complement) * probability_s
                / (number_s + number_f)
        };

        if !result.is_finite() {
            return CalcResult::Error {
                error: Error::NUM,
                origin: cell,
                message: "Invalid parameter for NEGBINOM.DIST".to_string(),
            };
        }

        CalcResult::Number(result)
    }

    // NEGBINOMDIST(number_f, number_s, probability_s) — always PMF (cumulative=FALSE), 3 args
    pub(crate) fn fn_negbinomdist_compat(
        &mut self,
        args: &[Node],
        cell: CellReferenceIndex,
    ) -> CalcResult {
        if args.len() != 3 {
            return CalcResult::new_args_number_error(cell);
        }
        let mut new_args = args.to_vec();
        new_args.push(Node::BooleanKind(false));
        self.fn_negbinom_dist(&new_args, cell)
    }
}
