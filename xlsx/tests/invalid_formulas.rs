#![allow(clippy::unwrap_used)]

//! A formula that cannot be parsed is kept as it was typed, also when it would
//! be valid in R1C1, the format formulas are stored in.

use std::io::Cursor;

use ironcalc::export::save_xlsx_to_writer;
use ironcalc::import::load_from_xlsx_bytes;
use ironcalc_base::Model;

#[test]
fn invalid_formula_survives_a_round_trip() {
    let mut model = Model::new_empty("model", "en", "UTC", "en").unwrap();
    model.set_user_input(0, 1, 2, "42".to_string()).unwrap();
    model.set_user_input(0, 1, 1, "=R1C2".to_string()).unwrap();
    model.evaluate();

    let bytes = save_xlsx_to_writer(&model, Cursor::new(Vec::new()))
        .unwrap()
        .into_inner();
    let mut model = load_from_xlsx_bytes(&bytes, "model", "en", "UTC", "en").unwrap();
    model.evaluate();
    assert_eq!(
        model.get_formatted_cell_value(0, 1, 1),
        Ok("#ERROR!".to_string())
    );
    assert_eq!(
        model.get_localized_cell_content(0, 1, 1),
        Ok("=R1C2".to_string())
    );
}

#[test]
fn formula_with_too_many_arguments_loads() {
    let formulas = [
        "=LARGE(D1:D3,D1:D3,1)",
        "=RANK(D1:D3,D1:D3,0,1)",
        "=FVSCHEDULE(1,D1:D3,1)",
        "=DSUM(D1:D3,1,D1:D3,1)",
        "=SUMXMY2(D1:D3,D1:D3,D1:D3)",
        "=FREQUENCY(D1:D3,D1:D3,1)",
    ];
    let mut model = Model::new_empty("model", "en", "UTC", "en").unwrap();
    for (row, formula) in (1..).zip(formulas) {
        model
            .set_user_input(0, row, 1, formula.to_string())
            .unwrap();
    }
    model.evaluate();

    let bytes = save_xlsx_to_writer(&model, Cursor::new(Vec::new()))
        .unwrap()
        .into_inner();
    let mut model = load_from_xlsx_bytes(&bytes, "model", "en", "UTC", "en").unwrap();
    model.evaluate();
    for (row, formula) in (1..).zip(formulas) {
        assert_eq!(
            model.get_formatted_cell_value(0, row, 1),
            Ok("#ERROR!".to_string()),
            "{formula}"
        );
        assert_eq!(
            model.get_localized_cell_content(0, row, 1),
            Ok(formula.to_string())
        );
    }
}
