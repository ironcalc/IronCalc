#![allow(clippy::unwrap_used)]

use crate::test::util::new_empty_model;

// For XLOOKUP and XMATCH an empty or omitted lookup value is a blank: it only
// finds empty cells, and it is larger than any number. Excel's results are in
// LOOKUP_blank_value_issue_1909.xlsx.

fn model_with_data<'a>() -> crate::model::Model<'a> {
    let mut model = new_empty_model();
    // A1 and B1 are empty
    model._set("B2", "FALSE");
    model._set("B3", r#"="""#);
    model._set("B4", "0");
    model._set("C1", "r1");
    model._set("C2", "r2");
    model._set("C3", "r3");
    model._set("C4", "r4");
    model._set("E1", "-1");
    model._set("E2", "0");
    model._set("E3", "1");
    model
}

#[test]
fn xlookup_blank_lookup_value_finds_only_empty_cells() {
    let mut model = model_with_data();
    model._set("G1", "=XLOOKUP(A1,B1:B4,C1:C4)");
    model._set("G2", "=XLOOKUP(,B1:B4,C1:C4)");
    model._set("G3", "=XLOOKUP(A1,B2:B4,C2:C4)");
    model._set("G4", r#"=XLOOKUP("",B1:B4,C1:C4)"#);
    model.evaluate();
    assert_eq!(model._get_text("G1"), "r1");
    assert_eq!(model._get_text("G2"), "r1");
    assert_eq!(model._get_text("G3"), "#N/A");
    assert_eq!(model._get_text("G4"), "r3");
}

#[test]
fn xlookup_blank_lookup_value_is_larger_than_numbers() {
    let mut model = model_with_data();
    model._set("G1", "=XLOOKUP(A1,E1:E3,C1:C3,,-1)");
    model._set("G2", "=XLOOKUP(A1,E1:E3,C1:C3,,1)");
    model.evaluate();
    assert_eq!(model._get_text("G1"), "r3");
    assert_eq!(model._get_text("G2"), "#N/A");
}

#[test]
fn xmatch_blank_lookup_value() {
    let mut model = model_with_data();
    model._set("G1", "=XMATCH(A1,B1:B4)");
    model._set("G2", "=XMATCH(,B1:B4)");
    model._set("G3", "=XMATCH(A1,B2:B4)");
    model._set("G4", "=XMATCH(A1,E1:E3,1)");
    model._set("G5", r#"=XMATCH("",B1:B4)"#);
    model.evaluate();
    assert_eq!(model._get_text("G1"), "1");
    assert_eq!(model._get_text("G2"), "1");
    assert_eq!(model._get_text("G3"), "#N/A");
    assert_eq!(model._get_text("G4"), "#N/A");
    assert_eq!(model._get_text("G5"), "3");
}
