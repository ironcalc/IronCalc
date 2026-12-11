#![allow(clippy::unwrap_used)]

use crate::model::DefinedNameEntry;
use crate::test::util::new_empty_model;

// A reference to a single cell given as the range of MATCH, VLOOKUP, HLOOKUP or
// LOOKUP is a 1x1 range, as in Excel: it behaves like the same cell written as
// D1:D1, not like the cell's value.

#[test]
fn test_fn_lookup_single_cell_reference() {
    let mut model = new_empty_model();

    model._set("D1", "4");
    model._set("E1", "four");

    model._set("A1", "=MATCH(4,D1,0)");
    model._set("A2", "=MATCH(4,D1)");
    model._set("A3", "=MATCH(4,D1,-1)");
    model._set("A4", "=VLOOKUP(4,D1,1,FALSE)");
    model._set("A5", "=VLOOKUP(4,D1,1)");
    model._set("A6", "=HLOOKUP(4,D1,1,FALSE)");
    model._set("A7", "=HLOOKUP(4,D1,1)");
    model._set("A8", "=LOOKUP(4,D1)");
    model._set("A9", "=LOOKUP(4,D1,E1)");
    model._set("A10", "=LOOKUP(4,D1:D1,E1)");
    model._set("A11", "=MATCH(4,$D$1,0)");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"1");
    assert_eq!(model._get_text("A2"), *"1");
    assert_eq!(model._get_text("A3"), *"1");
    assert_eq!(model._get_text("A4"), *"4");
    assert_eq!(model._get_text("A5"), *"4");
    assert_eq!(model._get_text("A6"), *"4");
    assert_eq!(model._get_text("A7"), *"4");
    assert_eq!(model._get_text("A8"), *"4");
    assert_eq!(model._get_text("A9"), *"four");
    assert_eq!(model._get_text("A10"), *"four");
    assert_eq!(model._get_text("A11"), *"1");
}

#[test]
fn test_fn_lookup_single_cell_not_found() {
    let mut model = new_empty_model();

    model._set("D1", "4");

    model._set("A1", "=MATCH(5,D1,0)");
    model._set("A2", "=VLOOKUP(5,D1,1,FALSE)");
    model._set("A3", "=HLOOKUP(5,D1,1,FALSE)");
    model._set("A4", "=LOOKUP(3,D1)");
    // The index points outside the 1x1 table
    model._set("A5", "=VLOOKUP(4,D1,2,FALSE)");
    model._set("A6", "=HLOOKUP(4,D1,2,FALSE)");
    // An empty cell is searched and not matched
    model._set("A7", "=MATCH(4,F1,0)");
    model._set("A8", "=VLOOKUP(4,F1,1,FALSE)");
    // An error in the cell is searched like in G1:G1, not returned
    model._set("G1", "=1/0");
    model._set("A9", "=MATCH(4,G1,0)");
    model._set("A10", "=VLOOKUP(4,G1,1,FALSE)");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"#N/A");
    assert_eq!(model._get_text("A2"), *"#N/A");
    assert_eq!(model._get_text("A3"), *"#N/A");
    assert_eq!(model._get_text("A4"), *"#N/A");
    assert_eq!(model._get_text("A5"), *"#REF!");
    assert_eq!(model._get_text("A6"), *"#REF!");
    assert_eq!(model._get_text("A7"), *"#N/A");
    assert_eq!(model._get_text("A8"), *"#N/A");
    assert_eq!(model._get_text("A9"), *"#N/A");
    assert_eq!(model._get_text("A10"), *"#N/A");
}

// Wrapped in IFERROR, a lookup that fails on a single cell silently returns
// the fallback
#[test]
fn test_fn_lookup_single_cell_iferror() {
    let mut model = new_empty_model();

    model._set("D1", "apple");
    model._set("E1", "red");

    model._set(
        "A1",
        "=IFERROR(INDEX(E1:E1,MATCH(\"apple\",D1,0)),\"none\")",
    );
    model._set("A2", "=IFERROR(MATCH(\"app*\",D1,0),\"none\")");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"red");
    assert_eq!(model._get_text("A2"), *"1");
}

#[test]
fn test_fn_lookup_single_cell_other_sheet_and_defined_name() {
    let mut model = new_empty_model();
    model.new_sheet();

    model._set("Sheet2!B3", "7");
    model
        .new_defined_name(DefinedNameEntry::new("Key", "Sheet2!$B$3"))
        .unwrap();

    model._set("A1", "=MATCH(7,Sheet2!B3,0)");
    model._set("A2", "=VLOOKUP(7,Sheet2!B3,1,FALSE)");
    model._set("A3", "=MATCH(7,Key,0)");
    model._set("A4", "=LOOKUP(7,Key)");
    model._set("A5", "=HLOOKUP(7,Key,1,FALSE)");
    model._set("A6", "=LET(k,Sheet2!B3,MATCH(7,k,0))");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"1");
    assert_eq!(model._get_text("A2"), *"7");
    assert_eq!(model._get_text("A3"), *"1");
    assert_eq!(model._get_text("A4"), *"7");
    assert_eq!(model._get_text("A5"), *"7");
    assert_eq!(model._get_text("A6"), *"1");
}

// A value that is not a reference is still not a range
#[test]
fn test_fn_lookup_single_cell_value_is_not_a_range() {
    let mut model = new_empty_model();

    model._set("A1", "=VLOOKUP(4,4,1,FALSE)");
    model._set("A2", "=HLOOKUP(4,4,1,FALSE)");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"#N/A");
    assert_eq!(model._get_text("A2"), *"#N/A");
}
