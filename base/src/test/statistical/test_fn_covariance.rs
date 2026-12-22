#![allow(clippy::unwrap_used)]

use crate::test::util::new_empty_model;

#[test]
fn test_fn_covariance_smoke() {
    let mut model = new_empty_model();
    model._set("A1", "3");
    model._set("A2", "9");
    model._set("A3", "2");
    model._set("A4", "7");
    model._set("A5", "4");
    model._set("A6", "12");

    model._set("B1", "5");
    model._set("B2", "15");
    model._set("B3", "6");
    model._set("B4", "17");
    model._set("B5", "8");
    model._set("B6", "20");

    model._set("C1", "=COVARIANCE.P(A1:A6, B1:B6)");
    model._set("C2", "=COVARIANCE.S(A1:A6, B1:B6)");
    model.evaluate();

    assert_eq!(model._get_text("C1"), *"19.194444444");
    assert_eq!(model._get_text("C2"), *"23.033333333");
}

#[test]
fn arrays_mixed() {
    let mut model = new_empty_model();

    model._set("A2", "2");
    model._set("A3", "4");
    model._set("A4", "6");
    model._set("A5", "8");

    model._set("B2", "1");
    model._set("B3", "3");
    model._set("B4", "5");
    model._set("B5", "7");

    model._set("C1", "=COVARIANCE.P(A2:A5, {1,3,5,7})");
    model._set("C2", "=COVARIANCE.S(A2:A5, {1,3,5,7})");
    model._set("C3", "=COVARIANCE.P(A2:A5, B2:B5)");
    model._set("C4", "=COVARIANCE.S(A2:A5, B2:B5)");
    model._set("C5", "=COVARIANCE.P({2,4,6,8}, B2:B5)");
    model._set("C6", "=COVARIANCE.S({2,4,6,8}, B2:B5)");
    model._set("C7", "=COVARIANCE.P({2,4,6,8}, {1,3,5,7})");
    model._set("C8", "=COVARIANCE.S({2,4,6,8}, {1,3,5,7})");

    model.evaluate();

    assert_eq!(model._get_text("C1"), *"5");
    assert_eq!(model._get_text("C2"), *"6.666666667");
}

#[test]
fn arguments() {
    let mut model = new_empty_model();

    model._set("A1", "=COVARIANCE.P()");
    model._set("A2", "=COVARIANCE.S()");
    model._set("A3", "=COVARIANCE.P(1)");
    model._set("A4", "=COVARIANCE.S(1)");
    model._set("A5", "=COVARIANCE.P({1}, {2})");
    model._set("A6", "=COVARIANCE.S({1}, {2})");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"#ERROR!");
    assert_eq!(model._get_text("A2"), *"#ERROR!");
    assert_eq!(model._get_text("A3"), *"#ERROR!");
    assert_eq!(model._get_text("A4"), *"#ERROR!");
    assert_eq!(model._get_text("A5"), *"0");
    assert_eq!(model._get_text("A6"), *"#DIV/0!");
}

// ── whole columns ────────────────────────────────────────────────────────────

// Two whole columns are read only as far as the used area of either sheet,
// so the cells stay paired by position: Sheet2's used area is longer, and the
// pairs past Sheet1's data are a text cell against empty cells. Pairs of two
// empty cells, the ones left out, carry no weight.
#[test]
fn test_fn_covariance_whole_columns_on_two_sheets() {
    let mut model = new_empty_model();
    model.new_sheet();
    model._set("D1", "3");
    model._set("D2", "9");
    model._set("D3", "2");
    model._set("Sheet2!D1", "1");
    model._set("Sheet2!D2", "4");
    model._set("Sheet2!D3", "5");
    model._set("Sheet2!D6", "text");
    model._set("A1", "=COVARIANCE.P(D:D,Sheet2!D:D)");
    model._set("A2", "=COVARIANCE.S(D:D,Sheet2!D:D)");
    model._set("A3", "=COVARIANCE.P(D1:D3,Sheet2!D1:D3)");
    model._set("A4", "=COVARIANCE.P(D:D,Sheet2!D1:D3)");
    model.evaluate();
    assert_eq!(model._get_text("A1"), model._get_text("A3"));
    assert_eq!(model._get_text("A1"), "0.777777778");
    assert_eq!(model._get_text("A2"), "1.166666667");
    assert_eq!(model._get_text("A4"), "#N/A");
}

#[test]
fn test_fn_covariance_pairs_without_numbers_are_left_out() {
    let mut model = new_empty_model();
    // Text, an empty cell and a boolean, each against a number
    let first = ["3", "abc", "", "TRUE", "6"];
    let second = ["9", "7", "12", "15", "17"];
    for row in 0..5 {
        model._set(&format!("A{}", row + 1), first[row]);
        model._set(&format!("B{}", row + 1), second[row]);
    }
    model._set("C1", "=COVARIANCE.P(A1:A5, B1:B5)");
    model._set("C2", "=COVARIANCE.S(A1:A5, B1:B5)");
    model._set("C3", "=COVARIANCE.P(B1:B5, A1:A5)");
    // Booleans in an array are left out too
    model._set("C4", "=COVARIANCE.P({TRUE,FALSE,1,2,3}, {1,0,1,2,3})");
    model._set("C5", "=COVARIANCE.S({TRUE,FALSE,1,2,3}, {1,0,1,2,3})");
    // No pair of numbers left
    model._set("C6", "=COVARIANCE.P(A2:A4, B2:B4)");
    model._set("C7", "=COVARIANCE.S(A2:A4, B2:B4)");
    // Different sizes
    model._set("C8", "=COVARIANCE.P(A1:A5, B1:B4)");
    model.evaluate();

    assert_eq!(model._get_text("C1"), *"6");
    assert_eq!(model._get_text("C2"), *"12");
    assert_eq!(model._get_text("C3"), *"6");
    assert_eq!(model._get_text("C4"), *"0.666666667");
    assert_eq!(model._get_text("C5"), *"1");
    assert_eq!(model._get_text("C6"), *"#DIV/0!");
    assert_eq!(model._get_text("C7"), *"#DIV/0!");
    assert_eq!(model._get_text("C8"), *"#N/A");
}

#[test]
fn test_fn_covariance_single_numbers() {
    let mut model = new_empty_model();
    model._set("A1", "1");
    model._set("B1", "2");
    model._set("C1", "=COVARIANCE.P(1, 2)");
    model._set("C2", "=COVARIANCE.S(1, 2)");
    model._set("C3", "=COVARIANCE.P(A1, B1)");
    model._set("C4", "=COVARIANCE.S(A1, B1)");
    model._set("C5", "=COVARIANCE.P(1/0, 2)");
    model.evaluate();

    assert_eq!(model._get_text("C1"), *"0");
    assert_eq!(model._get_text("C2"), *"#DIV/0!");
    assert_eq!(model._get_text("C3"), *"0");
    assert_eq!(model._get_text("C4"), *"#DIV/0!");
    assert_eq!(model._get_text("C5"), *"#DIV/0!");
}
