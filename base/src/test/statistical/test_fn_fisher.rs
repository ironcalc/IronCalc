#![allow(clippy::unwrap_used)]

use crate::test::util::new_empty_model;
#[test]
fn test_fn_fisher_smoke() {
    let mut model = new_empty_model();

    // Valid inputs
    model._set("A1", "=FISHER(0.1)");
    model._set("A2", "=FISHER(-0.5)");
    model._set("A3", "=FISHER(0.8)");

    // Domain errors: x <= -1 or x >= 1 -> #NUM!
    model._set("A4", "=FISHER(1)");
    model._set("A5", "=FISHER(-1)");
    model._set("A6", "=FISHER(2)");

    // Wrong number of arguments -> #ERROR!
    model._set("A7", "=FISHER()");
    model._set("A8", "=FISHER(0.1, 2)");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"0.100335348");
    assert_eq!(model._get_text("A2"), *"-0.549306144");
    assert_eq!(model._get_text("A3"), *"1.098612289");

    assert_eq!(model._get_text("A4"), *"#NUM!");
    assert_eq!(model._get_text("A5"), *"#NUM!");
    assert_eq!(model._get_text("A6"), *"#NUM!");

    assert_eq!(model._get_text("A7"), *"#ERROR!");
    assert_eq!(model._get_text("A8"), *"#ERROR!");
}

#[test]
fn test_fn_fisher_inv_smoke() {
    let mut model = new_empty_model();

    // Valid inputs
    model._set("A1", "=FISHERINV(-1.5)");
    model._set("A2", "=FISHERINV(0.5)");
    model._set("A3", "=FISHERINV(2)");

    // Wrong number of arguments -> #ERROR!
    model._set("A4", "=FISHERINV()");
    model._set("A5", "=FISHERINV(0.5, 1)");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"-0.905148254");
    assert_eq!(model._get_text("A2"), *"0.462117157");
    assert_eq!(model._get_text("A3"), *"0.96402758");

    assert_eq!(model._get_text("A4"), *"#ERROR!");
    assert_eq!(model._get_text("A5"), *"#ERROR!");
}

// Reference values computed with mpmath: (formula, value, relative tolerance)
#[test]
fn test_fn_f_dist_and_inv_precision() {
    let mut model = new_empty_model();
    let cases = [
        ("F.DIST(2.5,4,9,TRUE)", "0.88328505728343127506", "1E-13"),
        ("F.DIST(2.5,4,9,FALSE)", "0.095022856323522234943", "1E-13"),
        ("F.DIST(0.001,1,1,TRUE)", "0.020124978303644130817", "1E-13"),
        ("F.DIST.RT(50,3,20)", "1.7760683360454812196E-9", "1E-13"),
        ("F.DIST.RT(1.02,500,800)", "0.40055416346171760479", "1E-12"),
        ("F.INV(0.95,5,12)", "3.1058752390841244609", "1E-13"),
        ("F.INV(0.01,7,3)", "0.11832520069069966978", "1E-13"),
        ("F.INV.RT(1E-15,2,30)", "135", "1E-13"),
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
