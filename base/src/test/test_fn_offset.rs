#![allow(clippy::unwrap_used)]

use crate::test::util::new_empty_model;

#[test]
fn fn_offset_reference() {
    let mut model = new_empty_model();
    model._set("B1", "12");
    model._set("B2", "13");
    model._set("B3", "15");

    model._set("A1", "=SUM(B1:OFFSET($B$1,3,0))");
    model._set("A2", "=SUM(OFFSET(A1, 1, 1):B3)");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"40");
    assert_eq!(model._get_text("A2"), *"28");
}

// `@` meets OFFSET in the two directions that route through `get_reference`'s
// fallback arm (cast.rs): the `@` node must reach it as a reference (the
// intersected 1x1 range), not be dereferenced to a value.

#[test]
fn fn_offset_of_at_range() {
    // `@` UNDER OFFSET: the ref argument is an @-wrapped range. In D2, @B1:B4
    // intersects to B2; OFFSET(B2, 1, 0) -> B3.
    let mut model = new_empty_model();
    model._set("B1", "10");
    model._set("B2", "20");
    model._set("B3", "30");
    model._set("B4", "40");
    model._set("D2", "=OFFSET(@B1:B4, 1, 0)");
    model.evaluate();

    assert_eq!(model._get_text("D2"), *"30");
}

#[test]
fn fn_rows_of_at_offset() {
    // `@` OVER OFFSET: OFFSET(B1,0,0,4,1) -> B1:B4; `@` in D2 intersects it to
    // B2, a single cell, so ROWS is 1 (not 4).
    let mut model = new_empty_model();
    model._set("B1", "10");
    model._set("B2", "20");
    model._set("B3", "30");
    model._set("B4", "40");
    model._set("D2", "=ROWS(@OFFSET(B1, 0, 0, 4, 1))");
    model.evaluate();

    assert_eq!(model._get_text("D2"), *"1");
}

// Empty `[height]` / `[width]` arguments fall back to the size of the
// reference, as if they were omitted (Excel behaviour).
#[test]
fn fn_offset_empty_height_and_width() {
    let mut model = new_empty_model();
    model._set("B1", "1");
    model._set("C1", "2");
    model._set("B2", "3");
    model._set("C2", "4");
    model._set("B3", "5");
    model._set("C3", "6");

    // Both empty: same size as B1 (1x1) -> B2
    model._set("E1", "=SUM(OFFSET(A1,1,1,,))");
    // Only [height] given, and empty -> 1x1 -> C2
    model._set("E2", "=SUM(OFFSET(A1,1,2,))");
    // [width] empty: width of B1:C2 (2) -> B2:C2
    model._set("E3", "=SUM(OFFSET(B1:C2,1,0,1,))");
    // [height] empty: height of B1:C2 (2) -> B2:B3
    model._set("E4", "=SUM(OFFSET(B1:C2,1,0,,1))");

    model.evaluate();

    assert_eq!(model._get_text("E1"), *"3");
    assert_eq!(model._get_text("E2"), *"4");
    assert_eq!(model._get_text("E3"), *"7");
    assert_eq!(model._get_text("E4"), *"8");
}

// Huge numbers must give #REF! instead of overflowing (which panicked in
// debug builds and produced an invalid range in release builds).
#[test]
fn fn_offset_huge_numbers() {
    let mut model = new_empty_model();
    model._set("A1", "=OFFSET(B2,1E10,0)");
    model._set("A2", "=OFFSET(B2,0,1E10)");
    model._set("A3", "=OFFSET(B2,0,0,1E10,1)");
    model._set("A4", "=OFFSET(B2,0,0,1,1E10)");
    model._set("A5", "=OFFSET(B2,-1E10,0)");
    model._set("A6", "=OFFSET(B2,0,0,-1E10,1)");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"#REF!");
    assert_eq!(model._get_text("A2"), *"#REF!");
    assert_eq!(model._get_text("A3"), *"#REF!");
    assert_eq!(model._get_text("A4"), *"#REF!");
    assert_eq!(model._get_text("A5"), *"#REF!");
    // Negative sizes are still rejected with #VALUE! (see issue #1955)
    assert_eq!(model._get_text("A6"), *"#VALUE!");
}
