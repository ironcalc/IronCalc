#![allow(clippy::unwrap_used)]

use crate::test::util::new_empty_model;

#[test]
fn test_fn_log_norm_dist_smoke() {
    let mut model = new_empty_model();

    // Valid: CDF and PDF
    model._set("A1", "=LOGNORM.DIST(4, 3.5, 1.2, TRUE)");
    model._set("A2", "=LOGNORM.DIST(4, 3.5, 1.2, FALSE)");

    // Wrong number of arguments -> #ERROR!
    model._set("A3", "=LOGNORM.DIST(4, 3.5, 1.2)");
    model._set("A4", "=LOGNORM.DIST(4, 3.5, 1.2, TRUE, FALSE)");

    // Domain errors:
    // x <= 0 -> #NUM!
    model._set("A5", "=LOGNORM.DIST(0, 3.5, 1.2, TRUE)");
    // std_dev <= 0 -> #NUM!
    model._set("A6", "=LOGNORM.DIST(4, 3.5, 0, TRUE)");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"0.039083556");
    assert_eq!(model._get_text("A2"), *"0.017617597");

    assert_eq!(model._get_text("A3"), *"#ERROR!");
    assert_eq!(model._get_text("A4"), *"#ERROR!");
    assert_eq!(model._get_text("A5"), *"#NUM!");
    assert_eq!(model._get_text("A6"), *"#NUM!");
}

#[test]
fn test_fn_log_norm_inv_smoke() {
    let mut model = new_empty_model();

    // Valid call
    model._set("A1", "=LOGNORM.INV(0.5, 3.5, 1.2)");

    // Wrong number of arguments -> #ERROR!
    model._set("A2", "=LOGNORM.INV(0.5, 3.5)");
    model._set("A3", "=LOGNORM.INV(0.5, 3.5, 1.2, 0)");

    // Domain errors:
    // probability <= 0 or >= 1 -> #NUM!
    model._set("A4", "=LOGNORM.INV(0, 3.5, 1.2)");
    model._set("A5", "=LOGNORM.INV(1, 3.5, 1.2)");
    // std_dev <= 0 -> #NUM!
    model._set("A6", "=LOGNORM.INV(0.5, 3.5, 0)");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"33.115451959");

    assert_eq!(model._get_text("A2"), *"#ERROR!");
    assert_eq!(model._get_text("A3"), *"#ERROR!");
    assert_eq!(model._get_text("A4"), *"#NUM!");
    assert_eq!(model._get_text("A5"), *"#NUM!");
    assert_eq!(model._get_text("A6"), *"#NUM!");
}

#[test]
fn test_fn_log_norm_arguments() {
    let mut model = new_empty_model();

    model._set("A1", "=LOGNORM.DIST()");
    model._set("A2", "=LOGNORM.DIST(0.5)");
    model._set("A3", "=LOGNORM.DIST(0.5, 3.5)");
    model._set("A4", "=LOGNORM.DIST(0.5, 3.5, 1.2)");
    model._set("A5", "=LOGNORM.DIST(0.5, 3.5, 1.2, 0)");
    model._set("A6", "=LOGNORM.DIST(0.5, 3.5, 1.2, 0, 1)");

    model._set("B1", "=LOGNORM.INV()");
    model._set("B2", "=LOGNORM.INV(0.5)");
    model._set("B3", "=LOGNORM.INV(0.5, 3.5)");
    model._set("B4", "=LOGNORM.INV(0.5, 3.5, 1.2)");
    model._set("B5", "=LOGNORM.INV(0.5, 3.5, 1.2, 0)");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"#ERROR!");
    assert_eq!(model._get_text("A2"), *"#ERROR!");
    assert_eq!(model._get_text("A3"), *"#ERROR!");
    assert_eq!(model._get_text("A4"), *"#ERROR!");
    assert_eq!(model._get_text("A5"), *"0.001483811");
    assert_eq!(model._get_text("A6"), *"#ERROR!");

    assert_eq!(model._get_text("B1"), *"#ERROR!");
    assert_eq!(model._get_text("B2"), *"#ERROR!");
    assert_eq!(model._get_text("B3"), *"#ERROR!");
    assert_eq!(model._get_text("B4"), *"33.115451959");
    assert_eq!(model._get_text("B5"), *"#ERROR!");
}

// Reference values computed with mpmath: (formula, value, relative tolerance)
#[test]
fn test_fn_log_norm_precision() {
    let mut model = new_empty_model();
    let cases = [
        (
            "LOGNORM.DIST(4,3.5,1.2,FALSE)",
            "0.017617596681819223728",
            "1E-14",
        ),
        (
            "LOGNORM.DIST(4,3.5,1.2,TRUE)",
            "0.039083555706800473296",
            "1E-14",
        ),
        (
            "LOGNORM.DIST(0.001,2,0.5,FALSE)",
            "9.5730986072517290534E-67",
            "1E-13",
        ),
        ("LOGNORM.INV(0.3,3.5,1.2)", "17.649710566572111465", "1E-14"),
        (
            "LOGNORM.INV(1E-12,0,1)",
            "0.00088097278344686047694",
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
