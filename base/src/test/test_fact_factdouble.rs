#![allow(clippy::unwrap_used)]

use crate::test::util::new_empty_model;

#[test]
fn arguments() {
    let mut model = new_empty_model();
    model._set("A1", "=FACT()");
    model._set("A2", "=FACTDOUBLE()");
    model._set("A3", "=FACT(3)");
    model._set("A4", "=FACTDOUBLE(3)");
    model._set("A5", "=FACT(1, 2)");
    model._set("A6", "=FACTDOUBLE(1, 2)");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"#ERROR!");
    assert_eq!(model._get_text("A2"), *"#ERROR!");
    assert_eq!(model._get_text("A3"), *"6");
    assert_eq!(model._get_text("A4"), *"3");
    assert_eq!(model._get_text("A5"), *"#ERROR!");
    assert_eq!(model._get_text("A6"), *"#ERROR!");
}

#[test]
fn booleans_are_value_errors() {
    // FACTDOUBLE and SQRTPI come from the Analysis ToolPak and, unlike FACT and SQRT,
    // Excel does not read TRUE or FALSE as 1 or 0 in them.
    let mut model = new_empty_model();
    model._set("B1", "TRUE");
    model._set("B2", "FALSE");
    model._set("A1", "=FACTDOUBLE(TRUE)");
    model._set("A2", "=FACTDOUBLE(FALSE)");
    model._set("A3", "=FACTDOUBLE(B1)");
    model._set("A4", "=SUM(FACTDOUBLE({5,TRUE}))");
    model._set("A5", "=SUM(FACTDOUBLE({5,6}))");
    model._set("A6", "=FACTDOUBLE(\"5\")");
    model._set("A7", "=SQRTPI(TRUE)");
    model._set("A8", "=SQRTPI(B2)");
    model._set("A9", "=SUM(SQRTPI(B1:B2))");
    model._set("A10", "=SQRTPI(--TRUE)");
    model._set("A11", "=FACT(TRUE)");
    model._set("A12", "=SQRT(TRUE)");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"#VALUE!");
    assert_eq!(model._get_text("A2"), *"#VALUE!");
    assert_eq!(model._get_text("A3"), *"#VALUE!");
    assert_eq!(model._get_text("A4"), *"#VALUE!");
    assert_eq!(model._get_text("A5"), *"63");
    assert_eq!(model._get_text("A6"), *"15");
    assert_eq!(model._get_text("A7"), *"#VALUE!");
    assert_eq!(model._get_text("A8"), *"#VALUE!");
    assert_eq!(model._get_text("A9"), *"#VALUE!");
    assert_eq!(model._get_text("A10"), *"1.772453851");
    assert_eq!(model._get_text("A11"), *"1");
    assert_eq!(model._get_text("A12"), *"1");
}
