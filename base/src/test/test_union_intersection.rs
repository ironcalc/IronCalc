#![allow(clippy::unwrap_used)]

use crate::test::util::new_empty_model;

// The operators are read and written, and follow the cells they point at.
// What they evaluate to comes later.

#[test]
fn formulas_are_kept_as_written() {
    let mut model = new_empty_model();
    model._set("A1", "=SUM((B1:B5,D1:D5))");
    model._set("A2", "=SUM(B1:D3 C2:E5)");
    model._set("A3", "=SUM( (B1:B5 , D1:D5)  B2:D2 )");
    model._set("A4", "=C:C 7:7");
    model.evaluate();
    assert_eq!(model._get_formula("A1"), "=SUM((B1:B5,D1:D5))");
    assert_eq!(model._get_formula("A2"), "=SUM(B1:D3 C2:E5)");
    assert_eq!(model._get_formula("A3"), "=SUM((B1:B5,D1:D5) B2:D2)");
    assert_eq!(model._get_formula("A4"), "=C:C 7:7");
}

// A union of references is not a value
#[test]
fn union_in_a_cell() {
    let mut model = new_empty_model();
    model._set("B1", "1");
    model._set("C1", "2");
    model._set("A1", "=(B1,C1)");
    model._set("A2", "=(B1,C1)+1");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "#VALUE!");
    assert_eq!(model._get_text("A2"), "#VALUE!");
}

#[test]
fn a_comma_without_parentheses_is_an_error() {
    let mut model = new_empty_model();
    model._set("A1", "=B1,C1");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "#ERROR!");
    assert_eq!(model._get_formula("A1"), "=B1,C1");
}

#[test]
fn inserting_rows_and_columns() {
    let mut model = new_empty_model();
    model._set("A1", "=SUM((B5:B9,D5:D9))");
    model._set("A2", "=SUM(B5:F5 D2:D9)");
    model.evaluate();

    model.insert_rows(0, 4, 2).unwrap();
    model.evaluate();
    assert_eq!(model._get_formula("A1"), "=SUM((B7:B11,D7:D11))");
    assert_eq!(model._get_formula("A2"), "=SUM(B7:F7 D2:D11)");

    model.insert_columns(0, 3, 1).unwrap();
    model.evaluate();
    assert_eq!(model._get_formula("A1"), "=SUM((B7:B11,E7:E11))");
    assert_eq!(model._get_formula("A2"), "=SUM(B7:G7 E2:E11)");
}

#[test]
fn deleting_rows() {
    let mut model = new_empty_model();
    model._set("A1", "=SUM((B5:B9,D7))");
    model._set("A2", "=SUM(B7:F7 D2:D9)");
    model.evaluate();

    // The row 7 is gone: a range gets shorter, a cell is lost
    model.delete_rows(0, 7, 1).unwrap();
    model.evaluate();
    assert_eq!(model._get_formula("A1"), "=SUM((B5:B8,#REF!))");
    assert_eq!(model._get_formula("A2"), "=SUM(#REF! D2:D8)");
}

#[test]
fn renaming_a_sheet() {
    let mut model = new_empty_model();
    model.add_sheet("Data").unwrap();
    model._set("A1", "=SUM((Data!B1:B5,Data!D1:D5))");
    model._set("A2", "=SUM(Data!B1:D3 Data!C2:E5)");
    model.evaluate();

    model.rename_sheet("Data", "Other data").unwrap();
    model.evaluate();
    assert_eq!(
        model._get_formula("A1"),
        "=SUM(('Other data'!B1:B5,'Other data'!D1:D5))"
    );
    assert_eq!(
        model._get_formula("A2"),
        "=SUM('Other data'!B1:D3 'Other data'!C2:E5)"
    );
}

#[test]
fn inside_let_and_lambda() {
    let mut model = new_empty_model();
    model._set("A1", "=LET(x,B1:B5,y,D1:D5,SUM((x,y)))");
    model._set("A2", "=LET(x,B1:D3,y,C2:E5,SUM(x y))");
    model._set("A3", "=LAMBDA(x,y,SUM((x,y)))(B1:B5,D1:D5)");
    model.evaluate();
    assert_eq!(model._get_formula("A1"), "=LET(x,B1:B5,y,D1:D5,SUM((x,y)))");
    assert_eq!(model._get_formula("A2"), "=LET(x,B1:D3,y,C2:E5,SUM(x y))");
    assert_eq!(
        model._get_formula("A3"),
        "=LAMBDA(x,y,SUM((x,y)))(B1:B5,D1:D5)"
    );
}

#[test]
fn formulatext() {
    let mut model = new_empty_model();
    model._set("A1", "=SUM((B4:B13,D4:D13))");
    model._set("A2", "=B4:G8 D4:E13");
    model._set("C1", "=FORMULATEXT(A1)");
    model._set("C2", "=FORMULATEXT(A2)");
    model.evaluate();
    assert_eq!(model._get_text("C1"), "=SUM((B4:B13,D4:D13))");
    assert_eq!(model._get_text("C2"), "=B4:G8 D4:E13");
}
