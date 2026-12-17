#![allow(clippy::unwrap_used)]

use crate::test::util::new_empty_model;

#[test]
fn test_match_array_row_vector() {
    let mut model = new_empty_model();
    model._set("A1", "=MATCH(69,{24,43.5,52.8,69,269,387,770},0)");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "4");
}

#[test]
fn test_match_array_column_vector() {
    let mut model = new_empty_model();
    model._set("A1", "=MATCH(52.8,{24;43.5;52.8;69;269;387;770},0)");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "3");
}

#[test]
fn test_match_array_exact_string() {
    let mut model = new_empty_model();
    model._set("A1", r#"=MATCH("banana",{"apple","banana","cherry"},0)"#);
    model.evaluate();
    assert_eq!(model._get_text("A1"), "2");
}

#[test]
fn test_match_array_not_found() {
    let mut model = new_empty_model();
    model._set("A1", "=MATCH(100,{24,43.5,52.8,69},0)");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "#N/A");
}

#[test]
fn test_match_array_ascending_default() {
    let mut model = new_empty_model();
    // match_type 1 (default): largest value <= target in an ascending array
    model._set("A1", "=MATCH(70,{24,43.5,52.8,69,269,387,770})");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "4");
}

#[test]
fn test_match_array_descending() {
    let mut model = new_empty_model();
    // match_type -1: smallest value >= target in a descending array.
    // Values >= 70 are 770, 387, 269; the smallest of those is 269 at position 3.
    model._set("A1", "=MATCH(70,{770,387,269,69,52.8,43.5,24},-1)");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "3");
}

#[test]
fn test_match_array_wildcard() {
    let mut model = new_empty_model();
    model._set("A1", r#"=MATCH("ban*",{"apple","banana","cherry"},0)"#);
    model.evaluate();
    assert_eq!(model._get_text("A1"), "2");
}

#[test]
fn test_match_array_not_a_vector() {
    let mut model = new_empty_model();
    model._set("A1", "=MATCH(1,{1,2;3,4},0)");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "#ERROR!");
}

#[test]
fn test_match_exact_blank_lookup_value() {
    let mut model = new_empty_model();
    // A1 and B1 are empty; the other entries represent FALSE, empty text, and 0.
    model._set("B2", "FALSE");
    model._set("B3", r#"="""#);
    model._set("B4", "0");
    model._set("C1", "=MATCH(A1,B1:B4,0)");
    model._set("C2", "=MATCH(A1,B1:B3,0)");
    model._set("C3", "=MATCH(A1,B4:B4,0)");
    model.evaluate();
    assert_eq!(model._get_text("C1"), "4");
    assert_eq!(model._get_text("C2"), "#N/A");
    assert_eq!(model._get_text("C3"), "1");
}

#[test]
fn test_match_exact_omitted_lookup_value() {
    let mut model = new_empty_model();
    model._set("A1", "=MATCH(,{5,0,7},0)");
    model._set("A2", "=MATCH(,{FALSE,0,7},0)");
    model._set("A3", "=MATCH(,{FALSE,5,7},0)");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "2");
    assert_eq!(model._get_text("A2"), "2");
    assert_eq!(model._get_text("A3"), "#N/A");
}

#[test]
fn test_match_approximate_blank_lookup_value() {
    // A blank or omitted lookup value is the number 0 in every match mode
    let mut model = new_empty_model();
    model._set("C1", "=MATCH(A1,{-1,0,1},1)");
    model._set("C2", "=MATCH(,{-1,0,1},1)");
    model._set("C3", "=MATCH(A1,{-1,0,1})");
    model._set("C4", "=MATCH(A1,{1,0,-1},-1)");
    model._set("C5", "=MATCH(,{1,0,-1},-1)");
    model._set("C6", "=MATCH(A1,{1,2,3},1)");
    model.evaluate();
    assert_eq!(model._get_text("C1"), "2");
    assert_eq!(model._get_text("C2"), "2");
    assert_eq!(model._get_text("C3"), "2");
    assert_eq!(model._get_text("C4"), "2");
    assert_eq!(model._get_text("C5"), "2");
    assert_eq!(model._get_text("C6"), "#N/A");
}
