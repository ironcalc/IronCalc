#![allow(clippy::unwrap_used)]

use crate::test::util::new_empty_model;

#[test]
fn basic_functions() {
    let mut model = new_empty_model();
    model._set("A1", "10");
    model._set("A2", "20");
    model._set("A3", "20");
    model._set("A4", "30");
    model._set("A5", "text");

    model._set("B1", "=AGGREGATE(1, 4, A1:A5)"); // AVERAGE
    model._set("B2", "=AGGREGATE(2, 4, A1:A5)"); // COUNT
    model._set("B3", "=AGGREGATE(3, 4, A1:A5)"); // COUNTA
    model._set("B4", "=AGGREGATE(4, 4, A1:A5)"); // MAX
    model._set("B5", "=AGGREGATE(5, 4, A1:A5)"); // MIN
    model._set("B6", "=AGGREGATE(6, 4, A1:A5)"); // PRODUCT
    model._set("B7", "=AGGREGATE(9, 4, A1:A5)"); // SUM
    model._set("B8", "=AGGREGATE(12, 4, A1:A5)"); // MEDIAN
    model._set("B9", "=AGGREGATE(13, 4, A1:A5)"); // MODE.SNGL
    model._set("B10", "=AGGREGATE(14, 4, A1:A5, 2)"); // LARGE
    model._set("B11", "=AGGREGATE(15, 4, A1:A5, 2)"); // SMALL
    model._set("B12", "=AGGREGATE(16, 4, A1:A5, 0.5)"); // PERCENTILE.INC
    model._set("B13", "=AGGREGATE(17, 4, A1:A5, 1)"); // QUARTILE.INC
    model._set("B14", "=AGGREGATE(18, 4, A1:A5, 0.5)"); // PERCENTILE.EXC
    model._set("B15", "=AGGREGATE(19, 4, A1:A5, 2)"); // QUARTILE.EXC
    model.evaluate();

    assert_eq!(model._get_text("B1"), "20");
    assert_eq!(model._get_text("B2"), "4");
    assert_eq!(model._get_text("B3"), "5");
    assert_eq!(model._get_text("B4"), "30");
    assert_eq!(model._get_text("B5"), "10");
    assert_eq!(model._get_text("B6"), "120000");
    assert_eq!(model._get_text("B7"), "80");
    assert_eq!(model._get_text("B8"), "20");
    assert_eq!(model._get_text("B9"), "20");
    assert_eq!(model._get_text("B10"), "20");
    assert_eq!(model._get_text("B11"), "20");
    assert_eq!(model._get_text("B12"), "20");
    assert_eq!(model._get_text("B13"), "17.5");
    assert_eq!(model._get_text("B14"), "20");
    assert_eq!(model._get_text("B15"), "20");
}

#[test]
fn options_hidden_errors_and_nested() {
    let mut model = new_empty_model();
    model._set("A1", "10");
    model._set("A2", "20");
    model._set("A3", "=1/0");
    model._set("A4", "=SUBTOTAL(9, A1:A1)");
    model._set("A5", "=AGGREGATE(9, 4, A1:A1)");
    model.set_row_hidden(0, 2, true).unwrap();

    // Option 0: ignore nested SUBTOTAL/AGGREGATE (hits #DIV/0! in A3)
    model._set("B1", "=AGGREGATE(9, 0, A1:A5)");
    // Option 2: ignore nested + errors (includes hidden A2=20, skips A3/A4/A5 -> 30)
    model._set("B2", "=AGGREGATE(9, 2, A1:A5)");
    // Option 3: ignore hidden + nested + errors (only A1=10)
    model._set("B3", "=AGGREGATE(9, 3, A1:A5)");
    // Option 6: ignore errors only (includes hidden A2=20 and nested A4=10, A5=10 -> 50)
    model._set("B4", "=AGGREGATE(9, 6, A1:A5)");
    // Option 7: ignore hidden + errors (includes A1=10 and nested A4=10, A5=10 -> 30)
    model._set("B5", "=AGGREGATE(9, 7, A1:A5)");
    model.evaluate();

    assert_eq!(model._get_text("B1"), "#DIV/0!");
    assert_eq!(model._get_text("B2"), "30");
    assert_eq!(model._get_text("B3"), "10");
    assert_eq!(model._get_text("B4"), "50");
    assert_eq!(model._get_text("B5"), "30");
}

#[test]
fn arrays_and_errors() {
    let mut model = new_empty_model();
    model._set("A1", "=AGGREGATE(14, 6, {10, 50, 30}, 2)");
    model._set("A2", "=AGGREGATE(15, 6, {10, 50, 30}, 1)");
    model._set("A3", "=AGGREGATE(9, 4, {1, 2, 3})");
    model._set("A4", "=AGGREGATE(0, 4, {1, 2})");
    model._set("A5", "=AGGREGATE(20, 4, {1, 2})");
    model._set("A6", "=AGGREGATE(9, 8, {1, 2})");
    model._set("A7", "=AGGREGATE(14, 4, {1, 2})");
    model._set("A8", "=AGGREGATE(14, 4, {1, 2}, 5)");
    model.evaluate();

    assert_eq!(model._get_text("A1"), "30");
    assert_eq!(model._get_text("A2"), "10");
    assert_eq!(model._get_text("A3"), "6");
    assert_eq!(model._get_text("A4"), "#VALUE!");
    assert_eq!(model._get_text("A5"), "#VALUE!");
    assert_eq!(model._get_text("A6"), "#VALUE!");
    assert_eq!(model._get_text("A7"), "#VALUE!");
    assert_eq!(model._get_text("A8"), "#NUM!");
}
