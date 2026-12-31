#![allow(clippy::unwrap_used)]

use crate::{test::util::new_empty_model, Model};

#[test]
fn simple_example() {
    let mut model = new_empty_model();

    model._set("A1", "220");
    model._set("B1", "=A1*10%");
    model._set("C1", "=SIN(A1)%");

    model.evaluate();

    assert_eq!(model._get_formula("B1"), *"=A1*10%");
    assert_eq!(model._get_text("B1"), *"22");
    assert_eq!(model._get_formula("C1"), *"=SIN(A1)%");
    assert_eq!(model._get_text("C1"), *"0.000883987");
}

#[test]
fn a_percentage_of_a_currency_keeps_the_symbol() {
    let mut model = Model::new_empty("model", "en", "UTC", "en").unwrap();
    for (row, (format, text)) in (1..).zip([
        ("[$kr-41D] #,##0", "kr300.00"),
        ("[$$-409]#,##0", "$300.00"),
        ("[$-409]#,##0", "300"),
    ]) {
        model._set(&format!("A{row}"), "1200");
        let mut style = model.get_style_for_cell(0, row, 1).unwrap();
        style.num_fmt = format.to_string();
        model.set_cell_style(0, row, 1, &style).unwrap();
        model._set(&format!("B{row}"), "25%");
        model._set(&format!("C{row}"), &format!("=A{row}*B{row}"));
        model.evaluate();
        assert_eq!(model._get_text(&format!("C{row}")), text, "{format}");
    }
}
