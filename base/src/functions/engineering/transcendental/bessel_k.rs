/// K_0(x) and K_1(x) for x > 0, from their integral representation:
///
/// K_n(x) = ∫ exp(-x cosh(t)) cosh(n t) dt, for t from 0 to infinity
///
/// The trapezoidal rule converges exponentially for this integral. The step follows the width of
/// the integrand, which is close to a Gaussian of width 1/sqrt(x) for large x.
fn bessel_k0_k1(x: f64) -> (f64, f64) {
    let step = f64::min(0.25, 0.65 / x.sqrt());
    let mut k0 = 0.5;
    let mut k1 = 0.5;
    let mut i = 1.0;
    loop {
        // cosh(t) - 1 = 2 sinh^2(t/2)
        let sinh = (i * step / 2.0).sinh();
        let cosh_minus_1 = 2.0 * sinh * sinh;
        let weight = (-x * cosh_minus_1).exp();
        if weight == 0.0 {
            break;
        }
        k0 += weight;
        k1 += weight * (cosh_minus_1 + 1.0);
        i += 1.0;
    }
    let scale = step * (-x).exp();
    (k0 * scale, k1 * scale)
}

/// Modified Bessel function of the second kind
pub(crate) fn bessel_k(n: i32, x: f64) -> f64 {
    // The sum in bessel_k0_k1 only ends if x is finite
    if x.is_nan() || x <= 0.0 || n < 0 {
        return f64::NAN;
    }
    if x.is_infinite() {
        return 0.0;
    }

    let (mut bkm, mut bk) = bessel_k0_k1(x);
    if n == 0 {
        return bkm;
    }

    // Perform upward recurrence for all x
    let tox = 2.0 / x;
    for j in 1..n {
        // It will not change any more, and n can be huge
        if bk == 0.0 || bk.is_infinite() {
            break;
        }
        (bkm, bk) = (bk, bkm + (j as f64) * tox * bk);
    }
    bk
}
