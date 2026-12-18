#![allow(clippy::unwrap_used)]

use crate::test::util::new_empty_model;

// Every formula is set twice: the first asks for the criteria index of its
// range, the second builds it and answers from it. Both must agree with Excel.

fn model_with_values() -> crate::model::Model<'static> {
    let mut model = new_empty_model();
    model._set("A1", "5");
    model._set("A2", "=\"5\"");
    model._set("A3", "7");
    model._set("A4", "abc");
    model._set("A5", "ABC");
    model._set("A6", "TRUE");
    model._set("A7", "1");
    model._set("A8", "0");
    for (row, value) in (1..=8).zip([10, 20, 30, 40, 50, 60, 70, 80]) {
        model._set(&format!("C{row}"), &value.to_string());
    }
    model
}

fn set_twice(model: &mut crate::model::Model<'static>, row: i32, formula: &str) {
    model._set(&format!("E{row}"), formula);
    model._set(&format!("F{row}"), formula);
}

fn both(model: &crate::model::Model<'static>, row: i32) -> (String, String) {
    (
        model._get_text(&format!("E{row}")),
        model._get_text(&format!("F{row}")),
    )
}

#[test]
fn countif_with_an_exact_criterion() {
    let mut model = model_with_values();
    set_twice(&mut model, 1, "=COUNTIF(A1:A8,5)");
    set_twice(&mut model, 2, "=COUNTIF(A1:A8,\"5\")");
    set_twice(&mut model, 3, "=COUNTIF(A1:A8,\"abc\")");
    set_twice(&mut model, 4, "=COUNTIF(A1:A8,TRUE)");
    set_twice(&mut model, 5, "=COUNTIF(A1:A8,7)");
    set_twice(&mut model, 6, "=COUNTIF(A1:A8,1)");
    set_twice(&mut model, 7, "=COUNTIF(A:A,\"abc\")");
    set_twice(&mut model, 8, "=COUNTIF(A1:A8,\"xyz\")");
    // An empty criterion counts the cells holding 0.
    set_twice(&mut model, 9, "=COUNTIF(A1:A8,H1)");
    model.evaluate();

    let expected = ["2", "2", "2", "1", "1", "1", "2", "0", "1"];
    for (row, value) in (1..=9).zip(expected) {
        assert_eq!(
            both(&model, row),
            (value.to_string(), value.to_string()),
            "row {row}"
        );
    }
}

#[test]
fn sumif_and_the_ifs_functions_with_an_exact_criterion() {
    let mut model = model_with_values();
    set_twice(&mut model, 1, "=SUMIF(A1:A8,\"abc\",C1:C8)");
    set_twice(&mut model, 2, "=SUMIF(A1:A8,5,C1:C8)");
    set_twice(&mut model, 3, "=SUMIF(A:A,\"abc\",C:C)");
    set_twice(&mut model, 4, "=SUMIFS(C1:C8,A1:A8,\"abc\",C1:C8,\">45\")");
    set_twice(&mut model, 5, "=AVERAGEIF(A1:A8,\"abc\",C1:C8)");
    set_twice(&mut model, 6, "=MAXIFS(C1:C8,A1:A8,\"abc\")");
    set_twice(&mut model, 7, "=COUNTIFS(A1:A8,\"abc\",C1:C8,\">45\")");
    set_twice(&mut model, 8, "=SUMIF(A1:A8,H1,C1:C8)");
    model.evaluate();

    let expected = ["90", "30", "90", "50", "45", "50", "1", "80"];
    for (row, value) in (1..=8).zip(expected) {
        assert_eq!(
            both(&model, row),
            (value.to_string(), value.to_string()),
            "row {row}"
        );
    }
}

#[test]
fn the_index_follows_an_edit() {
    let mut model = model_with_values();
    set_twice(&mut model, 1, "=COUNTIF(A1:A8,\"abc\")");
    set_twice(&mut model, 2, "=SUMIF(A1:A8,\"abc\",C1:C8)");
    model.evaluate();
    assert_eq!(both(&model, 1), ("2".to_string(), "2".to_string()));

    model._set("A1", "Abc");
    model.evaluate();
    assert_eq!(both(&model, 1), ("3".to_string(), "3".to_string()));
    assert_eq!(both(&model, 2), ("100".to_string(), "100".to_string()));
}
