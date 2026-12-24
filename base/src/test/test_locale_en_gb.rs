#![allow(clippy::unwrap_used)]

use crate::Model;

fn new_empty_model<'a>() -> Model<'a> {
    Model::new_empty("model", "en-GB", "UTC", "en").unwrap()
}

#[test]
fn currency_functions_show_pounds() {
    let mut model = new_empty_model();
    model._set("A1", "=NPV(10%,60,60)");
    model._set("A2", "=PMT(6%,25,100000)");
    model._set("A3", "=FV(5%,10,-100)");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"£104.13");
    assert_eq!(model._get_text("A2"), *"-£7,822.67");
    assert_eq!(model._get_text("A3"), *"£1,257.79");
}

#[test]
fn typed_pounds() {
    let mut model = new_empty_model();
    model._set("A1", "£1,234.50");
    model._set("A2", "-£5");
    // The currency carries over to a formula that uses the amount
    model._set("A3", "=A1*2");
    // and the ratio of two amounts is a plain number
    model._set("A4", "=A1/A1");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"£1,234.50");
    assert_eq!(model._get_text("A2"), *"-£5");
    assert_eq!(model._get_text("A3"), *"£2,469.00");
    assert_eq!(model._get_text("A4"), *"1");
}
