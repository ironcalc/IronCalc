#![allow(clippy::unwrap_used)]

//! Inserting, deleting and moving rows and columns changes the references in
//! the defined names as it does in the formulas of the cells.

use crate::model::DefinedNameEntry;
use crate::test::util::new_empty_model;
use crate::Model;

fn name_formula(model: &Model, name: &str) -> String {
    model
        .get_defined_name_list()
        .into_iter()
        .find(|entry| entry.name == name)
        .unwrap()
        .formula
}

/// D2:D4 holds 1, 2, 4. `Total` is the name of D2:D4, `H1` sums the name and
/// `H2` sums the same range directly
fn model_with_total() -> Model<'static> {
    let mut model = new_empty_model();
    model._set("D2", "1");
    model._set("D3", "2");
    model._set("D4", "4");
    model
        .new_defined_name(DefinedNameEntry::new("Total", "Sheet1!$D$2:$D$4"))
        .unwrap();
    model._set("H1", "=SUM(Total)");
    model._set("H2", "=SUM($D$2:$D$4)");
    model.evaluate();
    model
}

#[test]
fn insert_rows() {
    let mut model = model_with_total();
    model.insert_rows(0, 3, 1).unwrap();
    model.evaluate();
    assert_eq!(name_formula(&model, "Total"), "Sheet1!$D$2:$D$5");
    assert_eq!(model._get_text("H1"), "7");
    assert_eq!(model._get_text("H2"), "7");

    // Above the range it moves
    model.insert_rows(0, 1, 2).unwrap();
    model.evaluate();
    assert_eq!(name_formula(&model, "Total"), "Sheet1!$D$4:$D$7");
    assert_eq!(model._get_text("H3"), "7");

    // Below the range nothing changes
    model.insert_rows(0, 20, 2).unwrap();
    assert_eq!(name_formula(&model, "Total"), "Sheet1!$D$4:$D$7");
}

#[test]
fn delete_rows() {
    let mut model = model_with_total();
    model.delete_rows(0, 3, 1).unwrap();
    model.evaluate();
    assert_eq!(name_formula(&model, "Total"), "Sheet1!$D$2:$D$3");
    assert_eq!(model._get_text("H1"), "5");
    assert_eq!(model._get_text("H2"), "5");

    // The last row of the range
    model.delete_rows(0, 3, 1).unwrap();
    model.evaluate();
    assert_eq!(name_formula(&model, "Total"), "Sheet1!$D$2:$D$2");
    assert_eq!(model._get_text("H1"), "1");
}

#[test]
fn delete_all_the_rows_of_the_range() {
    let mut model = model_with_total();
    model._set("H5", "=Total");
    model.delete_rows(0, 2, 3).unwrap();
    model.evaluate();
    assert_eq!(name_formula(&model, "Total"), "#REF!");
    assert_eq!(model._get_text("H1"), "#REF!");
    assert_eq!(model._get_text("H2"), "#REF!");
}

#[test]
fn insert_and_delete_columns() {
    let mut model = new_empty_model();
    model
        .new_defined_name(DefinedNameEntry::new("Cols", "Sheet1!$C$1:$E$1"))
        .unwrap();
    model.insert_columns(0, 4, 1).unwrap();
    assert_eq!(name_formula(&model, "Cols"), "Sheet1!$C$1:$F$1");
    model.insert_columns(0, 1, 1).unwrap();
    assert_eq!(name_formula(&model, "Cols"), "Sheet1!$D$1:$G$1");
    model.delete_columns(0, 1, 1).unwrap();
    assert_eq!(name_formula(&model, "Cols"), "Sheet1!$C$1:$F$1");
    model.delete_columns(0, 3, 1).unwrap();
    assert_eq!(name_formula(&model, "Cols"), "Sheet1!$C$1:$E$1");
}

#[test]
fn move_rows_and_columns() {
    let mut model = new_empty_model();
    model
        .new_defined_name(DefinedNameEntry::new("Cell", "Sheet1!$B$2"))
        .unwrap();
    model.move_rows_action(0, 2, 1, 3).unwrap();
    assert_eq!(name_formula(&model, "Cell"), "Sheet1!$B$5");
    model.move_columns_action(0, 2, 1, 2).unwrap();
    assert_eq!(name_formula(&model, "Cell"), "Sheet1!$D$5");
}

#[test]
fn local_names_and_other_sheets() {
    let mut model = new_empty_model();
    model.new_sheet();
    model
        .new_defined_name(DefinedNameEntry::new("Area", "Sheet2!$A$5:$A$8").scope(1))
        .unwrap();
    model
        .new_defined_name(DefinedNameEntry::new("Plain", "3.14159"))
        .unwrap();
    model
        .new_defined_name(DefinedNameEntry::new("Other", "Sheet2!$A$1:$A$3"))
        .unwrap();

    // Rows of the first sheet are not the rows of the second
    model.insert_rows(0, 1, 2).unwrap();
    assert_eq!(name_formula(&model, "Area"), "Sheet2!$A$5:$A$8");

    model.insert_rows(1, 1, 2).unwrap();
    assert_eq!(name_formula(&model, "Area"), "Sheet2!$A$7:$A$10");
    assert_eq!(name_formula(&model, "Other"), "Sheet2!$A$3:$A$5");
    assert_eq!(name_formula(&model, "Plain"), "3.14159");
}
