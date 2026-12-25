#![allow(clippy::unwrap_used)]

use crate::test::util::new_empty_model;

#[test]
fn test_fn_f_test_sanity() {
    let mut model = new_empty_model();

    // Valid call
    model._set("A1", "=F.TEST(A2:A7, B2:B7)");
    model._set("A2", "9");
    model._set("A3", "12");
    model._set("A4", "14");
    model._set("A5", "16");
    model._set("A6", "18");
    model._set("A7", "20");
    model._set("B2", "11");
    model._set("B3", "10");
    model._set("B4", "15");
    model._set("B5", "17");
    model._set("B6", "19");
    model._set("B7", "21");

    // Too few args
    model._set("A8", "=F.TEST(A2:A7)");

    // Too many args
    model._set("A9", "=F.TEST(A2:A7, B2:B7, C2:C7)");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"0.859284302");
    assert_eq!(model._get_text("A8"), *"#ERROR!");
    assert_eq!(model._get_text("A9"), *"#ERROR!");
}

// Whole columns are read only as far as the used area: the cells past it are
// empty, and F.TEST skips empty cells.
#[test]
fn test_fn_f_test_whole_columns() {
    let mut model = new_empty_model();
    for (row, (x, y)) in [(3, 4), (5, 9), (2, 2), (8, 11), (6, 7)].iter().enumerate() {
        model._set(&format!("D{}", row + 1), &x.to_string());
        model._set(&format!("E{}", row + 1), &y.to_string());
    }
    model._set("A1", "=F.TEST(D:D,E:E)=F.TEST(D1:D5,E1:E5)");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "TRUE");
}

// The larger variance over the smaller one is 1.15 with 3 and 9 degrees of freedom, and
// more than half of that distribution lies above it. A probability is never more than 1.
#[test]
fn test_fn_f_test_similar_variances() {
    let mut model = new_empty_model();
    for (i, v) in ["1", "2", "3", "6"].iter().enumerate() {
        model._set(&format!("A{}", i + 1), v);
    }
    for (i, v) in ["8", "9", "7", "6", "5", "8", "4", "2", "9", "8"]
        .iter()
        .enumerate()
    {
        model._set(&format!("B{}", i + 1), v);
    }
    model._set("C1", "=ROUND(F.TEST(A1:A4,B1:B10),9)");
    model._set("C2", "=ROUND(F.TEST(B1:B10,A1:A4),9)");
    model.evaluate();
    // SciPy: f = var(a) / var(b); 2 * min(stats.f.cdf(f, 3, 9), stats.f.sf(f, 3, 9))
    assert_eq!(model._get_text("C1"), *"0.985265908");
    assert_eq!(model._get_text("C2"), *"0.985265908");
}
