#![allow(clippy::unwrap_used)]

use crate::test::util::new_empty_model;

// SUMX2MY2, SUMX2PY2 and SUMXMY2 on Microsoft's example arrays
#[test]
fn microsoft_examples() {
    let mut model = new_empty_model();
    model._set("A1", "=SUMX2MY2({2,3,9,1,8,7,5},{6,5,11,7,5,4,4})");
    model._set("A2", "=SUMX2PY2({2,3,9,1,8,7,5},{6,5,11,7,5,4,4})");
    model._set("A3", "=SUMXMY2({2,3,9,1,8,7,5},{6,5,11,7,5,4,4})");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "-55");
    assert_eq!(model._get_text("A2"), "521");
    assert_eq!(model._get_text("A3"), "79");
}

// A pair is left out when either value is text, a logical value or an empty
// cell. Only the pair (1, 2) is left in each case.
#[test]
fn text_logical_and_empty_cells_are_ignored() {
    let mut model = new_empty_model();
    model._set("A1", "1");
    model._set("A2", "x");
    model._set("A3", "TRUE");
    // A4 is empty
    model._set("A5", "4");
    model._set("B1", "2");
    model._set("B2", "3");
    model._set("B3", "3");
    model._set("B4", "3");
    model._set("B5", "'5");

    model._set("C1", "=SUMX2MY2(A1:A5,B1:B5)");
    model._set("C2", "=SUMX2PY2(A1:A5,B1:B5)");
    model._set("C3", "=SUMXMY2(A1:A5,B1:B5)");
    model._set("C4", "=SUMX2PY2(B1:B5,A1:A5)");
    model._set("C5", "=SUMXMY2({1,\"a\",TRUE},{2,3,3})");
    model.evaluate();
    assert_eq!(model._get_text("C1"), "-3");
    assert_eq!(model._get_text("C2"), "5");
    assert_eq!(model._get_text("C3"), "1");
    assert_eq!(model._get_text("C4"), "5");
    assert_eq!(model._get_text("C5"), "1");
}

// Cells holding zero still count
#[test]
fn zeros_are_included() {
    let mut model = new_empty_model();
    model._set("A1", "1");
    model._set("A2", "0");
    model._set("B1", "2");
    model._set("B2", "3");
    model._set("C1", "=SUMX2MY2(A1:A2,B1:B2)");
    model._set("C2", "=SUMX2PY2(A1:A2,B1:B2)");
    model._set("C3", "=SUMXMY2(A1:A2,B1:B2)");
    model.evaluate();
    assert_eq!(model._get_text("C1"), "-12");
    assert_eq!(model._get_text("C2"), "14");
    assert_eq!(model._get_text("C3"), "10");
}

// A plain number is an array of one value
#[test]
fn numbers_as_arguments() {
    let mut model = new_empty_model();
    model._set("A1", "5");
    model._set("B1", "=SUMX2MY2(2,4)");
    model._set("B2", "=SUMX2PY2(2,4)");
    model._set("B3", "=SUMXMY2(2,4)");
    model._set("B4", "=SUMXMY2(2,A1)");
    model._set("B5", "=SUMXMY2(1+1,{4})");
    model.evaluate();
    assert_eq!(model._get_text("B1"), "-12");
    assert_eq!(model._get_text("B2"), "20");
    assert_eq!(model._get_text("B3"), "4");
    assert_eq!(model._get_text("B4"), "9");
    assert_eq!(model._get_text("B5"), "4");
}

// A different number of values gives #N/A
#[test]
fn different_sizes() {
    let mut model = new_empty_model();
    model._set("A1", "1");
    model._set("A2", "2");
    model._set("B1", "3");
    model._set("C1", "=SUMX2MY2(A1:A2,B1:B1)");
    model._set("C2", "=SUMX2PY2(A1:A2,B1:B1)");
    model._set("C3", "=SUMXMY2(A1:A2,B1:B1)");
    model._set("C4", "=SUMXMY2({1,2,3},{1,2})");
    model._set("C5", "=SUMXMY2(A1:A2,{1,2,3})");
    model._set("C6", "=SUMXMY2(2,{1,2})");
    model.evaluate();
    assert_eq!(model._get_text("C1"), "#N/A");
    assert_eq!(model._get_text("C2"), "#N/A");
    assert_eq!(model._get_text("C3"), "#N/A");
    assert_eq!(model._get_text("C4"), "#N/A");
    assert_eq!(model._get_text("C5"), "#N/A");
    assert_eq!(model._get_text("C6"), "#N/A");
}

// An error in either range is returned
#[test]
fn errors_propagate() {
    let mut model = new_empty_model();
    model._set("A1", "1");
    model._set("A2", "=1/0");
    model._set("B1", "2");
    model._set("B2", "3");
    model._set("C1", "=SUMX2MY2(A1:A2,B1:B2)");
    model._set("C2", "=SUMX2PY2(A1:A2,B1:B2)");
    model._set("C3", "=SUMXMY2(B1:B2,A1:A2)");
    model.evaluate();
    assert_eq!(model._get_text("C1"), "#DIV/0!");
    assert_eq!(model._get_text("C2"), "#DIV/0!");
    assert_eq!(model._get_text("C3"), "#DIV/0!");
}
