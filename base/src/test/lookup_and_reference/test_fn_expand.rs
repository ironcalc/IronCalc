#![allow(clippy::unwrap_used)]

use crate::test::util::new_empty_model;

#[test]
fn test_expand_add_rows() {
    let mut model = new_empty_model();
    model._set("A1", "1");
    model._set("A2", "2");
    model._set("C1", "=EXPAND(A1:A2,4)");
    model.evaluate();
    assert_eq!(model._get_text("C1"), "1");
    assert_eq!(model._get_text("C2"), "2");
    assert_eq!(model._get_text("C3"), "#N/A");
    assert_eq!(model._get_text("C4"), "#N/A");
}

#[test]
fn test_expand_add_rows_and_cols_with_pad() {
    let mut model = new_empty_model();
    model._set("A1", "1");
    model._set("A2", "2");
    model._set("C1", "=EXPAND(A1:A2,3,2,0)");
    model.evaluate();
    assert_eq!(model._get_text("C1"), "1");
    assert_eq!(model._get_text("D1"), "0");
    assert_eq!(model._get_text("C2"), "2");
    assert_eq!(model._get_text("D2"), "0");
    assert_eq!(model._get_text("C3"), "0");
    assert_eq!(model._get_text("D3"), "0");
}

#[test]
fn test_expand_shrink_rows_error() {
    let mut model = new_empty_model();
    model._set("A1", "1");
    model._set("A2", "2");
    model._set("A3", "3");
    model._set("C1", "=EXPAND(A1:A3,2)");
    model.evaluate();
    assert_eq!(model._get_text("C1"), "#VALUE!");
}

#[test]
fn test_expand_same_size() {
    let mut model = new_empty_model();
    model._set("A1", "7");
    model._set("B1", "8");
    model._set("D1", "=EXPAND(A1:B1,1,2)");
    model.evaluate();
    assert_eq!(model._get_text("D1"), "7");
    assert_eq!(model._get_text("E1"), "8");
}

#[test]
fn expand_omitted_argument_keeps_that_dimension() {
    let mut model = new_empty_model();
    model._set("A1", "=ROWS(EXPAND({5,6;7,8},,4))");
    model._set("A2", "=COLUMNS(EXPAND({5,6;7,8},,4))");
    model._set("A3", "=ROWS(EXPAND({5,6;7,8},3,))");
    model._set("A4", "=COLUMNS(EXPAND({5,6;7,8},3,))");
    // A reference to an empty cell is not an omitted argument
    model._set("A5", "=ROWS(EXPAND({5,6;7,8},Z99,4))");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "2");
    assert_eq!(model._get_text("A2"), "4");
    assert_eq!(model._get_text("A3"), "3");
    assert_eq!(model._get_text("A4"), "2");
    assert_eq!(model._get_text("A5"), "#VALUE!");
}
