#![allow(clippy::unwrap_used)]

use crate::test::util::new_empty_model;

#[test]
fn standardize_reads_a_boolean_x_as_a_number() {
    let mut model = new_empty_model();
    model._set("A1", "=STANDARDIZE(TRUE, 2, 4)");
    model._set("A2", "=STANDARDIZE(FALSE, 2, 4)");
    model._set("A3", "=STANDARDIZE(\"TRUE\", 2, 4)");
    model.evaluate();

    assert_eq!(model._get_text("A1"), *"-0.25");
    assert_eq!(model._get_text("A2"), *"-0.5");
    assert_eq!(model._get_text("A3"), *"#VALUE!");
}

#[test]
fn standardize_reads_a_boolean_mean_and_standard_dev_as_numbers() {
    let mut model = new_empty_model();
    model._set("A1", "=STANDARDIZE(1, TRUE, 4)");
    model._set("A2", "=STANDARDIZE(1, FALSE, 4)");
    model._set("A3", "=STANDARDIZE(1, 2, TRUE)");
    // FALSE is 0, which is not a valid standard_dev
    model._set("A4", "=STANDARDIZE(1, 2, FALSE)");
    model.evaluate();

    assert_eq!(model._get_text("A1"), *"0");
    assert_eq!(model._get_text("A2"), *"0.25");
    assert_eq!(model._get_text("A3"), *"-1");
    assert_eq!(model._get_text("A4"), *"#NUM!");
}

#[test]
fn standardize_reads_boolean_cells_as_numbers() {
    let mut model = new_empty_model();
    model._set("A1", "TRUE");
    model._set("A2", "FALSE");
    model._set("B1", "=STANDARDIZE(A1, 2, 4)");
    model._set("B2", "=STANDARDIZE(1, A1, 4)");
    model._set("B3", "=STANDARDIZE(1, 2, A2)");
    model.evaluate();

    assert_eq!(model._get_text("B1"), *"-0.25");
    assert_eq!(model._get_text("B2"), *"0");
    assert_eq!(model._get_text("B3"), *"#NUM!");
}
