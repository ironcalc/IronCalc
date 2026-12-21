//! The regularized incomplete beta function
//!
//!   I_x(a, b) = B(x; a, b) / B(a, b),   a > 0, b > 0, 0 <= x <= 1
//!
//! its complement 1 - I_x(a, b) = I_y(b, a) with y = 1 - x, and the inverse
//! in x. I_x(a, b) is the cumulative distribution function of the beta
//! distribution, and with it of the binomial, negative binomial, Student's t
//! and F distributions.
//!
//! The functions here take both x and y = 1 - x, and the inverse gives both:
//! when one of them is tiny the other is 1 in a double and says nothing.
//! Likewise they give both I and its complement, the smaller one computed
//! and the other one as 1 minus it, so both keep their relative precision.
//!
//! References:
//!
//! * A. R. DiDonato, A. H. Morris, "Algorithm 708: Significant digit
//!   computation of the incomplete beta function ratios", ACM TOMS 18 (1992).
//! * NIST Digital Library of Mathematical Functions, section 8.17.

use super::incomplete_gamma::{ln_gamma_1p, log1pmx, stirling_ratio};
use libm::{erfc, lgamma};
use std::f64::consts::{FRAC_2_SQRT_PI, PI, SQRT_2};

/// More than the continued fraction needs: a guard against looping forever.
const MAX_ITERATIONS: usize = 1_000_000;

/// x b - y a, which is zero at the mean of the distribution, x = a / (a + b),
/// and a difference of two close numbers around it: taken exactly, from the
/// rounding error of y a.
fn peak_distance(a: f64, b: f64, x: f64, y: f64) -> f64 {
    let ya = y * a;
    x.mul_add(b, -ya) - y.mul_add(a, -ya)
}

/// x^a y^b / B(a, b), for x and y in (0, 1) with x + y = 1.
///
/// With x0 = a / (a + b) and y0 = b / (a + b), where it peaks, it is
///   sqrt(a b / (2 pi (a + b))) (x / x0)^a (y / y0)^b
/// times a ratio of the corrections to Stirling's formula. The two powers
/// nearly cancel around the peak: there, what is left is taken from
/// ln(1 + u) - u, as a (u - ln(1 + u)) and b (v - ln(1 + v)) where
/// a u + b v = 0.
fn beta_prefix(a: f64, b: f64, x: f64, y: f64) -> f64 {
    let sum = a + b;
    // a u = -b v
    let n = peak_distance(a, b, x, y);
    let power = |a: f64, x: f64, n: f64| {
        let u = n / a;
        if u > -0.75 && u < 2.0 {
            a * log1pmx(u)
        } else {
            // Far from the peak: a ln(x / x0) - a u
            let ratio = x * sum / a;
            let ln_ratio = if ratio.is_finite() {
                ratio.ln()
            } else {
                x.ln() + sum.ln() - a.ln()
            };
            a * ln_ratio - n
        }
    };
    let exponent = power(a, x, n) + power(b, y, -n);
    (a * b / (2.0 * PI * sum)).sqrt() * exponent.exp() * stirling_ratio(a) * stirling_ratio(b)
        / stirling_ratio(sum)
}

/// 1 / B(a, b). Infinite if it does not fit in a double.
pub(crate) fn beta_reciprocal(a: f64, b: f64) -> f64 {
    // x^a y^b / B(a, b) at its peak, over the x^a y^b there
    let ln_peak = -a * (b / a).ln_1p() - b * (a / b).ln_1p();
    (a * b / (2.0 * PI * (a + b))).sqrt() * (-ln_peak).exp() * stirling_ratio(a) * stirling_ratio(b)
        / stirling_ratio(a + b)
}

/// x^(a - 1) y^(b - 1) / B(a, b): the density of the beta distribution.
/// Infinite at x = 0 if a < 1, and at y = 0 if b < 1.
pub(crate) fn beta_density(a: f64, b: f64, x: f64, y: f64) -> f64 {
    if x < 0.0 || y < 0.0 {
        0.0
    } else if x == 0.0 {
        if a < 1.0 {
            f64::INFINITY
        } else if a == 1.0 {
            b
        } else {
            0.0
        }
    } else if y == 0.0 {
        if b < 1.0 {
            f64::INFINITY
        } else if b == 1.0 {
            a
        } else {
            0.0
        }
    } else {
        beta_prefix(a, b, x, y) / (x * y)
    }
}

/// The continued fraction of DiDonato and Morris, for which
/// I_x(a, b) = x^a y^b / B(a, b) / (b_0 + a_1 / (b_1 + a_2 / (b_2 + ...)))
/// evaluated with the modified Lentz method. It is the even part of the
/// classic one (DLMF 8.17.22), written so that nothing cancels for x below
/// (a + 1) / (a + b + 2), where it converges quickly.
fn continued_fraction(a: f64, b: f64, x: f64, y: f64) -> f64 {
    const TINY: f64 = 1e-300;
    let guard = |value: f64| if value.abs() < TINY { TINY } else { value };
    // a y - b x + 1, positive on that side
    let lead = 1.0 - peak_distance(a, b, x, y);
    let mut f = guard(a * lead / (a + 1.0));
    let mut c = f;
    let mut d = 0.0;
    for m in 1..MAX_ITERATIONS {
        let m = m as f64;
        let odd = a + 2.0 * m - 1.0;
        let numerator = (a + m - 1.0) * (a + b + m - 1.0) * m * (b - m) * x * x / (odd * odd);
        let denominator =
            m + m * (b - m) * x / odd + (a + m) * (lead + m * (2.0 - x)) / (odd + 2.0);
        d = 1.0 / guard(denominator + numerator * d);
        c = guard(denominator + numerator / c);
        let delta = c * d;
        f *= delta;
        if (delta - 1.0).abs() < f64::EPSILON {
            break;
        }
    }
    f
}

/// The asymptotic expansion is used from this value of the smaller of a and
/// b, where it starts to be the quicker of the two around the mean,
const ASYMPTOTIC_MIN: f64 = 1000.0;
/// and while (a y - b x)^2 is below this many times the smaller of a and b:
/// a few standard deviations from the mean. Further out the continued
/// fraction takes few steps, whatever a and b.
const ASYMPTOTIC_REACH: f64 = 10.0;

/// I_x(a, b) for large a and b and x not above the mean and close to it,
/// where the continued fraction takes more and more steps: the asymptotic
/// expansion of DiDonato and Morris (BASYM in Algorithm 708). It takes
/// lambda = a y - b x >= 0, the distance to the mean.
///
/// With f = -ln((x / x0)^a (y / y0)^b), where x0 and y0 are x and y at the
/// mean, it is
///   erfc(sqrt(f)) / 2 + e^-f (d_1 w J_1 + d_2 w^2 J_2 + ...) 2 / sqrt(pi)
/// times the ratio of the corrections to Stirling's formula. Here w is
/// 1 / sqrt(a (1 + a / b)) for a < b, the J_n are integrals of powers times
/// a Gaussian, that follow a recurrence, and the d_n come from the series
/// that inverts the change of variable.
fn asymptotic(a: f64, b: f64, lambda: f64) -> f64 {
    // Even. In the range above no more than half of them are needed
    const TERMS: usize = 20;
    // 2^(-3/2)
    const E1: f64 = 0.353_553_390_593_273_8;

    let (h, r1, w0) = if a < b {
        let h = a / b;
        (h, (b - a) / b, 1.0 / (a * (1.0 + h)).sqrt())
    } else {
        let h = b / a;
        (h, (b - a) / a, 1.0 / (b * (1.0 + h)).sqrt())
    };
    let r0 = 1.0 / (1.0 + h);

    let f = -(a * log1pmx(-lambda / a) + b * log1pmx(lambda / b));
    let t = (-f).exp();
    if t == 0.0 {
        return 0.0;
    }
    let z0 = f.sqrt();
    let z2 = f + f;

    // Indices from 1, as in the paper
    let mut a0 = [0.0; TERMS + 2];
    let mut b0 = [0.0; TERMS + 2];
    let mut c = [0.0; TERMS + 2];
    let mut d = [0.0; TERMS + 2];
    a0[1] = 2.0 / 3.0 * r1;
    c[1] = -0.5 * a0[1];
    d[1] = -c[1];
    // e^f erfc(sqrt(f)) sqrt(pi) / 4
    let mut j0 = 0.5 / FRAC_2_SQRT_PI * erfc(z0) / t;
    let mut j1 = E1;
    let mut sum = j0 + d[1] * w0 * j1;

    let mut s = 1.0;
    let h2 = h * h;
    let mut hn = 1.0;
    let mut w = w0;
    let mut znm1 = z0 * SQRT_2;
    let mut zn = z2;
    for n in (2..=TERMS).step_by(2) {
        hn *= h2;
        a0[n] = 2.0 * r0 * (1.0 + h * hn) / (n as f64 + 2.0);
        s += hn;
        a0[n + 1] = 2.0 * r1 * s / (n as f64 + 3.0);

        for i in n..=n + 1 {
            let r = -0.5 * (i as f64 + 1.0);
            b0[1] = r * a0[1];
            for m in 2..=i {
                let mut bsum = 0.0;
                for j in 1..m {
                    bsum += (j as f64 * r - (m - j) as f64) * a0[j] * b0[m - j];
                }
                b0[m] = r * a0[m] + bsum / m as f64;
            }
            c[i] = b0[i] / (i as f64 + 1.0);

            let mut dsum = 0.0;
            for j in 1..i {
                dsum += d[i - j] * c[j];
            }
            d[i] = -(dsum + c[i]);
        }

        j0 = E1 * znm1 + (n as f64 - 1.0) * j0;
        j1 = E1 * zn + n as f64 * j1;
        znm1 *= z2;
        zn *= z2;
        w *= w0;
        let t0 = d[n] * w * j0;
        w *= w0;
        let t1 = d[n + 1] * w * j1;
        sum += t0 + t1;
        if t0.abs() + t1.abs() <= 0.25 * f64::EPSILON * sum {
            break;
        }
    }

    let stirling = stirling_ratio(a) * stirling_ratio(b) / stirling_ratio(a + b);
    FRAC_2_SQRT_PI * t * stirling * sum
}

/// With a shape parameter well below 1 the distribution piles up at one end,
/// and the one computed can come out close to 1, leaving few digits for the
/// other. From here on that one is computed too.
const LOPSIDED: f64 = 0.9;

/// ln Γ(b + a) - ln Γ(b) for 0 < a < 1, with the precision of a small a.
fn ln_gamma_step(b: f64, a: f64) -> f64 {
    // Γ(b + a) / Γ(b) = Γ(z + a) / Γ(z) times the product of
    // (b + j) / (b + a + j), for a z = b + n large enough for Stirling
    let mut z = b;
    let mut result = 0.0;
    while z < 10.0 {
        result -= (a / z).ln_1p();
        z += 1.0;
    }
    // ln Γ(z) = (z - 1/2) ln z - z + ln(2 pi) / 2 + 1/(12 z) - 1/(360 z^3) + ...
    // and the difference of two of them, term by term
    const STIRLING: [f64; 8] = [
        1.0 / 12.0,
        -1.0 / 360.0,
        1.0 / 1260.0,
        -1.0 / 1680.0,
        1.0 / 1188.0,
        -691.0 / 360360.0,
        1.0 / 156.0,
        -3617.0 / 122400.0,
    ];
    let r = (a / z).ln_1p();
    let w = 1.0 / (z * z);
    let mut power = 1.0 / z;
    let mut series = 0.0;
    for (k, c) in STIRLING.iter().enumerate() {
        series += c * power * (-(2.0 * k as f64 + 1.0) * r).exp_m1();
        power *= w;
    }
    result + z * log1pmx(a / z) - 0.5 * r + a * (z + a).ln() + series
}

/// 1 - I_x(a, b) for a < 1 and x not above 1/2, where I_x(a, b) is close to
/// 1, from the series in x (DLMF 8.17.7):
/// I_x(a, b) = G x^a (1 + a (c_1 x / (a + 1) + c_2 x^2 / (a + 2) + ...))
/// with G = Γ(a + b) / (Γ(a + 1) Γ(b)) and c_n = (1 - b)(2 - b)...(n - b) / n!.
/// G and x^a are both close to 1: their distances to it are computed, not
/// they.
fn upper_small_a(a: f64, b: f64, x: f64) -> f64 {
    // G - 1 and x^a - 1
    let g = (ln_gamma_step(b, a) - ln_gamma_1p(a)).exp_m1();
    let v = (a * x.ln()).exp_m1();
    let mut c = 1.0;
    let mut sum = 0.0;
    for n in 1..MAX_ITERATIONS {
        let n = n as f64;
        c *= (n - b) * x / n;
        let term = c / (a + n);
        sum += term;
        if term.abs() <= f64::EPSILON * sum.abs() {
            break;
        }
    }
    -(g + (1.0 + g) * (v + (1.0 + v) * a * sum))
}

/// (I_x(a, b), 1 - I_x(a, b)) for a > 0, b > 0 and x, y >= 0 with x + y = 1.
pub(crate) fn incomplete_beta(a: f64, b: f64, x: f64, y: f64) -> (f64, f64) {
    if x <= 0.0 {
        return (0.0, 1.0);
    }
    if y <= 0.0 {
        return (1.0, 0.0);
    }
    // Large a and b, around the mean: the expansion, on the side of x
    let small = a.min(b);
    if small >= ASYMPTOTIC_MIN {
        let n = peak_distance(a, b, x, y);
        if n * n <= ASYMPTOTIC_REACH * small {
            if n <= 0.0 {
                let p = asymptotic(a, b, -n);
                return (p, 1.0 - p);
            }
            let q = asymptotic(b, a, n);
            return (1.0 - q, q);
        }
    }
    // The fraction is for x below the mean, more or less, where I is the
    // smaller of the two: above it, take the complement from the other side
    if x * (a + b + 2.0) < a + 1.0 {
        let p = beta_prefix(a, b, x, y) / continued_fraction(a, b, x, y);
        if p > LOPSIDED && a < 1.0 {
            let q = upper_small_a(a, b, x);
            return (1.0 - q, q);
        }
        (p, 1.0 - p)
    } else {
        let q = beta_prefix(a, b, x, y) / continued_fraction(b, a, y, x);
        if q > LOPSIDED && b < 1.0 {
            let p = upper_small_a(b, a, y);
            return (p, 1.0 - p);
        }
        (1.0 - q, q)
    }
}

/// The (x, y), with x + y = 1, for which I_x(a, b) = p and 1 - I_x(a, b) = q,
/// where p + q = 1: the caller gives both so that the smaller one keeps its
/// precision.
pub(crate) fn inverse_incomplete_beta(a: f64, b: f64, p: f64, q: f64) -> (f64, f64) {
    if p <= 0.0 {
        return (0.0, 1.0);
    }
    if q <= 0.0 {
        return (1.0, 0.0);
    }
    // Solve for the smaller of x and y, the one that can be tiny. Which one
    // it is shows at the middle
    let (half_p, half_q) = incomplete_beta(a, b, 0.5, 0.5);
    let above = if p <= q { p > half_p } else { q < half_q };
    if above {
        let (y, x) = inverse_lower_half(b, a, q, p);
        (x, y)
    } else {
        inverse_lower_half(a, b, p, q)
    }
}

/// The same, knowing that x is at most 1/2.
fn inverse_lower_half(a: f64, b: f64, p: f64, q: f64) -> (f64, f64) {
    // Work with the smaller of the two, which is the precise one
    let lower = p <= q;
    let target = if lower { p } else { q };
    let mut x = inverse_first_guess(a, b, p, q);
    // The solution is kept between these two
    let mut low = 0.0;
    let mut high = 0.5;
    for _ in 0..200 {
        let y = 1.0 - x;
        let (px, qx) = incomplete_beta(a, b, x, y);
        let value = if lower { px } else { qx };
        if value == target {
            break;
        }
        // I grows with x and its complement decreases
        if (value < target) == lower {
            low = x;
        } else {
            high = x;
        }
        // The slope of `value`: plus or minus the density
        let density = beta_density(a, b, x, y);
        let slope = if lower { density } else { -density };
        let ratio = value / target;
        let usable = density > 0.0 && density.is_finite() && value > 0.0;
        let mut next = if !usable {
            f64::NAN
        } else if !(0.5..=2.0).contains(&ratio) {
            // Far away: Newton's method on the logarithm
            x - value * ratio.ln() / slope
        } else {
            // Halley's method: the second derivative over the first is
            // (a - 1) / x - (b - 1) / y
            let step = (value - target) / slope;
            let curvature = step * ((a - 1.0) / x - (b - 1.0) / y);
            x - step / (1.0 - 0.5 * curvature.clamp(-1.0, 1.0))
        };
        let in_bracket = next > low && next < high;
        if !in_bracket {
            // Out of the bracket, or no step at all: shrink the bracket
            next = if low == 0.0 {
                0.5 * x
            } else {
                0.5 * (low + high)
            };
        }
        let change = (next - x).abs();
        x = next;
        if change <= 2.0 * f64::EPSILON * x {
            break;
        }
    }
    (x, 1.0 - x)
}

/// A first approximation to the inverse, in (0, 1/2].
fn inverse_first_guess(a: f64, b: f64, p: f64, q: f64) -> f64 {
    // For small x, I_x(a, b) is about x^a / (a B(a, b))
    let ln_beta = lgamma(a) + lgamma(b) - lgamma(a + b);
    let small = ((p.ln() + a.ln() + ln_beta) / a).exp();
    if small * (a + b) < 0.2 * (a + 1.0) {
        return small.clamp(f64::MIN_POSITIVE, 0.5);
    }
    // Otherwise, a normal distribution of the same mean and variance. The
    // normal quantile is from Abramowitz and Stegun 26.2.23
    let t = (-2.0 * p.min(q).ln()).sqrt();
    let z = t
        - (2.515517 + t * (0.802853 + t * 0.010328))
            / (1.0 + t * (1.432788 + t * (0.189269 + t * 0.001308)));
    let z = if p < q { -z } else { z };
    let mean = a / (a + b);
    let deviation = (mean * (1.0 - mean) / (a + b + 1.0)).sqrt();
    let guess = mean + z * deviation;
    if guess > 0.0 {
        guess.min(0.5)
    } else {
        small.clamp(f64::MIN_POSITIVE, 0.5)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Computed with mpmath at 300 to 1400 bits, from the series in x
    #[rustfmt::skip]
    const VALUES: [(f64, f64, f64, f64, f64, f64); 28] = [
    // a, b, x, y, I, 1 - I
    (2.0, 3.0, 0.25, 0.75, 0.26171875, 0.73828125),
    (5.0, 7.0, 0.375, 0.625, 0.39855115371756256, 0.6014488462824374),
    (0.5, 0.5, 0.125, 0.875, 0.23005345616261588, 0.7699465438373841),
    (0.5, 4.5, 0.03125, 0.96875, 0.39691567411360595, 0.603084325886394),
    (12.5, 0.5, 0.96875, 0.03125, 0.3777391317572902, 0.6222608682427099),
    (1.5, 20.0, 0.0625, 0.9375, 0.544838158236329, 0.4551618417636711),
    (30.0, 10.0, 0.75, 0.25, 0.4756308182615972, 0.5243691817384027),
    (10.0, 30.0, 0.5, 0.5, 0.9994674901827239, 0.00053250981727615),
    (500.0, 700.0, 0.4140625, 0.5859375, 0.42865497213056664, 0.5713450278694334),
    (500.0, 700.0, 0.46875, 0.53125, 0.9998578799180164, 0.000142120081983509),
    (20000.0, 10000.0, 0.66796875, 0.33203125, 0.6834484062014751, 0.31655159379852493),
    (1000000.0, 1000000.0, 0.5, 0.5, 0.5, 0.5),
    (1000000.0, 2000000.0, 0.33349609375, 0.66650390625, 0.7251158450704693, 0.27488415492953067),
    (3000000.0, 50000.0, 0.9837646484375, 0.0162353515625, 0.9853607597509502, 0.014639240249049825),
    (10000.0, 0.5, 0.99993896484375, 6.103515625e-5, 0.26922138640842, 0.7307786135915799),
    (10000.0, 0.5, 0.9990234375, 0.0009765625, 9.849937557602587e-6, 0.9999901500624424),
    (0.5, 10000.0, 0.0001220703125, 0.9998779296875, 0.8818363815884884, 0.11816361841151159),
    (200000.0, 0.01, 0.9999847412109375, 1.52587890625e-5, 0.00012452829884155485, 0.9998754717011584),
    (0.03, 50000.0, 3.0517578125e-5, 0.999969482421875, 0.9969955126390005, 0.0030044873609993998),
    (1e-8, 0.25, 0.0625, 0.9375, 0.9999999362538164, 6.374618357774498e-8),
    (0.02, 3e-8, 0.9375, 0.0625, 1.5803056814082719e-6, 0.9999984196943186),
    (0.001, 0.001, 0.5, 0.5, 0.5, 0.5),
    (0.1, 0.2, 0.001953125, 0.998046875, 0.36711369525954046, 0.6328863047404596),
    (1e-10, 5.0, 1e-20, 1.0, 0.9999999956031631, 4.396836842995789e-9),
    (8.0, 0.33, 4e-15, 0.999999999999996, 5.927177492331966e-117, 1.0),
    (40.0, 60.0, 0.0078125, 0.9921875, 2.703424651012254e-57, 1.0),
    (300.0, 200.0, 0.984375, 0.015625, 1.0, 1.6265255121772806e-219),
    (2.5, 1000.0, 0.25, 0.75, 1.0, 3.4458936320881225e-122),
    ];

    // Huge a and b around the mean. Computed with mpmath at 70 digits, by
    // quadrature of the density
    #[rustfmt::skip]
    #[allow(clippy::excessive_precision)]
    const HUGE_VALUES: [(f64, f64, f64, f64, f64, f64); 15] = [
    (75095120.86698966, 195700859.38178974, 0.27721518058751826, 0.7227848194124817, 0.00017244317796875436, 0.9998275568220313),
    (64820883.21169093, 8107358476.2678175, 0.00793630465980455, 0.9920636953401955, 0.9999964589206392, 3.5410793608527906e-06),
    (2994907003.535037, 7123137637.337501, 0.2959901724877012, 0.7040098275122988, 0.07773345022187772, 0.9222665497781223),
    (327832474.6119763, 62818145067.844734, 0.005183553301469246, 0.9948164466985308, 2.941649126756e-177, 1.0),
    (193667182516.1315, 8423863778.523917, 0.9583165315044162, 0.0416834684955838, 0.5355486199916215, 0.46445138000837854),
    (516402135860.603, 1264657588.6921966, 0.997556937876762, 0.0024430621232379712, 0.16536550833476815, 0.8346344916652318),
    (1881030833298.3723, 33760032.0132349, 0.9999819975881519, 1.800241184812812e-05, 2.3056253113622343e-71, 1.0),
    (62056417369.53217, 2056921150118.4456, 0.029286299092275536, 0.9707137009077245, 0.9921947752907095, 0.007805224709290461),
    (2544844524131.971, 2122520177.1459515, 0.9991666402948239, 0.0008333597051760622, 0.335764059614592, 0.664235940385408),
    (10751272.12988014, 24737944106896.285, 4.345641836378533e-07, 0.9999995654358164, 0.3752449815186926, 0.6247550184813074),
    (80649233158246.61, 3711712139174.56, 0.9560019729592502, 0.04399802704074984, 0.05484342435439824, 0.9451565756456017),
    (477197060.627898, 367027170088666.7, 1.300224713784992e-06, 0.9999986997752862, 0.8358812030004328, 0.16411879699956725),
    (15302619.102527333, 405400782844941.7, 3.770596879171251e-08, 0.9999999622940312, 1.1066354900547585e-05, 0.9999889336450994),
    (36239445306920.39, 555732778368448.44, 0.06121812420447148, 0.9387818757955285, 0.002750650375015694, 0.9972493496249843),
    (8291416498110.448, 639559203268629.8, 0.012798339946278436, 0.9872016600537216, 0.07937702538830285, 0.9206229746116972),
    ];

    fn relative_error(value: f64, expected: f64) -> f64 {
        ((value - expected) / expected).abs()
    }

    /// The precision to expect of a value: a few units in the last place,
    /// plus those lost in the exponential of its logarithm.
    fn tolerance(expected: f64) -> f64 {
        (32.0 + 2.0 * expected.ln().abs()) * f64::EPSILON
    }

    #[test]
    fn values() {
        for (a, b, x, y, p, q) in VALUES.into_iter().chain(HUGE_VALUES) {
            let (p1, q1) = incomplete_beta(a, b, x, y);
            assert!(
                relative_error(p1, p) < tolerance(p),
                "I({a}, {b}, {x}) = {p1}, not {p}"
            );
            assert!(
                relative_error(q1, q) < tolerance(q),
                "1 - I({a}, {b}, {x}) = {q1}, not {q}"
            );
            // The same from the other end
            let (q2, p2) = incomplete_beta(b, a, y, x);
            assert!(relative_error(p2, p) < tolerance(p));
            assert!(relative_error(q2, q) < tolerance(q));
        }
    }

    #[test]
    fn inverse() {
        for (a, b, x, y, p, q) in VALUES.into_iter().chain(HUGE_VALUES) {
            let (x1, y1) = inverse_incomplete_beta(a, b, p, q);
            // An error in p moves the smaller of x and y by that over the density
            let density = beta_density(a, b, x, y);
            let condition = (p.min(q) / (x.min(y) * density)).max(1.0);
            let error = if x <= y {
                relative_error(x1, x)
            } else {
                relative_error(y1, y)
            };
            assert!(
                error < 64.0 * condition * f64::EPSILON,
                "inverse({a}, {b}, {p}, {q}) = ({x1}, {y1}), not ({x}, {y})"
            );
        }
    }

    #[test]
    fn limits() {
        assert_eq!(incomplete_beta(2.0, 3.0, 0.0, 1.0), (0.0, 1.0));
        assert_eq!(incomplete_beta(2.0, 3.0, 1.0, 0.0), (1.0, 0.0));
        assert_eq!(inverse_incomplete_beta(2.0, 3.0, 0.0, 1.0), (0.0, 1.0));
        assert_eq!(inverse_incomplete_beta(2.0, 3.0, 1.0, 0.0), (1.0, 0.0));
        assert_eq!(beta_density(0.5, 2.0, 0.0, 1.0), f64::INFINITY);
        assert_eq!(beta_density(1.0, 3.0, 0.0, 1.0), 3.0);
        assert_eq!(beta_density(2.0, 3.0, 0.0, 1.0), 0.0);
        assert_eq!(beta_density(2.0, 0.5, 1.0, 0.0), f64::INFINITY);
        assert_eq!(beta_density(4.0, 1.0, 1.0, 0.0), 4.0);
        assert_eq!(beta_density(2.0, 3.0, 1.0, 0.0), 0.0);
    }

    #[test]
    fn exact_cases() {
        for x in [1e-300, 1e-20, 0.001, 0.25, 0.5, 0.75, 0.999] {
            let y = 1.0 - x;
            for c in [1e-6, 0.3, 1.0, 2.5, 40.0, 3000.0] {
                // I_x(a, 1) = x^a
                let (p, _) = incomplete_beta(c, 1.0, x, y);
                let expected = x.powf(c);
                if expected > 0.0 {
                    assert!(relative_error(p, expected) < tolerance(p), "I({c}, 1, {x})");
                }
                // 1 - I_x(1, b) = y^b
                let (_, q) = incomplete_beta(1.0, c, x, y);
                let expected = y.powf(c);
                if expected > 0.0 {
                    assert!(relative_error(q, expected) < tolerance(q), "I(1, {c}, {x})");
                }
            }
        }
        // Symmetric distributions have I = 1/2 in the middle
        for a in [1e-5, 0.5, 1.0, 7.0, 999.0, 1e3, 1e6, 1e9, 1e12, 1e15] {
            let (p, q) = incomplete_beta(a, a, 0.5, 0.5);
            assert!(
                (p - 0.5).abs() < 1e-14 && (q - 0.5).abs() < 1e-14,
                "I({a}, {a}, 1/2)"
            );
        }
    }

    #[test]
    fn inverse_in_the_tails() {
        for (a, b) in [
            (0.5, 0.5),
            (0.02, 3.0),
            (1.0, 1.0),
            (2.0, 30.0),
            (5e3, 0.5),
            (1e4, 2e4),
        ] {
            for tail in [1e-300, 1e-100, 1e-30, 1e-10, 0.01, 0.4] {
                for (p, q) in [(tail, 1.0 - tail), (1.0 - tail, tail)] {
                    let (x, y) = inverse_incomplete_beta(a, b, p, q);
                    if x == 0.0 || y == 0.0 {
                        // Too close to an end for a double
                        continue;
                    }
                    // How well it can come back to `tail` at the (x, y)
                    // found: a rounding of the smaller one moves it by the
                    // density times that
                    let reachable =
                        1e-11 + 4.0 * f64::EPSILON * x.min(y) * beta_density(a, b, x, y) / tail;
                    let (p1, q1) = incomplete_beta(a, b, x, y);
                    let value = if p < q { p1 } else { q1 };
                    assert!(
                        relative_error(value, tail) < reachable,
                        "inverse({a}, {b}, {p}, {q}) = ({x}, {y}), where it is {value}"
                    );
                }
            }
        }
    }
}
