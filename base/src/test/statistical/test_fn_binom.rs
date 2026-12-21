#![allow(clippy::unwrap_used)]

use crate::test::util::new_empty_model;

#[test]
fn test_fn_binom_dist_smoke() {
    let mut model = new_empty_model();
    model._set("A1", "=BINOM.DIST(6, 10, 0.5, TRUE)");
    model._set("A2", "=BINOM.DIST(6, 10, 0.5, FALSE)");
    model._set("A3", "=BINOM.DIST(6, 10, 0.5)"); // wrong args
    model._set("A4", "=BINOM.DIST(6, 10, 0.5, TRUE, FALSE)"); // too many args
    model.evaluate();

    // P(X <= 6) for X ~ Bin(10, 0.5) = 0.828125
    assert_eq!(model._get_text("A1"), *"0.828125");

    // P(X = 6) for X ~ Bin(10, 0.5) = 0.205078125
    assert_eq!(model._get_text("A2"), *"0.205078125");

    assert_eq!(model._get_text("A3"), *"#ERROR!");
    assert_eq!(model._get_text("A4"), *"#ERROR!");
}

#[test]
fn test_fn_binom_dist_range_smoke() {
    let mut model = new_empty_model();
    model._set("A1", "=BINOM.DIST.RANGE(60, 0.75, 48)");
    model._set("A2", "=BINOM.DIST.RANGE(60, 0.75, 45, 50)");
    model._set("A3", "=BINOM.DIST.RANGE(60, 1.2, 45, 50)"); // p > 1 -> #NUM!
    model._set("A4", "=BINOM.DIST.RANGE(60, 0.75, 50, 45)"); // lower > upper -> #NUM!");
    model.evaluate();

    assert_eq!(model._get_text("A1"), *"0.083974967");

    assert_eq!(model._get_text("A2"), *"0.523629793");

    assert_eq!(model._get_text("A3"), *"#NUM!");
    assert_eq!(model._get_text("A4"), *"#NUM!");
}

#[test]
fn test_fn_binom_inv_smoke() {
    let mut model = new_empty_model();
    model._set("A1", "=BINOM.INV(6, 0.5, 0.75)");
    model._set("A2", "=BINOM.INV(6, 0.5, -0.1)"); // alpha < 0 -> #NUM!
    model._set("A3", "=BINOM.INV(6, 1.2, 0.75)"); // p > 1 -> #NUM!
    model._set("A4", "=BINOM.INV(6, 0.5)"); // args error
    model.evaluate();

    assert_eq!(model._get_text("A1"), *"4");
    assert_eq!(model._get_text("A2"), *"#NUM!");
    assert_eq!(model._get_text("A3"), *"#NUM!");
    assert_eq!(model._get_text("A4"), *"#ERROR!");
}

#[test]
fn test_fn_binom_inv_small_trials_and_probabilities() {
    // These used to panic inside statrs' `inverse_cdf`.
    // Expected values: smallest k with CDF(k) >= alpha (scipy.stats.binom.ppf).
    let cases = [
        ("=BINOM.INV(1, 0.001, 0.1)", "0"),
        ("=BINOM.INV(1, 0.001, 0.9999)", "1"),
        ("=BINOM.INV(1, 0.5, 0.6)", "1"),
        ("=BINOM.INV(10, 0.01, 0.5)", "0"),
        ("=BINOM.INV(10, 0.01, 0.999)", "2"),
        ("=BINOM.INV(50, 0.001, 0.999)", "2"),
        ("=BINOM.INV(20, 0.3, 0.05)", "3"),
        ("=BINOM.INV(100, 0.99, 0.01)", "96"),
        ("=BINOM.INV(1000, 0.5, 0.5)", "500"),
        ("=BINOM.INV(1000000, 0.3, 0.9)", "300587"),
    ];
    let mut model = new_empty_model();
    for (row, (formula, _)) in cases.iter().enumerate() {
        model._set(&format!("A{}", row + 1), formula);
    }
    model.evaluate();
    for (row, (formula, expected)) in cases.iter().enumerate() {
        assert_eq!(
            model._get_text(&format!("A{}", row + 1)),
            *expected,
            "{formula}"
        );
    }
}

#[test]
fn test_fn_negbinom_dist_smoke() {
    let mut model = new_empty_model();

    // Valid: PMF (non-cumulative) and CDF (cumulative)
    model._set("A1", "=NEGBINOM.DIST(10, 5, 0.25, FALSE)");
    model._set("A2", "=NEGBINOM.DIST(10, 5, 0.25, TRUE)");

    // Wrong number of arguments -> #ERROR!
    model._set("A3", "=NEGBINOM.DIST(10, 5, 0.25)");
    model._set("A4", "=NEGBINOM.DIST(10, 5, 0.25, TRUE, FALSE)");

    // Domain errors:
    // p < 0 or p > 1 -> #NUM!
    model._set("A5", "=NEGBINOM.DIST(10, 5, 1.5, TRUE)");
    // number_f < 0 -> #NUM!
    model._set("A6", "=NEGBINOM.DIST(-1, 5, 0.25, TRUE)");
    // number_s < 1 -> #NUM!
    model._set("A7", "=NEGBINOM.DIST(10, 0, 0.25, TRUE)");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"0.05504866");
    assert_eq!(model._get_text("A2"), *"0.313514058");

    assert_eq!(model._get_text("A3"), *"#ERROR!");
    assert_eq!(model._get_text("A4"), *"#ERROR!");
    assert_eq!(model._get_text("A5"), *"#NUM!");
    assert_eq!(model._get_text("A6"), *"#NUM!");
    assert_eq!(model._get_text("A7"), *"#NUM!");
}

#[test]
fn test_arguments() {
    let mut model = new_empty_model();
    model._set("A1", "=BINOM.DIST()");
    model._set("A2", "=BINOM.DIST(3)");
    model._set("A3", "=BINOM.DIST(3, 10)");
    model._set("A4", "=BINOM.DIST(3, 10, 0.3)");
    model._set("A5", "=BINOM.DIST(3, 10, 0.3, FALSE)");
    model._set("A6", "=BINOM.DIST(3, 10, 0.3, FALSE, TRUE)");

    model._set("B1", "=BINOM.DIST.RANGE()");
    model._set("B2", "=BINOM.DIST.RANGE(10)");
    model._set("B3", "=BINOM.DIST.RANGE(10, 0.3)");
    model._set("B4", "=BINOM.DIST.RANGE(10, 0.3, 3)");
    model._set("B5", "=BINOM.DIST.RANGE(10, 0.3, 3, 4)");
    model._set("B6", "=BINOM.DIST.RANGE(10, 0.3, 3, 4, TRUE)");

    model._set("C1", "=BINOM.INV()");
    model._set("C2", "=BINOM.INV(10)");
    model._set("C3", "=BINOM.INV(10, 0.5)");
    model._set("C4", "=BINOM.INV(10, 0.5, 0.5)");
    model._set("C5", "=BINOM.INV(10, 0.5, 0.5, TRUE)");

    model._set("D1", "=NEGBINOM.DIST()");
    model._set("D2", "=NEGBINOM.DIST(5)");
    model._set("D3", "=NEGBINOM.DIST(5, 10)");
    model._set("D4", "=NEGBINOM.DIST(5, 10, 0.3)");
    model._set("D5", "=NEGBINOM.DIST(5, 10, 0.3, TRUE)");
    model._set("D6", "=NEGBINOM.DIST(5, 10, 0.3, TRUE, FALSE)");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"#ERROR!");
    assert_eq!(model._get_text("A2"), *"#ERROR!");
    assert_eq!(model._get_text("A3"), *"#ERROR!");
    assert_eq!(model._get_text("A4"), *"#ERROR!");
    assert_eq!(model._get_text("A5"), *"0.266827932");
    assert_eq!(model._get_text("A6"), *"#ERROR!");

    assert_eq!(model._get_text("B1"), *"#ERROR!");
    assert_eq!(model._get_text("B2"), *"#ERROR!");
    assert_eq!(model._get_text("B3"), *"#ERROR!");
    assert_eq!(model._get_text("B4"), *"0.266827932");
    assert_eq!(model._get_text("B5"), *"0.466948881");
    assert_eq!(model._get_text("B6"), *"#ERROR!");

    assert_eq!(model._get_text("C1"), *"#ERROR!");
    assert_eq!(model._get_text("C2"), *"#ERROR!");
    assert_eq!(model._get_text("C3"), *"#ERROR!");
    assert_eq!(model._get_text("C4"), *"5");
    assert_eq!(model._get_text("C5"), *"#ERROR!");

    assert_eq!(model._get_text("D1"), *"#ERROR!");
    assert_eq!(model._get_text("D2"), *"#ERROR!");
    assert_eq!(model._get_text("D3"), *"#ERROR!");
    assert_eq!(model._get_text("D4"), *"#ERROR!");
    assert_eq!(model._get_text("D5"), *"0.003652521");
    assert_eq!(model._get_text("D6"), *"#ERROR!");
}

#[test]
fn test_booleans() {
    let mut model = new_empty_model();
    model._set("A1", "=BINOM.DIST(1,TRUE,0.7,TRUE)");
    model._set("A2", "=BINOM.DIST.RANGE(TRUE,0.3,0,1)");
    model._set("A3", "=BINOM.INV(TRUE,0.5,0.8)");
    model._set("A4", "=NEGBINOM.DIST(0,TRUE,0.7,TRUE)");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"1");
    assert_eq!(model._get_text("A2"), *"1");
    assert_eq!(model._get_text("A3"), *"1");
    assert_eq!(model._get_text("A4"), *"0.7");
}

// "If probability_s is <= 0 or probability_s => 1, BINOM.INV returns the #NUM! error value."
// Expected values captured from Excel for Mac 16.113.4 and 16.114.1 (en-US).
#[test]
fn test_fn_binom_inv_probability_bounds() {
    let mut model = new_empty_model();
    model._set("A1", "=BINOM.INV(10,0,0.8)");
    model._set("A2", "=BINOM.INV(10,B1,0.8)");
    model._set("A3", "=BINOM.INV(10,,0.8)");
    model._set("A4", "=BINOM.INV(10,0,0.5)");
    model._set("A5", "=BINOM.INV(10,,0.5)");
    model._set("A6", "=BINOM.INV(10,1,0.8)");
    model.evaluate();

    for cell in ["A1", "A2", "A3", "A4", "A5", "A6"] {
        assert_eq!(model._get_text(cell), *"#NUM!", "{cell}");
    }
}

// Reference values computed with mpmath: (formula, value, relative tolerance)
#[test]
fn test_fn_binom_precision() {
    let mut model = new_empty_model();
    let cases = [
        (
            "BINOM.DIST(40,100,0.5,TRUE)",
            "0.028443966820490395835",
            "1E-13",
        ),
        (
            "BINOM.DIST(40,100,0.5,FALSE)",
            "0.010843866711637987859",
            "1E-13",
        ),
        (
            "BINOM.DIST(10,1000,0.1,TRUE)",
            "1.4508988321782966647E-32",
            "1E-12",
        ),
        (
            "BINOM.DIST(3,20,0.01,FALSE)",
            "0.0009609552404576766469",
            "1E-13",
        ),
        (
            "BINOM.DIST(900000,1000000,0.9,TRUE)",
            "0.50048759607565073043",
            "1E-11",
        ),
        (
            "BINOM.DIST.RANGE(100,0.5,60,70)",
            "0.028427886812842562669",
            "1E-13",
        ),
        (
            "BINOM.DIST.RANGE(1000,0.5,600,1000)",
            "1.3642320780330092128E-10",
            "1E-13",
        ),
        (
            "BINOM.DIST.RANGE(1000,0.5,450)",
            "0.00016939724527711569296",
            "1E-13",
        ),
        (
            "NEGBINOM.DIST(10,5,0.25,TRUE)",
            "0.31351405847817659378",
            "1E-13",
        ),
        (
            "NEGBINOM.DIST(10,5,0.25,FALSE)",
            "0.05504866037517786026",
            "1E-13",
        ),
    ];
    for (row, (formula, expected, tolerance)) in cases.iter().enumerate() {
        model._set(
            &format!("A{}", row + 1),
            &format!("=ABS({formula}/{expected}-1)<{tolerance}"),
        );
    }
    model.evaluate();

    for (row, (formula, expected, _)) in cases.iter().enumerate() {
        assert_eq!(
            model._get_text(&format!("A{}", row + 1)),
            *"TRUE",
            "{formula} is not {expected}"
        );
    }
}

#[test]
fn test_fn_binom_small_negative_counts() {
    let mut model = new_empty_model();
    // A negative count is out of range however small: it does not truncate to 0
    model._set("A1", "=BINOM.DIST(-1E-10, 10, 0.5, TRUE)");
    model._set("A2", "=NEGBINOM.DIST(-1E-10, 10, 0.5, TRUE)");
    // while a small positive one does
    model._set("A3", "=BINOM.DIST(1E-12, 2, 0.3, TRUE)");
    model._set(
        "A4",
        "=ABS(NEGBINOM.DIST(1E-10, 10, 0.5, TRUE)*2^10-1)<1E-14",
    );
    model.evaluate();

    assert_eq!(model._get_text("A1"), *"#NUM!");
    assert_eq!(model._get_text("A2"), *"#NUM!");
    assert_eq!(model._get_text("A3"), *"0.49");
    assert_eq!(model._get_text("A4"), *"TRUE");
}

#[test]
fn test_fn_binom_dist_trials_limit() {
    let mut model = new_empty_model();
    // The largest number of trials is 2^31 - 2
    model._set("A1", "=BINOM.DIST(2, 2147483646, 0.3, TRUE)");
    model._set("A2", "=BINOM.DIST(2, 2147483647, 0.3, TRUE)");
    model._set("A3", "=BINOM.DIST(2, 2147483648, 0.3, TRUE)");
    model._set("A4", "=BINOM.DIST(2, 1E10, 0.3, TRUE)");
    model.evaluate();

    assert_eq!(model._get_text("A1"), *"0");
    assert_eq!(model._get_text("A2"), *"#NUM!");
    assert_eq!(model._get_text("A3"), *"#NUM!");
    assert_eq!(model._get_text("A4"), *"#NUM!");
}

#[test]
fn test_fn_binom_range_and_inv_limits() {
    let mut model = new_empty_model();
    model._set("A1", "=BINOM.DIST.RANGE(2147483647, 0.3, 2)");
    model._set("A2", "=BINOM.DIST.RANGE(2147483646, 0.3, 2)");
    model._set("A3", "=BINOM.INV(2147483647, 0.3, 0.5)");
    model._set("A4", "=BINOM.INV(2147483646, 0.3, 0.5)");
    model._set("A5", "=BINOM.DIST.RANGE(10, 0.5, -1E-10)");
    model._set("A6", "=BINOM.DIST.RANGE(10, 0.5, 0, -1E-10)");
    model.evaluate();

    assert_eq!(model._get_text("A1"), *"#NUM!");
    assert_eq!(model._get_text("A2"), *"0");
    assert_eq!(model._get_text("A3"), *"#NUM!");
    assert_eq!(model._get_text("A4"), *"644245094");
    assert_eq!(model._get_text("A5"), *"#NUM!");
    assert_eq!(model._get_text("A6"), *"#NUM!");
}
