#![allow(clippy::unwrap_used)]

use crate::test::util::new_empty_model;

#[test]
fn test_fn_weibull_dist_smoke() {
    let mut model = new_empty_model();

    // Valid: CDF and PDF for x = 1, alpha = 2, beta = 1
    model._set("A1", "=WEIBULL.DIST(1, 2, 1, TRUE)");
    model._set("A2", "=WEIBULL.DIST(1, 2, 1, FALSE)");

    // Wrong number of arguments -> #ERROR!
    model._set("A3", "=WEIBULL.DIST(1, 2, 1)");
    model._set("A4", "=WEIBULL.DIST(1, 2, 1, TRUE, FALSE)");

    // Domain errors:
    // x < 0  -> #NUM!
    model._set("A5", "=WEIBULL.DIST(-1, 2, 1, TRUE)");
    // alpha <= 0 -> #NUM!
    model._set("A6", "=WEIBULL.DIST(1, 0, 1, TRUE)");
    model._set("A7", "=WEIBULL.DIST(1, -1, 1, TRUE)");
    // beta <= 0 -> #NUM!
    model._set("A8", "=WEIBULL.DIST(1, 2, 0, TRUE)");
    model._set("A9", "=WEIBULL.DIST(1, 2, -1, TRUE)");

    model.evaluate();

    // 1 - e^-1
    assert_eq!(model._get_text("A1"), *"0.632120559");
    // 2 * e^-1
    assert_eq!(model._get_text("A2"), *"0.735758882");

    assert_eq!(model._get_text("A3"), *"#ERROR!");
    assert_eq!(model._get_text("A4"), *"#ERROR!");
    assert_eq!(model._get_text("A5"), *"#NUM!");
    assert_eq!(model._get_text("A6"), *"#NUM!");
    assert_eq!(model._get_text("A7"), *"#NUM!");
    assert_eq!(model._get_text("A8"), *"#NUM!");
    assert_eq!(model._get_text("A9"), *"#NUM!");
}

#[test]
fn weibull_dist_at_zero() {
    let mut model = new_empty_model();
    model._set("A1", "=WEIBULL.DIST(0, 2, 1, FALSE)");
    model._set("A2", "=WEIBULL.DIST(0, 1, 2400, TRUE)");
    model.evaluate();

    assert_eq!(model._get_text("A1"), *"0");
    assert_eq!(model._get_text("A2"), *"0");
}

#[test]
fn weibull_dist_reads_a_boolean_x_as_a_number() {
    let mut model = new_empty_model();
    model._set("A1", "=WEIBULL.DIST(TRUE, 2, 1, TRUE)");
    model._set("A2", "=WEIBULL.DIST(FALSE, 2, 1, TRUE)");
    model._set("A3", "=WEIBULL.DIST(\"TRUE\", 2, 1, TRUE)");
    model.evaluate();

    assert_eq!(model._get_text("A1"), *"0.632120559");
    assert_eq!(model._get_text("A2"), *"0");
    assert_eq!(model._get_text("A3"), *"#VALUE!");
}

#[test]
fn weibull_dist_reads_a_boolean_alpha_and_beta_as_numbers() {
    let mut model = new_empty_model();
    // FALSE is 0, which is not a valid alpha or beta
    model._set("A1", "=WEIBULL.DIST(0, 2, FALSE, TRUE)");
    model._set("A2", "=WEIBULL.DIST(0, FALSE, 2, TRUE)");
    model.evaluate();

    assert_eq!(model._get_text("A1"), *"#NUM!");
    assert_eq!(model._get_text("A2"), *"#NUM!");
}

// Reference values computed with mpmath: (formula, value, relative tolerance)
#[test]
fn test_fn_weibull_precision() {
    let mut model = new_empty_model();
    let cases = [
        (
            "WEIBULL.DIST(105,20,100,TRUE)",
            "0.92958139006927677516",
            "1E-14",
        ),
        (
            "WEIBULL.DIST(105,20,100,FALSE)",
            "0.035588864024504382199",
            "1E-14",
        ),
        ("WEIBULL.DIST(1E-10,2,1,TRUE)", "1E-20", "1E-14"),
        (
            "WEIBULL.DIST(0.003,0.7,2.5,TRUE)",
            "0.0089839780861555453799",
            "1E-14",
        ),
        (
            "WEIBULL.DIST(0.003,0.7,2.5,FALSE)",
            "2.086816843288650722",
            "1E-14",
        ),
        (
            "WEIBULL.DIST(7,3.2,4,FALSE)",
            "0.0068325449322221074501",
            "1E-14",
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
