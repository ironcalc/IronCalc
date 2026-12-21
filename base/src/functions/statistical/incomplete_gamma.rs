//! The regularized incomplete gamma functions
//!
//!   P(a, x) = γ(a, x) / Γ(a),   Q(a, x) = Γ(a, x) / Γ(a) = 1 - P(a, x)
//!
//! for a > 0 and x >= 0, and the inverse in x. P(a, x) is the cumulative
//! distribution function of a gamma distribution of shape a and scale 1, and
//! with it of the chi-squared and Poisson distributions.
//!
//! The smaller of P and Q is always the one computed, and the other is its
//! complement, so both keep their relative precision however small they are.
//! That precision is a few units in the last place, plus what the exponential
//! in x^a e^-x loses: about |ln v| units for a value v. In practice 14 to 15
//! digits where the probabilities are not tiny, and 12 to 13 at 1e-300.
//!
//! Four methods, by region:
//!
//! * the power series of γ(a, x), where P is the smaller one,
//! * the continued fraction of Γ(a, x), where Q is the smaller one,
//! * a series for Γ(a, x) when both a and x are small, where the continued
//!   fraction would take too long,
//! * Temme's uniform asymptotic expansion when a is large and x is close to
//!   a, where the first two would need about sqrt(a) terms.
//!
//! References:
//!
//! * A. R. DiDonato, A. H. Morris, "Computation of the incomplete gamma
//!   function ratios and their inverse", ACM TOMS 12 (1986).
//! * N. M. Temme, "The asymptotic expansion of the incomplete gamma
//!   functions", SIAM J. Math. Anal. 10 (1979).
//! * NIST Digital Library of Mathematical Functions, chapter 8.

use libm::{erfc, lgamma, tgamma};
use std::f64::consts::PI;

/// The coefficients of Temme's expansion: row k has those of c_k(eta) as a
/// power series in eta (DLMF 8.12.9 to 8.12.12). They are rational numbers,
/// here rounded to the closest double. Ten rows of eighteen are enough for
/// a >= 20 and |x - a| < 0.3 a.
#[rustfmt::skip]
const TEMME: [[f64; 18]; 10] = [
    [
        -0.3333333333333333,
        0.08333333333333333,
        -0.014814814814814815,
        0.0011574074074074073,
        0.0003527336860670194,
        -0.0001787551440329218,
        3.919263178522438e-05,
        -2.185448510679992e-06,
        -1.85406221071516e-06,
        8.296711340953087e-07,
        -1.7665952736826078e-07,
        6.707853543401498e-09,
        1.0261809784240309e-08,
        -4.382036018453353e-09,
        9.14769958223679e-10,
        -2.5514193994946248e-11,
        -5.830772132550426e-11,
        2.4361948020667415e-11,
    ],
    [
        -0.001851851851851852,
        -0.003472222222222222,
        0.0026455026455026454,
        -0.0009902263374485596,
        0.00020576131687242798,
        -4.018775720164609e-07,
        -1.8098550334489977e-05,
        7.64916091608111e-06,
        -1.6120900894563446e-06,
        4.647127802807434e-09,
        1.378633446915721e-07,
        -5.752545603517705e-08,
        1.1951628599778148e-08,
        -1.7543241719747647e-11,
        -1.0091543710600413e-09,
        4.162792991842583e-10,
        -8.56390702649298e-11,
        6.067215101604758e-14,
    ],
    [
        0.004133597883597883,
        -0.0026813271604938273,
        0.0007716049382716049,
        2.0093878600823047e-06,
        -0.0001073665322636516,
        5.2923448829120125e-05,
        -1.2760635188618728e-05,
        3.423578734096138e-08,
        1.3721957309062934e-06,
        -6.298992138380055e-07,
        1.4280614206064242e-07,
        -2.0477098421990866e-10,
        -1.409252991086752e-08,
        6.228974084922022e-09,
        -1.3670488396617114e-09,
        9.428356159014678e-13,
        1.2872252400089318e-10,
        -5.5645956134363323e-11,
    ],
    [
        0.0006494341563786008,
        0.00022947209362139917,
        -0.0004691894943952557,
        0.00026772063206283885,
        -7.561801671883977e-05,
        -2.396505113867297e-07,
        1.1082654115347302e-05,
        -5.6749528269915965e-06,
        1.4230900732435883e-06,
        -2.7861080291528143e-11,
        -1.6958404091930278e-07,
        8.099464905388083e-08,
        -1.9111168485973655e-08,
        2.3928620439808118e-12,
        2.0620131815488797e-09,
        -9.460496661855133e-10,
        2.1541049775774907e-10,
        -1.388823336813903e-14,
    ],
    [
        -0.0008618882909167117,
        0.0007840392217200666,
        -0.0002990724803031902,
        -1.4638452578843418e-06,
        6.641498215465122e-05,
        -3.968365047179435e-05,
        1.1375726970678419e-05,
        2.507497226237533e-10,
        -1.6954149536558305e-06,
        8.907507532205309e-07,
        -2.292934834000805e-07,
        2.956794137544049e-11,
        2.8865829742708783e-08,
        -1.4189739437803219e-08,
        3.4463580499464896e-09,
        -2.3024517174528067e-13,
        -3.9409233028046403e-10,
        1.86023389685045e-10,
    ],
    [
        -0.00033679855336635813,
        -6.972813758365857e-05,
        0.0002772753244959392,
        -0.00019932570516188847,
        6.797780477937208e-05,
        1.419062920643967e-07,
        -1.3594048189768693e-05,
        8.018470256334202e-06,
        -2.291481176508095e-06,
        -3.252473551298454e-10,
        3.4652846491085265e-07,
        -1.8447187191171344e-07,
        4.8240967037894184e-08,
        -1.7989466721743514e-14,
        -6.306194500013523e-09,
        3.162417628774568e-09,
        -7.840924253697429e-10,
        5.192679165254041e-15,
    ],
    [
        0.0005313079364639922,
        -0.0005921664373536939,
        0.0002708782096718045,
        7.902353232660328e-07,
        -8.153969367561969e-05,
        5.61168275310625e-05,
        -1.8329116582843375e-05,
        -3.0796134506033047e-09,
        3.465155368803609e-06,
        -2.0291327396058603e-06,
        5.788792863149004e-07,
        2.338630673826657e-13,
        -8.828600746330484e-08,
        4.7435958880408125e-08,
        -1.2545415020710383e-08,
        8.649648858010293e-14,
        1.6846058979264062e-09,
        -8.575492823577594e-10,
    ],
    [
        0.00034436760689237765,
        5.171790908260592e-05,
        -0.00033493161081142234,
        0.0002812695154763237,
        -0.00010976582244684731,
        -1.2741009095484485e-07,
        2.7744451511563645e-05,
        -1.8263488805711332e-05,
        5.7876949497350525e-06,
        4.93875893393627e-10,
        -1.0595367014026043e-06,
        6.166714376110408e-07,
        -1.7562973359060463e-07,
        -1.297447328701544e-12,
        2.695423606288966e-08,
        -1.4578352908731272e-08,
        3.887645959386175e-09,
        -3.881002251019412e-17,
    ],
    [
        -0.0006526239185953094,
        0.0008394987206720873,
        -0.000438297098541721,
        -6.969091458420552e-07,
        0.00016644846642067547,
        -0.00012783517679769218,
        4.629953263691304e-05,
        4.557909867922708e-09,
        -1.0595271125805195e-05,
        6.783342904865167e-06,
        -2.1075476666258803e-06,
        -1.7213731432817144e-11,
        3.773587741611098e-07,
        -2.1867506700122867e-07,
        6.220228804018927e-08,
        6.597703826733e-16,
        -9.590386497425686e-09,
        5.213214492280807e-09,
    ],
    [
        -0.0005967612901927463,
        -7.204895416020011e-05,
        0.0006782308837667328,
        -0.0006401475260262758,
        0.00027750107634328704,
        1.819700838046515e-07,
        -8.479507117068503e-05,
        6.105192082501531e-05,
        -2.1073920183404862e-05,
        -8.858589014125599e-10,
        4.5284535953805374e-06,
        -2.8427815022504407e-06,
        8.708234177864641e-07,
        3.6886101871706966e-12,
        -1.534469519070206e-07,
        8.862466778790695e-08,
        -2.5184812301826817e-08,
        -1.0225912098215092e-14,
    ],
];

/// From this `a` on, and for x within `TEMME_WIDTH * a` of a, Temme's
/// expansion is used.
const TEMME_MIN_A: f64 = 20.0;
const TEMME_WIDTH: f64 = 0.3;

/// More than any of the series needs: a guard against looping forever.
const MAX_ITERATIONS: usize = 100_000;

/// ln(1 + x) - x, without the cancellation for small x.
pub(super) fn log1pmx(x: f64) -> f64 {
    let in_series_range = x > -0.75 && x < 2.0;
    if !in_series_range {
        return x.ln_1p() - x;
    }
    // With z = x / (2 + x): ln(1 + x) = 2 atanh(z) and x = 2 z / (1 - z), so
    // ln(1 + x) - x = -x z + 2 z^3 (1/3 + z^2/5 + z^4/7 + ...)
    let z = x / (2.0 + x);
    let z2 = z * z;
    let mut power = 1.0;
    let mut sum = 0.0;
    let mut k = 3.0;
    loop {
        let term = power / k;
        sum += term;
        if term < f64::EPSILON * sum {
            break;
        }
        power *= z2;
        k += 2.0;
    }
    2.0 * z * z2 * sum - x * z
}

/// a^a e^-a sqrt(2 pi / a) / Γ(a): Stirling's approximation over Γ(a), which
/// tends to 1 for large a.
pub(super) fn stirling_ratio(a: f64) -> f64 {
    if a < 10.0 {
        return a.powf(a) * (-a).exp() * (2.0 * PI / a).sqrt() / tgamma(a);
    }
    // ln Γ(a) - ln(Stirling) = 1/(12 a) - 1/(360 a^3) + 1/(1260 a^5) - ...
    let w = 1.0 / (a * a);
    let series = (1.0 / 12.0
        + w * (-1.0 / 360.0
            + w * (1.0 / 1260.0
                + w * (-1.0 / 1680.0
                    + w * (1.0 / 1188.0
                        + w * (-691.0 / 360360.0
                            + w * (1.0 / 156.0 + w * (-3617.0 / 122400.0))))))))
        / a;
    (-series).exp()
}

/// x^a e^-x / Γ(a), for a > 0 and x > 0. Over x it is the density of the
/// gamma distribution of shape a.
fn gamma_prefix(a: f64, x: f64) -> f64 {
    if a < 1.0 {
        // Γ(a) = Γ(a + 1) / a, and Γ(a + 1) is close to 1
        return (a * x.ln() - x).exp() * a / tgamma(a + 1.0);
    }
    // x^a e^-x = a^a e^-a exp(a (ln(x/a) - (x - a)/a)), which keeps the
    // precision where it matters, with x close to a
    let sigma = (x - a) / a;
    let exponent = if sigma > -0.75 && sigma < 2.0 {
        a * log1pmx(sigma)
    } else {
        a * (x / a).ln() - (x - a)
    };
    (a / (2.0 * PI)).sqrt() * exponent.exp() * stirling_ratio(a)
}

/// x^(a - 1) e^-x / Γ(a): the density at x of the gamma distribution of shape
/// a and scale 1. Infinite at x = 0 if a < 1.
pub(crate) fn gamma_density(a: f64, x: f64) -> f64 {
    if x < 0.0 || x == f64::INFINITY {
        0.0
    } else if x == 0.0 {
        if a < 1.0 {
            f64::INFINITY
        } else if a == 1.0 {
            1.0
        } else {
            0.0
        }
    } else {
        gamma_prefix(a, x) / x
    }
}

/// P(a, x) from the series
/// γ(a, x) = x^a e^-x (1/a) (1 + x/(a + 1) + x^2/((a + 1)(a + 2)) + ...)
fn lower_series(a: f64, x: f64) -> f64 {
    let mut term = 1.0;
    let mut sum = 1.0;
    let mut n = a;
    for _ in 0..MAX_ITERATIONS {
        n += 1.0;
        term *= x / n;
        sum += term;
        if term < f64::EPSILON * sum {
            break;
        }
    }
    gamma_prefix(a, x) * sum / a
}

/// Q(a, x) from the continued fraction
/// Γ(a, x) = x^a e^-x / (x + 1 - a - 1 (1 - a) / (x + 3 - a - 2 (2 - a) / (x + 5 - a - ...)))
/// evaluated with the modified Lentz method.
fn upper_continued_fraction(a: f64, x: f64) -> f64 {
    const TINY: f64 = 1e-300;
    let mut b = x + 1.0 - a;
    let mut c = 1.0 / TINY;
    let mut d = 1.0 / b;
    let mut h = d;
    for i in 1..MAX_ITERATIONS {
        let i = i as f64;
        let an = -i * (i - a);
        b += 2.0;
        d = an * d + b;
        if d.abs() < TINY {
            d = TINY;
        }
        c = b + an / c;
        if c.abs() < TINY {
            c = TINY;
        }
        d = 1.0 / d;
        let delta = d * c;
        h *= delta;
        if (delta - 1.0).abs() < f64::EPSILON {
            break;
        }
    }
    gamma_prefix(a, x) * h
}

/// (ζ(k) - 1) / k for k = 2, 3, ..., the coefficients of
/// ln Γ(1 + a) = -ln(1 + a) + (1 - γ) a + sum (-1)^k (ζ(k) - 1) a^k / k
const LN_GAMMA_1P: [f64; 21] = [
    0.3224670334241132,
    0.0673523010531981,
    0.020580808427784546,
    0.007385551028673986,
    0.0028905103307415234,
    0.001192753911703261,
    0.0005096695247430425,
    0.00022315475845357939,
    9.945751278180853e-5,
    4.492623673813314e-5,
    2.050721277567069e-5,
    9.439488275268397e-6,
    4.374866789907488e-6,
    2.039215753801366e-6,
    9.55141213040742e-7,
    4.492469198764566e-7,
    2.1207184805554665e-7,
    1.0043224823968099e-7,
    4.7698101693639804e-8,
    2.2711094608943164e-8,
    1.0838659214896955e-8,
];

/// 1 - γ, with γ Euler's constant
const ONE_MINUS_EULER: f64 = 0.422_784_335_098_467_14;

/// ln Γ(1 + a) for 0 < a < 1, without the cancellation for small a.
pub(super) fn ln_gamma_1p(a: f64) -> f64 {
    if a >= 0.25 {
        // 1 + a loses nothing of a that matters
        return lgamma(1.0 + a);
    }
    // The series, alternating: sum (-1)^k c_k a^(k - 1) for k from 2
    let series = LN_GAMMA_1P.iter().rev().fold(0.0, |sum, c| c - a * sum);
    a * (ONE_MINUS_EULER + a * series) - a.ln_1p()
}

/// Γ(1 + a) - 1 for 0 < a < 1, without the cancellation for small a.
fn gamma1pm1(a: f64) -> f64 {
    ln_gamma_1p(a).exp_m1()
}

/// Q(a, x) for a < 1 and small x, from
/// Γ(a, x) = Γ(a) - x^a (1/a - x/(a + 1) + x^2/(2! (a + 2)) - ...)
/// with the two leading terms, which nearly cancel, taken together.
fn upper_small(a: f64, x: f64) -> f64 {
    // Γ(a + 1) - 1 and x^a - 1
    let u = gamma1pm1(a);
    let v = (a * x.ln()).exp_m1();
    let mut term = 1.0;
    let mut sum = 0.0;
    for n in 1..MAX_ITERATIONS {
        let n = n as f64;
        term *= -x / n;
        let t = term / (a + n);
        sum += t;
        if t.abs() <= f64::EPSILON * sum.abs() {
            break;
        }
    }
    ((u - v) - a * (1.0 + v) * sum) / (1.0 + u)
}

/// (P, Q) from Temme's expansion, uniform in x around a for large a:
/// Q(a, x) = erfc(eta sqrt(a/2)) / 2
///           + exp(-a eta^2 / 2) / sqrt(2 pi a) (c_0(eta) + c_1(eta) / a + ...)
/// where eta^2 / 2 = sigma - ln(1 + sigma), with the sign of sigma = (x - a) / a.
fn temme(a: f64, sigma: f64) -> (f64, f64) {
    let half_eta2 = -log1pmx(sigma);
    let eta = (2.0 * half_eta2).sqrt().copysign(sigma);
    let mut sum = 0.0;
    let mut scale = 1.0;
    let mut previous = f64::INFINITY;
    for row in TEMME.iter() {
        let c = row.iter().rev().fold(0.0, |c, d| c * eta + d);
        let term = c * scale;
        // An asymptotic series: stop when the terms stop decreasing
        if term.abs() > previous {
            break;
        }
        sum += term;
        if term.abs() <= f64::EPSILON * sum.abs() {
            break;
        }
        previous = term.abs();
        scale /= a;
    }
    let tail = 0.5 * erfc((a * half_eta2).sqrt());
    let correction = (-a * half_eta2).exp() / (2.0 * PI * a).sqrt() * sum;
    if sigma >= 0.0 {
        let q = tail + correction;
        (1.0 - q, q)
    } else {
        let p = tail - correction;
        (p, 1.0 - p)
    }
}

/// (P(a, x), Q(a, x)) for a > 0 and x >= 0.
pub(crate) fn incomplete_gamma(a: f64, x: f64) -> (f64, f64) {
    if x <= 0.0 {
        return (0.0, 1.0);
    }
    if x == f64::INFINITY {
        return (1.0, 0.0);
    }
    // Whether to compute P, where it is the smaller one, or Q
    let lower = if a < 1.0 {
        if x < 0.5 {
            // x^a, about P, is below 2/3
            -0.4 / x.ln() < a
        } else if x < 1.1 {
            x * 0.75 < a
        } else {
            false
        }
    } else {
        if a >= TEMME_MIN_A && (x - a).abs() < TEMME_WIDTH * a {
            return temme(a, (x - a) / a);
        }
        x < a + 1.0
    };
    if lower {
        let p = lower_series(a, x);
        (p, 1.0 - p)
    } else {
        let q = if a < 1.0 && x < 1.1 {
            upper_small(a, x)
        } else {
            upper_continued_fraction(a, x)
        };
        (1.0 - q, q)
    }
}

/// The x for which P(a, x) = p and Q(a, x) = q, where p + q = 1: the caller
/// gives both so that the smaller one keeps its precision.
pub(crate) fn inverse_incomplete_gamma(a: f64, p: f64, q: f64) -> f64 {
    if p <= 0.0 {
        return 0.0;
    }
    if q <= 0.0 {
        return f64::INFINITY;
    }
    // Work with the smaller of the two, which is the precise one
    let lower = p <= q;
    let target = if lower { p } else { q };
    let mut x = inverse_first_guess(a, p, q);
    // The solution is kept between these two
    let mut low = 0.0;
    let mut high = f64::INFINITY;
    for _ in 0..200 {
        let (px, qx) = incomplete_gamma(a, x);
        let value = if lower { px } else { qx };
        if value == target {
            break;
        }
        // P grows with x and Q decreases
        if (value < target) == lower {
            low = x;
        } else {
            high = x;
        }
        // The slope of `value`: plus or minus the density
        let density = gamma_density(a, x);
        let slope = if lower { density } else { -density };
        let ratio = value / target;
        let usable = density > 0.0 && density.is_finite() && value > 0.0;
        let mut next = if !usable {
            f64::NAN
        } else if !(0.5..=2.0).contains(&ratio) {
            // Far away, where the tails are close to exponentials: Newton's
            // method on the logarithm
            x - value * ratio.ln() / slope
        } else {
            // Halley's method: the second derivative over the first is
            // (a - 1) / x - 1
            let step = (value - target) / slope;
            let curvature = step * ((a - 1.0) / x - 1.0);
            x - step / (1.0 - 0.5 * curvature.clamp(-1.0, 1.0))
        };
        let in_bracket = next > low && next < high;
        if !in_bracket {
            // Out of the bracket, or no step at all: shrink the bracket
            next = if high.is_infinite() {
                2.0 * x
            } else if low == 0.0 {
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
    x
}

/// A first approximation to the inverse.
fn inverse_first_guess(a: f64, p: f64, q: f64) -> f64 {
    // For small x, P(a, x) is about x^a / Γ(a + 1)
    let small = ((p.ln() + lgamma(a + 1.0)) / a).exp();
    if small < 0.2 * (a + 1.0) {
        return small.max(f64::MIN_POSITIVE);
    }
    if a < 1.0 {
        // For large x, Q(a, x) is about x^(a - 1) e^-x / Γ(a)
        let y = -(q.ln() + lgamma(a));
        return if y > 1.0 { y - (1.0 - a) * y.ln() } else { 1.0 };
    }
    // Wilson and Hilferty: (x/a)^(1/3) is close to normal, with mean
    // 1 - 1/(9 a) and variance 1/(9 a). The normal quantile is from
    // Abramowitz and Stegun 26.2.23
    let t = (-2.0 * p.min(q).ln()).sqrt();
    let z = t
        - (2.515517 + t * (0.802853 + t * 0.010328))
            / (1.0 + t * (1.432788 + t * (0.189269 + t * 0.001308)));
    let z = if p < q { -z } else { z };
    let cube_root = 1.0 - 1.0 / (9.0 * a) + z / (3.0 * a.sqrt());
    if cube_root > 0.0 {
        a * cube_root * cube_root * cube_root
    } else {
        small.max(f64::MIN_POSITIVE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Computed with mpmath at 1300 bits, from the series of γ(a, x)
    #[rustfmt::skip]
    const VALUES: [(f64, f64, f64, f64); 37] = [
    // a, x, P(a, x), Q(a, x)
    (0.5, 0.01, 0.1124629160182849, 0.8875370839817152),
    (0.5, 0.3, 0.5614219739190002, 0.4385780260809999),
    (1.0, 0.5, 0.3934693402873666, 0.6065306597126334),
    (2.5, 1.0, 0.15085496391539036, 0.8491450360846097),
    (9.0, 5.0, 0.06809363472184855, 0.9319063652781514),
    (15.0, 2.0, 3.871230404600292e-09, 0.9999999961287696),
    (19.5, 20.0, 0.5744405983560632, 0.4255594016439368),
    (150.0, 60.0, 1.339206924619056e-22, 1.0),
    (5000.0, 3000.0, 3.1206754765185765e-243, 1.0),
    (0.5, 2.0, 0.9544997361036416, 0.04550026389635842),
    (0.5, 30.0, 0.9999999999999906, 9.485737571073848e-15),
    (1.0, 3.0, 0.950212931632136, 0.049787068367863944),
    (2.5, 8.0, 0.9931559260775795, 0.006844073922420431),
    (9.0, 30.0, 0.9999979539240957, 2.0460759042705716e-06),
    (19.5, 21.0, 0.6577941368839135, 0.3422058631160865),
    (150.0, 260.0, 0.99999999999995, 4.992215169140719e-14),
    (5000.0, 7000.0, 1.0, 1.5842193947826072e-140),
    (0.01, 5.0, 0.9999882464805873, 1.175351941275085e-05),
    (1e-10, 0.5, 0.9999999999440227, 5.597735948054988e-11),
    (1e-05, 0.001, 0.9999366865285947, 6.331347140529355e-05),
    (0.01, 0.9, 0.9973736567479489, 0.0026263432520511505),
    (0.2, 0.1, 0.6760432038153432, 0.3239567961846568),
    (0.3, 1.0, 0.9156741562411088, 0.08432584375889124),
    (0.9, 1.05, 0.692141012064783, 0.30785898793521704),
    (20.0, 20.0, 0.52974273316076, 0.47025726683923996),
    (20.0, 14.5, 0.0987759890911879, 0.9012240109088121),
    (25.0, 32.0, 0.911899310516504, 0.08810068948349604),
    (100.0, 100.0, 0.5132987982791487, 0.48670120172085135),
    (100.0, 75.0, 0.003352441498186992, 0.996647558501813),
    (1000.0, 1100.0, 0.99894067674607, 0.0010593232539299773),
    (100000.0, 99500.0, 0.05674182321279226, 0.9432581767872077),
    (1000000.0, 1003000.0, 0.9986382593537824, 0.0013617406462175915),
    (10000000.0, 10000000.0, 0.5000420522087237, 0.4999579477912763),
    (9.0, 0.01, 2.731042725911695e-24, 1.0),
    (300.0, 100.0, 1.818721816730848e-58, 1.0),
    (50.0, 400.0, 1.0, 1.1366407840501794e-109),
    (10000.0, 11000.0, 1.0, 1.6928531496469328e-22),
    ];

    fn relative_error(value: f64, expected: f64) -> f64 {
        ((value - expected) / expected).abs()
    }

    /// The precision to expect of a value: a few units in the last place,
    /// plus those lost in the exponential of its logarithm.
    fn tolerance(expected: f64) -> f64 {
        (8.0 + 2.0 * expected.ln().abs()) * f64::EPSILON
    }

    #[test]
    fn values() {
        for (a, x, p, q) in VALUES {
            let (p1, q1) = incomplete_gamma(a, x);
            assert!(
                relative_error(p1, p) < tolerance(p),
                "P({a}, {x}) = {p1}, not {p}"
            );
            assert!(
                relative_error(q1, q) < tolerance(q),
                "Q({a}, {x}) = {q1}, not {q}"
            );
        }
    }

    #[test]
    fn inverse() {
        for (a, x, p, q) in VALUES {
            let x1 = inverse_incomplete_gamma(a, p, q);
            // An error in p moves x by that over the density
            let condition = (p.min(q) / (x * gamma_density(a, x))).max(1.0);
            assert!(
                relative_error(x1, x) < 16.0 * condition * f64::EPSILON,
                "inverse({a}, {p}, {q}) = {x1}, not {x}"
            );
        }
    }

    #[test]
    fn limits() {
        assert_eq!(incomplete_gamma(3.0, 0.0), (0.0, 1.0));
        assert_eq!(incomplete_gamma(3.0, f64::INFINITY), (1.0, 0.0));
        assert_eq!(incomplete_gamma(3.0, 1e6), (1.0, 0.0));
        assert_eq!(incomplete_gamma(1e6, 10.0), (0.0, 1.0));
        assert_eq!(inverse_incomplete_gamma(3.0, 0.0, 1.0), 0.0);
        assert_eq!(inverse_incomplete_gamma(3.0, 1.0, 0.0), f64::INFINITY);
        assert_eq!(gamma_density(0.5, 0.0), f64::INFINITY);
        assert_eq!(gamma_density(1.0, 0.0), 1.0);
        assert_eq!(gamma_density(2.0, 0.0), 0.0);
        assert_eq!(gamma_density(2.0, f64::INFINITY), 0.0);
    }

    #[test]
    fn exact_cases() {
        // P(1, x) = 1 - e^-x and Q(1, x) = e^-x
        for x in [1e-8, 0.3, 1.0, 5.0, 40.0, 700.0] {
            let (p, q) = incomplete_gamma(1.0, x);
            assert!(
                relative_error(p, -(-x).exp_m1()) < tolerance(p),
                "P(1, {x})"
            );
            assert!(relative_error(q, (-x).exp()) < tolerance(q), "Q(1, {x})");
        }
        // P(1/2, x) = erf(sqrt(x))
        for x in [1e-8, 0.3, 1.0, 5.0, 40.0] {
            let (p, q) = incomplete_gamma(0.5, x);
            assert!(
                relative_error(p, libm::erf(x.sqrt())) < tolerance(p),
                "P(1/2, {x})"
            );
            assert!(
                relative_error(q, erfc(x.sqrt())) < tolerance(q),
                "Q(1/2, {x})"
            );
        }
    }

    #[test]
    fn inverse_in_the_tails() {
        // How well P or Q can come back to `tail` at the x found: a rounding
        // of x moves them by the density times that
        let reachable =
            |a: f64, x: f64, tail: f64| 1e-12 + 4.0 * f64::EPSILON * x * gamma_density(a, x) / tail;
        for a in [0.01, 0.5, 1.0, 3.0, 50.0, 2000.0, 1e7] {
            for tail in [1e-300, 1e-100, 1e-30, 1e-10, 0.01] {
                let x = inverse_incomplete_gamma(a, tail, 1.0 - tail);
                if tail.ln() / a < -700.0 {
                    // About tail^(1/a), too small for a double
                    assert_eq!(x, 0.0);
                    continue;
                }
                let (p, _) = incomplete_gamma(a, x);
                assert!(
                    relative_error(p, tail) < reachable(a, x, tail),
                    "P({a}, {x}) = {p}, not {tail}"
                );
                let x = inverse_incomplete_gamma(a, 1.0 - tail, tail);
                let (_, q) = incomplete_gamma(a, x);
                assert!(
                    relative_error(q, tail) < reachable(a, x, tail),
                    "Q({a}, {x}) = {q}, not {tail}"
                );
            }
        }
    }
}
