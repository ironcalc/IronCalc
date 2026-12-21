#![allow(clippy::unwrap_used)]

use crate::test::util::new_empty_model;

#[test]
fn arguments() {
    let mut model = new_empty_model();
    model._set("A1", "=COMBIN(5,2)");
    model._set("A2", "=COMBINA(5,2)");
    model._set("A3", "=COMBIN()");
    model._set("A4", "=COMBINA()");
    model._set("A5", "=COMBIN(2)");
    model._set("A6", "=COMBINA(2)");
    model._set("A7", "=COMBIN(1, 2, 3)");
    model._set("A8", "=COMBINA(1, 2, 3)");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"10");
    assert_eq!(model._get_text("A2"), *"15");
    assert_eq!(model._get_text("A3"), *"#ERROR!");
    assert_eq!(model._get_text("A4"), *"#ERROR!");
    assert_eq!(model._get_text("A5"), *"#ERROR!");
    assert_eq!(model._get_text("A6"), *"#ERROR!");
    assert_eq!(model._get_text("A7"), *"#ERROR!");
    assert_eq!(model._get_text("A8"), *"#ERROR!");
}

#[test]
fn values() {
    let mut model = new_empty_model();
    model._set("A1", "=COMBIN(0,0)");
    model._set("A2", "=COMBIN(10,10)");
    model._set("A3", "=COMBIN(52,5)");
    model._set("A4", "=COMBIN(49,6)");
    model._set("A5", "=COMBIN(5,6)");
    model._set("A6", "=COMBINA(0,0)");
    model._set("A7", "=COMBINA(0,1)");
    model._set("A8", "=COMBINA(10,3)");
    model._set("A9", "=COMBINA(4,0)");
    // Exact, where a product of quotients is not
    model._set("A10", "=COMBIN(60,30)=118264581564861424");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"1");
    assert_eq!(model._get_text("A2"), *"1");
    assert_eq!(model._get_text("A3"), *"2598960");
    assert_eq!(model._get_text("A4"), *"13983816");
    assert_eq!(model._get_text("A5"), *"#NUM!");
    assert_eq!(model._get_text("A6"), *"1");
    assert_eq!(model._get_text("A7"), *"#NUM!");
    assert_eq!(model._get_text("A8"), *"220");
    assert_eq!(model._get_text("A9"), *"1");
    assert_eq!(model._get_text("A10"), *"TRUE");
}

// These used to loop once per unit of the second argument
#[test]
fn huge_arguments_return_at_once() {
    let mut model = new_empty_model();
    model._set("A1", "=COMBIN(1E+15,5E+14)");
    model._set("A2", "=COMBIN(1E+15,1E+15-1)");
    model._set("A3", "=COMBIN(1E+15,1E+15)");
    model._set("A4", "=COMBINA(1E+15,1E+15)");
    model._set("A5", "=COMBINA(2,1E+15)");
    model._set("A6", "=COMBIN(1E+300,1E+299)");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"#NUM!");
    assert_eq!(model._get_text("A2"), *"1E+15");
    assert_eq!(model._get_text("A3"), *"1");
    assert_eq!(model._get_text("A4"), *"#NUM!");
    assert_eq!(model._get_text("A5"), *"1E+15");
    assert_eq!(model._get_text("A6"), *"#NUM!");
}
