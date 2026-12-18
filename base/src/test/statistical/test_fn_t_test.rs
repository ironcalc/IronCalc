#![allow(clippy::unwrap_used)]
use crate::test::util::new_empty_model;
#[test]
fn test_fn_t_test_smoke() {
    let mut model = new_empty_model();
    model._set("A2", "3");
    model._set("A3", "4");
    model._set("A4", "5");
    model._set("A5", "6");
    model._set("A6", "10");
    model._set("A7", "3");
    model._set("A8", "2");
    model._set("A9", "4");
    model._set("A10", "7");

    model._set("B2", "6");
    model._set("B3", "19");
    model._set("B4", "3");
    model._set("B5", "2");
    model._set("B6", "13");
    model._set("B7", "4");
    model._set("B8", "5");
    model._set("B9", "17");
    model._set("B10", "3");

    model._set("C1", "=T.TEST(A2:A10, B2:B10, 1, 1)");
    model._set("C2", "=T.TEST(A2:A10, B2:B10, 1, 2)");
    model._set("C3", "=T.TEST(A2:A10, B2:B10, 1, 3)");
    model._set("C4", "=T.TEST(A2:A10, B2:B10, 2, 1)");
    model._set("C5", "=T.TEST(A2:A10, B2:B10, 2, 2)");
    model._set("C6", "=T.TEST(A2:A10, B2:B10, 2, 3)");

    model.evaluate();

    assert_eq!(model._get_text("C1"), *"0.103836888");
    assert_eq!(model._get_text("C2"), *"0.100244599");
    assert_eq!(model._get_text("C3"), *"0.105360319");
    assert_eq!(model._get_text("C4"), *"0.207673777");
    assert_eq!(model._get_text("C5"), *"0.200489197");
    assert_eq!(model._get_text("C6"), *"0.210720639");
}

#[test]
fn test_fn_t_test_paired_different_lengths() {
    let mut model = new_empty_model();
    model._set("A1", "1");
    model._set("A2", "2");
    model._set("A3", "4");
    model._set("A4", "8");
    model._set("A5", "16");

    model._set("B1", "32");
    model._set("B2", "64");
    model._set("B3", "128");
    model._set("B4", "256");
    model._set("B5", "512");
    model._set("B6", "1024");

    model._set("C1", "=T.TEST({1,2,4,8}, {32,64,128,256,512}, 1, 1)");
    model._set("C2", "=T.TEST(A1:A5, B1:B6, 2, 1)");
    // Only the paired test needs the same number of data points
    model._set("C3", "=T.TEST(A1:A5, B1:B6, 1, 2)");
    model._set("C4", "=T.TEST(A1:A5, B1:B6, 1, 3)");
    // A pair with a non-numeric value is skipped
    model._set("D1", "1");
    model._set("D2", "text");
    model._set("D3", "5");
    model._set("D4", "8");
    model._set("D5", "20");
    model._set("C5", "=T.TEST(D1:D5, B1:B5, 1, 1)");

    model.evaluate();

    assert_eq!(model._get_text("C1"), *"#N/A");
    assert_eq!(model._get_text("C2"), *"#N/A");
    assert_eq!(model._get_text("C3"), *"0.043187507");
    assert_eq!(model._get_text("C4"), *"0.043297101");
    assert_eq!(model._get_text("C5"), *"0.055666031");
}
