use super::binom::binomial_pmf;
use crate::expressions::types::CellReferenceIndex;
use crate::functions::math_and_trigonometry::factorial::binomial;
use crate::{
    calc_result::CalcResult, expressions::parser::Node, expressions::token::Error, model::Model,
};

/// Integers are exact in a double below 2^53.
const EXACT_INTEGER_LIMIT: f64 = 9007199254740992.0;

/// The probability of k successes in a sample of n, taken without replacement
/// from a population of size `total` of which `successes` are successes:
/// C(successes, k) C(total - successes, n - k) / C(total, n).
///
/// The binomial coefficients overflow long before the probability does.
/// With p = n / total, each one is the probability of a binomial
/// distribution over a power of p and one of 1 - p, and the powers cancel
/// (C. Loader, "Fast and accurate computation of binomial probabilities",
/// 2000).
fn hypergeometric_pmf(k: f64, n: f64, successes: f64, total: f64) -> f64 {
    let failures = total - successes;
    if k < 0.0 || k > n || k > successes || n - k > failures {
        return 0.0;
    }
    // The two on top add up, over k, to the one below: while that one is an
    // exact integer in a double so are they, and their product
    let ways = binomial(total, n);
    if ways < EXACT_INTEGER_LIMIT {
        return binomial(successes, k) * binomial(failures, n - k) / ways;
    }
    let p = n / total;
    binomial_pmf(successes, k, p) * binomial_pmf(failures, n - k, p) / binomial_pmf(total, n, p)
}

/// The probability of k successes or fewer.
fn hypergeometric_cdf(k: f64, n: f64, successes: f64, total: f64) -> f64 {
    let failures = total - successes;
    // The sum of the tail that k is in, from k outwards: the terms fall
    // faster and faster. Each is the one before times a ratio of counts
    let tail = |k: f64, successes: f64, failures: f64| {
        let mut term = 1.0;
        let mut sum = 1.0;
        let mut j = k;
        while j > 0.0 {
            term *= j * (failures - n + j) / ((n - j + 1.0) * (successes - j + 1.0));
            sum += term;
            if term <= f64::EPSILON * sum {
                break;
            }
            j -= 1.0;
        }
        sum * hypergeometric_pmf(k, n, successes, total)
    };
    if k * total <= n * successes {
        // Below the mean
        tail(k, successes, failures)
    } else if k >= n.min(successes) {
        1.0
    } else {
        // Above it: the failures, from the other end
        1.0 - tail(n - k - 1.0, failures, successes)
    }
}

impl<'a> Model<'a> {
    // =HYPGEOM.DIST(sample_s, number_sample, population_s, number_pop, cumulative)
    pub(crate) fn fn_hyp_geom_dist(
        &mut self,
        args: &[Node],
        cell: CellReferenceIndex,
    ) -> CalcResult {
        if args.len() != 5 {
            return CalcResult::new_args_number_error(cell);
        }

        // sample_s (number of successes in the sample)
        let sample_s = match self.get_number_no_bools(&args[0], cell) {
            Ok(f) => f.trunc(),
            Err(e) => return e,
        };

        // number_sample (sample size)
        let number_sample = match self.get_number_no_bools(&args[1], cell) {
            Ok(f) => f.trunc(),
            Err(e) => return e,
        };

        // population_s (number of successes in the population)
        let population_s = match self.get_number_no_bools(&args[2], cell) {
            Ok(f) => f.trunc(),
            Err(e) => return e,
        };

        // number_pop (population size)
        let number_pop = match self.get_number_no_bools(&args[3], cell) {
            Ok(f) => f.trunc(),
            Err(e) => return e,
        };

        let cumulative = match self.get_boolean(&args[4], cell) {
            Ok(b) => b,
            Err(e) => return e,
        };

        if sample_s < 0.0 || sample_s > f64::min(number_sample, population_s) {
            return CalcResult::Error {
                error: Error::NUM,
                origin: cell,
                message: "Invalid parameters for HYPGEOM.DIST".to_string(),
            };
        }

        if sample_s < f64::max(0.0, number_sample + population_s - number_pop) {
            return CalcResult::Error {
                error: Error::NUM,
                origin: cell,
                message: "Invalid parameters for HYPGEOM.DIST".to_string(),
            };
        }

        if number_sample <= 0.0 || number_sample > number_pop {
            return CalcResult::Error {
                error: Error::NUM,
                origin: cell,
                message: "Invalid parameters for HYPGEOM.DIST".to_string(),
            };
        }

        if population_s <= 0.0 || population_s > number_pop {
            return CalcResult::Error {
                error: Error::NUM,
                origin: cell,
                message: "Invalid parameters for HYPGEOM.DIST".to_string(),
            };
        }

        let prob = if cumulative {
            hypergeometric_cdf(sample_s, number_sample, population_s, number_pop)
        } else {
            hypergeometric_pmf(sample_s, number_sample, population_s, number_pop)
        };

        if !prob.is_finite() {
            return CalcResult::Error {
                error: Error::NUM,
                origin: cell,
                message: "Invalid result for HYPGEOM.DIST".to_string(),
            };
        }

        CalcResult::Number(prob)
    }

    // HYPGEOMDIST(sample_s, number_sample, population_s, number_pop) — always PMF (cumulative=FALSE)
    pub(crate) fn fn_hypgeomdist_compat(
        &mut self,
        args: &[Node],
        cell: CellReferenceIndex,
    ) -> CalcResult {
        if args.len() != 4 {
            return CalcResult::new_args_number_error(cell);
        }
        let mut new_args = args.to_vec();
        new_args.push(Node::BooleanKind(false));
        self.fn_hyp_geom_dist(&new_args, cell)
    }
}
