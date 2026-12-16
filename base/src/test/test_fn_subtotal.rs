#![allow(clippy::unwrap_used)]

use crate::model::DefinedNameEntry;
use crate::test::util::new_empty_model;

#[test]
fn var_leaves_out_hidden_rows() {
    let mut model = new_empty_model();
    model._set("A1", "2");
    model._set("A2", "8");
    model._set("A3", "4");
    model.set_row_hidden(0, 2, true).unwrap();
    model._set("B1", "=SUBTOTAL(10,A1:A3)");
    model._set("B2", "=SUBTOTAL(11,A1:A3)");
    model._set("B3", "=SUBTOTAL(110,A1:A3)");
    model._set("B4", "=SUBTOTAL(111,A1:A3)");
    model.evaluate();
    // 10 and 11 take the three numbers
    assert_eq!(model._get_text("B1"), "9.333333333");
    assert_eq!(model._get_text("B2"), "6.222222222");
    // 110 and 111 only 2 and 4
    assert_eq!(model._get_text("B3"), "2");
    assert_eq!(model._get_text("B4"), "1");
}

#[test]
fn product_of_no_numbers() {
    let mut model = new_empty_model();
    model._set("A1", "2");
    model._set("A2", "8");
    // B1:B2 holds no number
    model._set("B1", "x");
    model._set("C1", "=SUBTOTAL(6,A1:A2)");
    model._set("C2", "=SUBTOTAL(6,B1:B2)");
    model._set("C3", "=SUBTOTAL(106,B1:B2)");
    model._set("C4", "=PRODUCT(B1:B2)");
    model.evaluate();
    assert_eq!(model._get_text("C1"), "16");
    assert_eq!(model._get_text("C2"), "0");
    assert_eq!(model._get_text("C3"), "0");
    assert_eq!(model._get_text("C4"), "0");
}

// SUBTOTAL and AGGREGATE leave out the cells with one of the two anywhere in
// their formula
#[test]
fn nested_anywhere_in_the_formula() {
    for formula in [
        "=SUBTOTAL(9,A1:A2)",
        "=AGGREGATE(9,4,A1:A2)",
        "=SUBTOTAL(9,A1:A2)+1",
        "=-AGGREGATE(9,4,A1:A2)",
        "=SUBTOTAL(9,A1:A2)&\"\"",
        "=SUBTOTAL(9,A1:A2)>0",
        "=IFERROR(AGGREGATE(1,6,A1:A2),0)",
        // not evaluated
        "=IF(FALSE,SUBTOTAL(9,A1:A2),10)",
        "=LET(t,SUBTOTAL(9,A1:A2),t+1)",
        "=LAMBDA(x,SUBTOTAL(9,x))(A1:A2)",
    ] {
        let mut model = new_empty_model();
        model._set("A1", "1");
        model._set("A2", "2");
        model._set("A3", formula);
        model._set("B1", "=SUBTOTAL(3,A1:A3)");
        model._set("B2", "=SUBTOTAL(103,A1:A3)");
        model._set("B3", "=AGGREGATE(3,0,A1:A3)");
        model._set("B4", "=AGGREGATE(3,4,A1:A3)");
        model.evaluate();
        assert_eq!(model._get_text("B1"), "2", "{formula}");
        assert_eq!(model._get_text("B2"), "2", "{formula}");
        assert_eq!(model._get_text("B3"), "2", "{formula}");
        // options 4 to 7 keep them
        assert_eq!(model._get_text("B4"), "3", "{formula}");
    }
}

// Only the formula of the cell counts, not what it refers to
#[test]
fn names_and_references_are_not_nested() {
    let mut model = new_empty_model();
    model
        .new_defined_name(DefinedNameEntry::new(
            "NestedTotal",
            "SUBTOTAL(9,Sheet1!$A$1:$A$2)",
        ))
        .unwrap();
    model._set("A1", "1");
    model._set("A2", "2");
    model._set("A3", "=NestedTotal");
    model._set("C1", "=SUBTOTAL(9,A1:A2)");
    model._set("A4", "=C1");
    model._set("B1", "=SUBTOTAL(9,A1:A4)");
    model._set("B2", "=AGGREGATE(9,0,A1:A4)");
    model.evaluate();
    assert_eq!(model._get_text("B1"), "9");
    assert_eq!(model._get_text("B2"), "9");
}
