#![allow(clippy::unwrap_used)]

use crate::test::util::new_empty_model;

#[test]
fn empty_argument_cumulative() {
    let mut model = new_empty_model();

    model._set("A1", "=BETA.DIST(0.234, 2, 2.5, , 0.15, 1.2)");
    model._set("A2", "=BETA.DIST(0.234, 2, 2.5, C15 , 0.15, 1.2)");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"0.588288667");
    assert_eq!(model._get_text("A2"), *"0.588288667");
}

#[test]
fn arguments() {
    let mut model = new_empty_model();

    model._set("A1", "=BETA.DIST()");
    model._set("A2", "=BETA.DIST(3)");
    model._set("A3", "=BETA.DIST(3, 2)");
    model._set("A4", "=BETA.DIST(3, 2, 3)");
    model._set("A5", "=BETA.DIST(3, 2, 3, 1)");
    model._set("A6", "=BETA.DIST(3, 2, 3, 1, 1)");
    model._set("A7", "=BETA.DIST(3, 2, 3, 1, 1, 10)");
    model._set("A8", "=BETA.DIST(3, 2, 3, 1, 1, 10, 1)");

    model._set("A9", "=BETA.DIST(0.23, 2, 3, 1)"); // Missing interval parameters
    model._set("A10", "=BETA.DIST(0.23, 2, 3, 1, 0)"); // Missing interval end
    model._set("A11", "=BETA.DIST(0.23, 2, 3, 1, , 1)"); // Empty interval start

    model._set("B1", "=BETA.INV()");
    model._set("B2", "=BETA.INV(0.5)");
    model._set("B3", "=BETA.INV(0.5, 2)");
    model._set("B4", "=BETA.INV(0.5, 2, 2)"); // Missing interval parameters
    model._set("B5", "=BETA.INV(0.5, 2, 2, 0)"); // Missing interval end
    model._set("B6", "=BETA.INV(0.5, 2, 2, 0, 1)");
    model._set("B7", "=BETA.INV(0.5, 2, 2, 0, 1, 10)");

    model._set("B8", "=BETA.INV(0.5, 2, 2, , 1)"); // Empty interval start

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"#ERROR!");
    assert_eq!(model._get_text("A2"), *"#ERROR!");
    assert_eq!(model._get_text("A3"), *"#ERROR!");
    assert_eq!(model._get_text("A4"), *"#ERROR!");
    assert_eq!(model._get_text("A5"), *"#NUM!");
    assert_eq!(model._get_text("A6"), *"#NUM!");
    assert_eq!(model._get_text("A7"), *"0.215820759");
    assert_eq!(model._get_text("A8"), *"#ERROR!");

    assert_eq!(model._get_text("A9"), *"0.22845923");
    assert_eq!(model._get_text("A10"), *"0.22845923");
    assert_eq!(model._get_text("A11"), *"0.22845923");

    assert_eq!(model._get_text("B1"), *"#ERROR!");
    assert_eq!(model._get_text("B2"), *"#ERROR!");
    assert_eq!(model._get_text("B3"), *"#ERROR!");
    assert_eq!(model._get_text("B4"), *"0.5");
    assert_eq!(model._get_text("B5"), *"0.5");
    assert_eq!(model._get_text("B6"), *"0.5");
    assert_eq!(model._get_text("B7"), *"#ERROR!");
}

// Reference values computed with mpmath: (formula, value, relative tolerance)
#[test]
fn test_fn_beta_dist_and_inv_precision() {
    let mut model = new_empty_model();
    let cases = [
        ("BETA.DIST(0.3,2,5,TRUE)", "0.579825", "1E-13"),
        ("BETA.DIST(0.3,2,5,FALSE)", "2.1609", "1E-13"),
        (
            "BETA.DIST(7,0.5,3.5,TRUE,5,10)",
            "0.9324167061766300139",
            "1E-13",
        ),
        (
            "BETA.DIST(7,0.5,3.5,FALSE,5,10)",
            "0.089821071502119487631",
            "1E-13",
        ),
        (
            "BETA.DIST(1E-10,0.5,0.5,TRUE)",
            "6.3661977237819167262E-6",
            "1E-13",
        ),
        (
            "BETA.DIST(0.999,300,2,TRUE)",
            "0.96291914180292930427",
            "1E-12",
        ),
        ("BETA.INV(0.1,2,5)", "0.092595258913128749169", "1E-13"),
        (
            "BETA.INV(0.75,0.5,3.5,5,10)",
            "5.9175175293373691217",
            "1E-13",
        ),
        (
            "BETA.INV(1E-12,3,0.5)",
            "0.00014735854543799450964",
            "1E-13",
        ),
        ("BETA.INV(BETA.DIST(0.3,2,5,TRUE),2,5)", "0.3", "1E-13"),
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
