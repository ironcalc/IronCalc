#![allow(clippy::unwrap_used)]

// Sorted (approximate) lookups ignore the empty cells after the data, as
// Excel's do. Searched as values, the empty cells of a whole column sent the
// search to the last row of the sheet.

use crate::test::util::new_empty_model;

fn column_of(model: &mut crate::model::Model, column: &str, values: &[&str]) {
    for (i, value) in values.iter().enumerate() {
        model._set(&format!("{column}{}", i + 1), value);
    }
}

#[test]
fn match_ignores_trailing_empty_cells_in_each_mode() {
    let mut model = new_empty_model();
    column_of(&mut model, "A", &["10", "20", "30", "40", "50"]);
    column_of(&mut model, "C", &["50", "40", "30", "20", "10"]);
    model._set("E1", "=MATCH(35,A:A,1)");
    model._set("E2", "=MATCH(35,A1:A100,1)");
    model._set("E3", "=MATCH(35,C:C,-1)");
    model._set("E4", "=MATCH(999,A:A)");
    model._set("E5", "=MATCH(5,A:A)");
    model._set("E6", "=MATCH(30,A:A,0)");
    model.evaluate();
    assert_eq!(model._get_text("E1"), "3");
    assert_eq!(model._get_text("E2"), "3");
    assert_eq!(model._get_text("E3"), "2");
    assert_eq!(model._get_text("E4"), "5");
    assert_eq!(model._get_text("E5"), "#N/A");
    assert_eq!(model._get_text("E6"), "3");
}

#[test]
fn vlookup_and_hlookup_ignore_trailing_empty_cells() {
    let mut model = new_empty_model();
    column_of(&mut model, "A", &["10", "20", "30", "40", "50"]);
    column_of(&mut model, "B", &["a", "b", "c", "d", "e"]);
    model._set("D1", "=VLOOKUP(25,A:B,2)");
    model._set("D2", "=VLOOKUP(999,A:B,2)");
    model._set("D3", "=VLOOKUP(30,A:B,2,FALSE)");
    for (i, (key, value)) in [("10", "x"), ("20", "y"), ("30", "z")].iter().enumerate() {
        let column = ["H", "I", "J"][i];
        model._set(&format!("{column}10"), key);
        model._set(&format!("{column}11"), value);
    }
    model._set("D4", "=HLOOKUP(25,H10:Z11,2)");
    model.evaluate();
    assert_eq!(model._get_text("D1"), "b");
    assert_eq!(model._get_text("D2"), "e");
    assert_eq!(model._get_text("D3"), "c");
    assert_eq!(model._get_text("D4"), "y");
}

#[test]
fn lookup_ignores_trailing_empty_cells() {
    let mut model = new_empty_model();
    column_of(&mut model, "A", &["10", "20", "30"]);
    column_of(&mut model, "B", &["a", "b", "c"]);
    model._set("D1", "=LOOKUP(25,A:A,B:B)");
    model._set("D2", "=LOOKUP(9.99E+307,A:A)");
    model._set("D3", "=LOOKUP(25,A1:B100)");
    model.evaluate();
    assert_eq!(model._get_text("D1"), "b");
    assert_eq!(model._get_text("D2"), "30");
    assert_eq!(model._get_text("D3"), "b");
}

#[test]
fn an_empty_string_from_a_formula_is_still_a_value() {
    let mut model = new_empty_model();
    column_of(&mut model, "A", &["10", "20", "30"]);
    model._set("A4", r#"="""#);
    model._set("C1", r#"=MATCH("zzz",A1:A10,1)"#);
    model.evaluate();
    // Text sorts after numbers and "" sorts before "zzz", so the empty string
    // in A4 is the match. Treated as an empty cell, it would not be searched.
    assert_eq!(model._get_text("C1"), "4");
}
