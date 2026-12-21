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
fn exact_values() {
    let mut model = new_empty_model();
    model._set("A1", "=FACT(0)");
    model._set("A2", "=FACT(5.9)");
    model._set("A3", "=FACT(18)");
    model._set("A4", "=FACT(22)=1124000727777607680000");
    model._set("A5", "=FACT(25)=15511210043330985984000000");
    model._set("A6", "=FACTDOUBLE(0)");
    model._set("A7", "=FACTDOUBLE(6)");
    model._set("A8", "=FACTDOUBLE(15)");
    model._set("A9", "=FACTDOUBLE(-1)");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"1");
    assert_eq!(model._get_text("A2"), *"120");
    assert_eq!(model._get_text("A3"), *"6.40237E+15");
    assert_eq!(model._get_text("A4"), *"TRUE");
    assert_eq!(model._get_text("A5"), *"TRUE");
    assert_eq!(model._get_text("A6"), *"1");
    assert_eq!(model._get_text("A7"), *"48");
    assert_eq!(model._get_text("A8"), *"2027025");
    assert_eq!(model._get_text("A9"), *"1");
}

#[test]
fn largest_arguments() {
    let mut model = new_empty_model();
    model._set("A1", "=FACT(170)");
    model._set("A2", "=FACT(171)");
    model._set("A3", "=FACTDOUBLE(300)");
    model._set("A4", "=FACTDOUBLE(299)");
    model._set("A5", "=FACTDOUBLE(301)");
    model._set("A6", "=FACT(-1)");
    model._set("A7", "=FACTDOUBLE(-2)");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"7.25742E+306");
    assert_eq!(model._get_text("A2"), *"#NUM!");
    assert_eq!(model._get_text("A3"), *"8.15441E+307");
    assert_eq!(model._get_text("A4"), *"3.75327E+306");
    assert_eq!(model._get_text("A5"), *"#NUM!");
    assert_eq!(model._get_text("A6"), *"#NUM!");
    assert_eq!(model._get_text("A7"), *"#NUM!");
}

// These used to loop once per unit of the argument
#[test]
fn huge_arguments_return_at_once() {
    let mut model = new_empty_model();
    model._set("A1", "=FACT(1E+15)");
    model._set("A2", "=FACTDOUBLE(1E+15)");
    model._set("A3", "=FACT(1E+300)");
    model._set("A4", "=FACTDOUBLE(1E+300)");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"#NUM!");
    assert_eq!(model._get_text("A2"), *"#NUM!");
    assert_eq!(model._get_text("A3"), *"#NUM!");
    assert_eq!(model._get_text("A4"), *"#NUM!");
}
