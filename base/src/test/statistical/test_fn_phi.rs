#![allow(clippy::unwrap_used)]

use crate::test::util::new_empty_model;

#[test]
fn test_fn_phi_smoke() {
    let mut model = new_empty_model();

    model._set("A1", "=PHI(0)");
    model._set("A2", "=PHI(1)");
    model._set("A3", "=PHI(-1)");

    // Wrong number of arguments -> #ERROR!
    model._set("A4", "=PHI()");
    model._set("A5", "=PHI(0, 1)");

    model.evaluate();

    // Standard values
    assert_eq!(model._get_text("A1"), *"0.39894228");
    assert_eq!(model._get_text("A2"), *"0.241970725");
    assert_eq!(model._get_text("A3"), *"0.241970725");

    assert_eq!(model._get_text("A4"), *"#ERROR!");
    assert_eq!(model._get_text("A5"), *"#ERROR!");
}

#[test]
fn phi_reads_a_boolean_as_a_number() {
    let mut model = new_empty_model();
    model._set("A1", "=PHI(TRUE)");
    model._set("A2", "=PHI(FALSE)");
    model._set("A3", "=PHI(\"TRUE\")");
    model.evaluate();

    assert_eq!(model._get_text("A1"), *"0.241970725");
    assert_eq!(model._get_text("A2"), *"0.39894228");
    assert_eq!(model._get_text("A3"), *"#VALUE!");
}

#[test]
fn phi_reads_a_boolean_cell_as_a_number() {
    let mut model = new_empty_model();
    model._set("A1", "TRUE");
    model._set("A2", "FALSE");
    model._set("B1", "=PHI(A1)");
    model._set("B2", "=PHI(A2)");
    model.evaluate();

    assert_eq!(model._get_text("B1"), *"0.241970725");
    assert_eq!(model._get_text("B2"), *"0.39894228");
}
