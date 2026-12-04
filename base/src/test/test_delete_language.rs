#![allow(clippy::unwrap_used)]

//! Deleting rows or columns rewrites the formulas that refer to them by
//! parsing the displaced text again, so a reference that no longer exists has
//! to be written with the error name of the model's language.

use crate::Model;

/// A German model with a second sheet, and the name of that second sheet
fn german_model<'a>() -> (Model<'a>, String) {
    let mut model = Model::new_empty("model", "en", "UTC", "de").unwrap();
    let (name, _) = model.new_sheet();
    (model, name)
}

#[test]
fn deleting_rows_keeps_ref_error_in_german() {
    let (mut model, other) = german_model();
    model._set("A1", &format!("={other}!A5+{other}!A6"));
    model.evaluate();
    model.delete_rows(1, 5, 1).unwrap();
    model.evaluate();
    assert_eq!(model._get_formula("A1"), format!("=#BEZUG!+{other}!A5"));
    assert_eq!(model._get_text("A1"), "#BEZUG!");
}

#[test]
fn deleting_columns_keeps_ref_error_in_german() {
    let (mut model, other) = german_model();
    model._set("A1", &format!("={other}!B1+{other}!C1"));
    model.evaluate();
    model.delete_columns(1, 2, 1).unwrap();
    model.evaluate();
    assert_eq!(model._get_formula("A1"), format!("=#BEZUG!+{other}!B1"));
    assert_eq!(model._get_text("A1"), "#BEZUG!");
}

#[test]
fn error_literal_survives_row_deletion_in_german() {
    let (mut model, _) = german_model();
    model._set("A1", "=#BEZUG!");
    model._set("B1", "=#WERT!+A5");
    model.evaluate();
    model.delete_rows(0, 3, 1).unwrap();
    model.evaluate();
    assert_eq!(model._get_formula("A1"), "=#BEZUG!");
    assert_eq!(model._get_text("A1"), "#BEZUG!");
    assert_eq!(model._get_formula("B1"), "=#WERT!+A4");
}
