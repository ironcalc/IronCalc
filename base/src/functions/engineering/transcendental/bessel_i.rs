/// Modified Bessel function of the first kind, from its power series:
///
/// I_n(x) = Σ (x/2)^(2k+n) / (k! (n+k)!)
///
/// All the terms have the same sign, so nothing cancels and it is accurate for every x, except
/// for very large orders (n > 1000 or so), where the first term can underflow. The result is then
/// 0 or loses digits, although the exact value is still representable (it is below 1e-280).
pub(crate) fn bessel_i(n: i32, x: f64) -> f64 {
    if n < 0 {
        return f64::NAN;
    }

    let half_x = x / 2.0;
    let mut term = 1.0;
    for k in 1..=n {
        term *= half_x / k as f64;
        // It will not change any more, and n can be huge
        if term == 0.0 || !term.is_finite() {
            return term;
        }
    }

    let n = n as f64;
    let mut result = term;
    let mut k = 1.0;
    // Overflows to infinity for |x| > 713, as the function does
    while result.is_finite() {
        term *= half_x / k * (half_x / (n + k));
        if result + term == result {
            break;
        }
        result += term;
        k += 1.0;
    }
    result
}
