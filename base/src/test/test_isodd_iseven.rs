#![allow(clippy::unwrap_used)]

use crate::test::util::new_empty_model;

#[test]
fn large_numbers() {
    let mut model = new_empty_model();
    model._set("A1", "=ISODD(1E+20)");
    model._set("A2", "=ISEVEN(1E+20)");
    model._set("A3", "=ISODD(-1E+20)");
    model._set("A4", "=ISEVEN(-1E+20)");
    model._set("A5", "=ISODD(9.3E+18)");
    model._set("A6", "=ISEVEN(9.3E+18)");
    model._set("A7", "=ISODD(2^63)");
    model._set("A8", "=ISEVEN(1E+300)");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"FALSE");
    assert_eq!(model._get_text("A2"), *"TRUE");
    assert_eq!(model._get_text("A3"), *"FALSE");
    assert_eq!(model._get_text("A4"), *"TRUE");
    assert_eq!(model._get_text("A5"), *"FALSE");
    assert_eq!(model._get_text("A6"), *"TRUE");
    assert_eq!(model._get_text("A7"), *"FALSE");
    assert_eq!(model._get_text("A8"), *"TRUE");
}

#[test]
fn small_numbers() {
    let mut model = new_empty_model();
    model._set("A1", "=ISODD(-3.5)");
    model._set("A2", "=ISEVEN(-3.5)");
    model._set("A3", "=ISODD(0)");
    model._set("A4", "=ISEVEN(0.9)");
    model._set("A5", "=ISODD(2^53-1)");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"TRUE");
    assert_eq!(model._get_text("A2"), *"FALSE");
    assert_eq!(model._get_text("A3"), *"FALSE");
    assert_eq!(model._get_text("A4"), *"TRUE");
    assert_eq!(model._get_text("A5"), *"TRUE");
}
