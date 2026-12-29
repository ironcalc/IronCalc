#![allow(clippy::unwrap_used)]

use crate::test::util::new_empty_model;

#[test]
fn test_fn_average_arguments() {
    let mut model = new_empty_model();
    model._set("A1", "=AVERAGE()");
    model._set("A2", "=AVERAGEA()");
    model.evaluate();

    assert_eq!(model._get_text("A1"), *"#ERROR!");
    assert_eq!(model._get_text("A2"), *"#ERROR!");
}

#[test]
fn test_fn_average_minimal() {
    let mut model = new_empty_model();
    model._set("B1", "1");
    model._set("B2", "2");
    model._set("B3", "3");
    model._set("B4", "'2");
    // B5 is empty
    model._set("B6", "true");
    model._set("A1", "=AVERAGE(B1:B6)");
    model._set("A2", "=AVERAGEA(B1:B6)");
    model.evaluate();

    assert_eq!(model._get_text("A1"), *"2");
    assert_eq!(model._get_text("A2"), *"1.4");
}

// ── whole columns ────────────────────────────────────────────────────────────

// A whole column is walked only as far as the sheet's used area: the cells
// past it are empty, and these functions skip empty cells. AVERAGEA, MAXA and
// MINA count text as 0.
#[test]
fn whole_column() {
    let mut model = new_empty_model();
    model._set("D1", "5");
    model._set("D2", "text");
    model._set("D4", "-2");
    model._set("D5", "3");
    model._set("A1", "=AVERAGE(D:D)");
    model._set("A2", "=AVERAGEA(D:D)");
    model._set("A3", "=MAXA(D:D)");
    model._set("A4", "=MINA(D:D)");
    model._set("A5", "=MEDIAN(D:D)");
    model._set("A6", "=GEOMEAN(E:E)");
    model._set("E1", "2");
    model._set("E2", "8");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "2");
    assert_eq!(model._get_text("A2"), "1.5");
    assert_eq!(model._get_text("A3"), "5");
    assert_eq!(model._get_text("A4"), "-2");
    assert_eq!(model._get_text("A5"), "3");
    assert_eq!(model._get_text("A6"), "4");
}

#[test]
fn whole_column_sees_a_spill_beyond_the_used_area() {
    let mut model = new_empty_model();
    model._set("A1", "=SEQUENCE(1,1,AVERAGE(D:D))");
    model._set("B1", "=SEQUENCE(1,1,AVERAGEA(D:D))");
    model._set("C1", "=SEQUENCE(3,1,10)");
    model._set("D1", "=SEQUENCE(5)");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "3");
    assert_eq!(model._get_text("B1"), "3");
    assert!(model.evaluation.restarts_in_last_evaluation >= 1);
}

// ── arrays ───────────────────────────────────────────────────────────────────

// A boolean inside an array is ignored, like in a range. Typed directly as an
// argument it counts as 1 or 0, and MAXA and MINA always count it.
#[test]
fn booleans_in_arrays_are_ignored() {
    let mut model = new_empty_model();
    model._set("A1", "=MEDIAN({FALSE,20,30})");
    model._set("A2", "=AVERAGE({FALSE,20,30})");
    model._set("A3", "=MEDIAN(FALSE,20,30)");
    model._set("A4", "=MAXA({FALSE,-5})");
    model._set("A5", "=GEOMEAN({FALSE,2,8})");
    model._set("A6", "=HARMEAN({FALSE,2,6})");
    model.evaluate();

    assert_eq!(model._get_text("A1"), *"25");
    assert_eq!(model._get_text("A2"), *"25");
    assert_eq!(model._get_text("A3"), *"20");
    assert_eq!(model._get_text("A4"), *"0");
    assert_eq!(model._get_text("A5"), *"4");
    assert_eq!(model._get_text("A6"), *"3");
}

#[test]
fn test_fn_averagea_arrays() {
    let mut model = new_empty_model();
    model._set("B1", "5");
    model._set("B2", "3");
    model._set("B3", "8");
    model._set("B4", "1");
    // (5 + 3 + 8 + 1) / 4
    model._set("A1", "=AVERAGEA(B1:B4*1)");
    // Booleans are ignored and text is 0: (1 + 0 + 5) / 3
    model._set("A2", "=AVERAGEA({1,TRUE,FALSE,\"a\",5})");
    model._set("A3", "=AVERAGEA(1/{1,0})");
    // A comparison gives only booleans, so there is nothing to average
    model._set("A4", "=AVERAGEA(B1:B4>4)");
    // An array next to a cell reference: (2 + 4 + 5) / 3
    model._set("A5", "=AVERAGEA({2,4},B1)");
    // Without a value for the 0, IF gives {5,FALSE}
    model._set("A6", "=AVERAGEA(IF({1,0},5))");
    // As an argument or in a cell a boolean counts: (1 + 3 + 1) / 3
    model._set("C1", "true");
    model._set("A7", "=AVERAGEA(TRUE,{TRUE,3},C1)");
    model.evaluate();

    assert_eq!(model._get_text("A1"), *"4.25");
    assert_eq!(model._get_text("A2"), *"2");
    assert_eq!(model._get_text("A3"), *"#DIV/0!");
    assert_eq!(model._get_text("A4"), *"#DIV/0!");
    assert_eq!(model._get_text("A5"), *"3.666666667");
    assert_eq!(model._get_text("A6"), *"5");
    assert_eq!(model._get_text("A7"), *"1.666666667");
}

#[test]
fn test_fn_averagea_union() {
    let mut model = new_empty_model();
    model._set("A1", "1");
    model._set("A2", "2");
    model._set("A3", "3");
    model._set("B5", "4");
    model._set("B6", "5");
    model._set("B7", "6");
    // (1 + 2 + 3 + 4 + 5 + 6) / 6
    model._set("D1", "=AVERAGEA((A1:A3,B5:B7))");
    // The union next to other arguments: (21 + 10 + 1) / 8
    model._set("D2", "=AVERAGEA(10,(A1:A3,B5:B7),TRUE)");
    // The same areas as two arguments
    model._set("D3", "=AVERAGEA(A1:A3,B5:B7)");
    model.evaluate();

    assert_eq!(model._get_text("D1"), *"3.5");
    assert_eq!(model._get_text("D2"), *"4");
    assert_eq!(model._get_text("D3"), *"3.5");
}

#[test]
fn test_fn_averagea_union_with_text_and_booleans() {
    let mut model = new_empty_model();
    model._set("A1", "hello");
    model._set("A2", "true");
    model._set("A3", "4");
    model._set("C1", "false");
    model._set("C2", "6");
    // C3 is empty and is skipped
    // Text in a cell is 0, TRUE is 1 and FALSE is 0: (0 + 1 + 4 + 0 + 6) / 5
    model._set("E1", "=AVERAGEA((A1:A3,C1:C3))");
    // AVERAGE only takes the numbers: (4 + 6) / 2
    model._set("E2", "=AVERAGE((A1:A3,C1:C3))");
    // Areas of one cell: text in a referenced cell still counts as 0
    model._set("E3", "=AVERAGEA((A1,A3))");
    // An error in any of the areas is returned
    model._set("C4", "=1/0");
    model._set("E4", "=AVERAGEA((A1:A3,C1:C4))");
    model.evaluate();

    assert_eq!(model._get_text("E1"), *"2.2");
    assert_eq!(model._get_text("E2"), *"5");
    assert_eq!(model._get_text("E3"), *"2");
    assert_eq!(model._get_text("E4"), *"#DIV/0!");
}

#[test]
fn test_fn_averagea_intersection() {
    let mut model = new_empty_model();
    model._set("A1", "1");
    model._set("B1", "2");
    model._set("C1", "3");
    model._set("A2", "x");
    model._set("B2", "true");
    model._set("C2", "5");
    model._set("A3", "7");
    model._set("B3", "8");
    model._set("C3", "9");
    // B2:C3 is TRUE, 5, 8, 9: (1 + 5 + 8 + 9) / 4
    model._set("E1", "=AVERAGEA(A1:C3 B2:D4)");
    // Only A2, which holds text
    model._set("E2", "=AVERAGEA(A1:C2 A2:A3)");
    model._set("E3", "=AVERAGEA(A1:A3 C1:C3)");
    // A union intersected with a range gives A2 and C2: (0 + 5) / 2
    model._set("E4", "=AVERAGEA((A1:A3,C1:C3) A2:C2)");
    model.evaluate();

    assert_eq!(model._get_text("E1"), *"5.75");
    assert_eq!(model._get_text("E2"), *"0");
    assert_eq!(model._get_text("E3"), *"#NULL!");
    assert_eq!(model._get_text("E4"), *"2.5");
}

// A LAMBDA that is not called is not a value: #CALC!, as when it is left in a cell
#[test]
fn test_fn_averagea_lambda() {
    let mut model = new_empty_model();
    model._set("A1", "=AVERAGEA(LAMBDA(x,x))");
    model._set("A2", "=AVERAGEA(1,LAMBDA(x,x))");
    model._set("A3", "=LET(f,LAMBDA(x,x),AVERAGEA(f))");
    // Called, it gives a value like any other: (1 + 8) / 2
    model._set("A4", "=AVERAGEA(1,LAMBDA(x,x*2)(4))");
    model.evaluate();

    assert_eq!(model._get_text("A1"), *"#CALC!");
    assert_eq!(model._get_text("A2"), *"#CALC!");
    assert_eq!(model._get_text("A3"), *"#CALC!");
    assert_eq!(model._get_text("A4"), *"4.5");
}
