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

// A sorted search passes over an empty cell in the middle of the data. It does
// not find what a search without that cell would: 35 is answered with 20, not
// with the 40 after the gap. The values are Excel's.
#[test]
fn an_empty_cell_in_the_middle_is_passed_over() {
    let mut model = new_empty_model();
    // A3 is left out: it is an empty cell.
    column_of(&mut model, "A", &["10", "20"]);
    model._set("A4", "40");
    model._set("A5", "50");
    column_of(&mut model, "B", &["r1", "r2", "r3", "r4", "r5"]);
    model._set("D1", "=MATCH(25,A:A,1)");
    model._set("D2", "=MATCH(35,A:A,1)");
    model._set("D3", "=MATCH(99,A:A,1)");
    model._set("D4", "=MATCH(25,A1:A5,1)");
    model._set("D5", "=MATCH(0,A:A,1)");
    model._set("D6", "=VLOOKUP(25,A:B,2)");
    model._set("D7", "=VLOOKUP(35,A:B,2)");
    model._set("D8", "=LOOKUP(25,A:A,B:B)");
    model.evaluate();
    assert_eq!(model._get_text("D1"), "2");
    assert_eq!(model._get_text("D2"), "2");
    assert_eq!(model._get_text("D3"), "5");
    assert_eq!(model._get_text("D4"), "2");
    assert_eq!(model._get_text("D5"), "#N/A");
    assert_eq!(model._get_text("D6"), "r2");
    assert_eq!(model._get_text("D7"), "r2");
    assert_eq!(model._get_text("D8"), "r2");
}

// A sorted search only compares the lookup value with values of its own kind:
// a text is not found among numbers, and a text among numbers is passed over.
// The values are Excel's.
#[test]
fn values_of_another_kind_are_passed_over() {
    let mut model = new_empty_model();
    column_of(&mut model, "A", &["10", "20", "30", "40", "50"]);
    column_of(&mut model, "B", &["10", "x", "30", "40", "50"]);
    model._set("D1", r#"=MATCH("zzz",A:A,1)"#);
    model._set("D2", "=MATCH(25,B:B,1)");
    model._set("D3", "=MATCH(35,B:B,1)");
    model._set("D4", "=MATCH(99,B:B,1)");
    model._set("D5", r#"=MATCH("y",B:B,1)"#);
    model.evaluate();
    assert_eq!(model._get_text("D1"), "#N/A");
    assert_eq!(model._get_text("D2"), "1");
    assert_eq!(model._get_text("D3"), "3");
    assert_eq!(model._get_text("D4"), "5");
    assert_eq!(model._get_text("D5"), "2");
}

// Of several equal values that follow one another, an ascending search finds
// the last and a descending search the first. The values are Excel's.
#[test]
fn equal_values_in_a_row() {
    let mut model = new_empty_model();
    column_of(&mut model, "A", &["10", "20", "20", "20", "30", "30", "40"]);
    column_of(&mut model, "B", &["s1", "s2", "s3", "s4", "s5", "s6", "s7"]);
    column_of(&mut model, "C", &["40", "30", "30", "20", "20", "20", "10"]);
    model._set("E1", "=MATCH(20,A:A,1)");
    model._set("E2", "=MATCH(30,A:A)");
    model._set("E3", "=MATCH(25,A:A)");
    model._set("E4", "=MATCH(20,A:A,0)");
    model._set("E5", "=VLOOKUP(20,A:B,2)");
    model._set("E6", "=LOOKUP(30,A:A,B:B)");
    model._set("E7", "=MATCH(20,C:C,-1)");
    model._set("E8", "=MATCH(30,C:C,-1)");
    model._set("E9", "=MATCH(25,C:C,-1)");
    model.evaluate();
    assert_eq!(model._get_text("E1"), "4");
    assert_eq!(model._get_text("E2"), "6");
    assert_eq!(model._get_text("E3"), "4");
    assert_eq!(model._get_text("E4"), "2");
    assert_eq!(model._get_text("E5"), "s4");
    assert_eq!(model._get_text("E6"), "s6");
    assert_eq!(model._get_text("E7"), "4");
    assert_eq!(model._get_text("E8"), "2");
    assert_eq!(model._get_text("E9"), "3");
}
