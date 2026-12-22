#![allow(clippy::unwrap_used)]

use crate::test::util::new_empty_model;

#[test]
fn test_fn_chisq_test_smoke() {
    let mut model = new_empty_model();
    model._set("A2", "48");
    model._set("A3", "32");
    model._set("A4", "12");
    model._set("A5", "1");
    model._set("A6", "'13");
    model._set("A7", "TRUE");
    model._set("A8", "1");
    model._set("A9", "13");
    model._set("A10", "15");

    model._set("B2", "55");
    model._set("B3", "34");
    model._set("B4", "13");
    model._set("B5", "blah");
    model._set("B6", "13");
    model._set("B7", "1");
    model._set("B8", "TRUE");
    model._set("B9", "'14");
    model._set("B10", "16");

    model._set("C1", "=CHISQ.TEST(A2:A10, B2:B10)");
    model.evaluate();
    assert_eq!(model._get_text("C1"), *"0.997129538");
}

#[test]
fn arrays() {
    let mut model = new_empty_model();
    model._set("A2", "TRUE");
    model._set("A3", "4");
    model._set("A4", "'3");
    model._set("B2", "2");
    model._set("B3", "2");
    model._set("B4", "2");
    model._set("C1", "=CHISQ.TEST(A2:A4, B2:B4)");

    model._set("G5", "=CHISQ.TEST({TRUE,4,\"3\"}, {2,2,2})");

    // 1D arrays with different shapes
    model._set("G6", "=CHISQ.TEST({1,2,3}, {3;3;4})");

    // 2D array
    model._set("G7", "=CHISQ.TEST({1,2;3,4},{2,3;2,2})");

    // 1D arrays with same shape
    model._set("G8", "=CHISQ.TEST({1,2,3,4}, {2,3,4,5})");

    model.evaluate();
    assert_eq!(model._get_text("C1"), *"0.367879441");
    assert_eq!(model._get_text("G5"), *"0.367879441");

    assert_eq!(model._get_text("G6"), *"0.383531573");

    assert_eq!(model._get_text("G7"), *"0.067889155");

    assert_eq!(model._get_text("G8"), *"0.733094495");
}

#[test]
fn more_arrays() {
    let mut model = new_empty_model();
    model._set("V20", "2");
    model._set("V21", "4");
    model._set("W20", "3");
    model._set("W21", "5");
    model._set("C1", "=CHISQ.TEST({1,2;3,4},V20:W21)");
    model._set("C2", "=CHISQ.TEST({1,2;3,4}, {2,3;4,5})");
    model.evaluate();
    assert_eq!(model._get_text("C1"), *"0.257280177");
    assert_eq!(model._get_text("C2"), *"0.257280177");
}

#[test]
fn array_ranges() {
    let mut model = new_empty_model();
    model._set("A2", "TRUE");
    model._set("A3", "4");
    model._set("A4", "'3");
    model._set("B2", "2");
    model._set("B3", "2");
    model._set("B4", "2");
    model._set("C1", "=CHISQ.TEST(A2:A4, {2;2;2})");

    model._set("G5", "=CHISQ.TEST({TRUE;4;\"3\"}, B2:B4)");
    model.evaluate();

    assert_eq!(model._get_text("C1"), *"0.367879441");
    assert_eq!(model._get_text("G5"), *"0.367879441");
}

#[test]
fn array_2d_ranges() {
    let mut model = new_empty_model();
    model._set("A2", "2");
    model._set("B2", "3");
    model._set("C2", "4");
    model._set("A3", "5");
    model._set("B3", "6");
    model._set("C3", "7");
    model._set("G1", "=CHISQ.TEST({1,2,3;4,2,6}, A2:C3)");
    model.evaluate();
    assert_eq!(model._get_text("G1"), *"0.129195493");
}

#[test]
fn ranges_1d() {
    let mut model = new_empty_model();
    model._set("A2", "1");
    model._set("A3", "2");
    model._set("A4", "3");
    model._set("B2", "4");
    model._set("C2", "5");
    model._set("D2", "6");
    model._set("G1", "=CHISQ.TEST(A2:A4, B2:D2)");
    model._set("G2", "=CHISQ.TEST(B2:D2, A2:A4)");

    model.evaluate();
    assert_eq!(model._get_text("G1"), *"0.062349477");
    assert_eq!(model._get_text("G2"), *"0.000261259");
}

#[test]
fn arguments() {
    let mut model = new_empty_model();

    model._set("A1", "1");
    model._set("A2", "2");
    model._set("A3", "3");
    model._set("B1", "4");
    model._set("B2", "5");
    model._set("B3", "6");

    model._set("C1", "=CHISQ.TEST()");
    model._set("C2", "=CHISQ.TEST(A1:B3)");
    model._set("C3", "=CHISQ.TEST(A1:A3, B1:B3)");

    model.evaluate();
    assert_eq!(model._get_text("C1"), *"#ERROR!");
    assert_eq!(model._get_text("C2"), *"#ERROR!");
    assert_eq!(model._get_text("C3"), *"0.062349477");
}

#[test]
fn negative_values() {
    let mut model = new_empty_model();
    for (row, (actual, expected)) in [(-1i32, 3i32), (-2, -4), (-3, 2), (-4, -3)]
        .iter()
        .enumerate()
    {
        model._set(&format!("A{}", row + 1), &actual.to_string());
        model._set(&format!("B{}", row + 1), &expected.to_string());
        // All negative
        model._set(&format!("D{}", row + 1), &(-expected.abs()).to_string());
    }
    // Negative values are fine as long as the statistic is not negative
    model._set(
        "C1",
        "=ABS(CHISQ.TEST(A1:A4, B1:B4)/8.9539491247628614E-4-1)<1E-12",
    );
    model._set("C2", "=CHISQ.TEST(A1:A4, D1:D4)");
    model.evaluate();
    assert_eq!(model._get_text("C1"), *"TRUE");
    assert_eq!(model._get_text("C2"), *"#NUM!");
}

#[test]
fn ranges_without_numbers() {
    let mut model = new_empty_model();
    for row in 1..=4 {
        model._set(&format!("B{row}"), &(row + 1).to_string());
        model._set(&format!("C{row}"), "TRUE");
        model._set(&format!("D{row}"), &format!("'{row}"));
    }
    // E is text and numbers, F numbers and text: no pair of two numbers
    model._set("E1", "'1");
    model._set("E2", "2");
    model._set("F1", "3");
    model._set("F2", "'4");

    model._set("G1", "=CHISQ.TEST(A1:A4, B1:B4)");
    model._set("G2", "=CHISQ.TEST(B1:B4, A1:A4)");
    model._set("G3", "=CHISQ.TEST(C1:C4, C1:C4)");
    model._set("G4", "=CHISQ.TEST(D1:D4, B1:B4)");
    model._set("G5", "=CHISQ.TEST(E1:E2, F1:F2)");
    model.evaluate();
    assert_eq!(model._get_text("G1"), *"#DIV/0!");
    assert_eq!(model._get_text("G2"), *"#DIV/0!");
    assert_eq!(model._get_text("G3"), *"#DIV/0!");
    assert_eq!(model._get_text("G4"), *"#DIV/0!");
    assert_eq!(model._get_text("G5"), *"1");
}

#[test]
fn arguments_that_do_not_pair_up() {
    let mut model = new_empty_model();
    model._set("A1", "1");
    model._set("A2", "2");
    model._set("B1", "2");
    model._set("B2", "1");
    model._set("B3", "3");

    model._set("C1", "=CHISQ.TEST(A1, B1)");
    model._set("C2", "=CHISQ.TEST(A1:A1, B1:B1)");
    model._set("C3", "=CHISQ.TEST(A1:A2, B1:B3)");
    model._set("C4", "=CHISQ.TEST(, B1:B3)");
    model._set("C5", "=CHISQ.TEST({1,2}, {1,2,3})");
    model.evaluate();
    assert_eq!(model._get_text("C1"), *"#N/A");
    assert_eq!(model._get_text("C2"), *"#N/A");
    assert_eq!(model._get_text("C3"), *"#N/A");
    assert_eq!(model._get_text("C4"), *"#VALUE!");
    assert_eq!(model._get_text("C5"), *"#N/A");
}
