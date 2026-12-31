#![allow(clippy::unwrap_used)]

use std::io::Cursor;

use ironcalc::base::{DefinedNameEntry, Model};
use ironcalc::export::save_xlsx_to_writer;
use ironcalc::import::load_from_xlsx_bytes;

#[test]
fn names_that_start_with_a_non_ascii_letter_round_trip() {
    let mut model = Model::new_empty("model", "en", "UTC", "en").unwrap();
    model.set_user_input(0, 1, 1, "5".to_string()).unwrap();
    model
        .new_defined_name(DefinedNameEntry::new("ñu", "Sheet1!$A$1"))
        .unwrap();
    model.set_user_input(0, 1, 2, "=ñu*2".to_string()).unwrap();
    model
        .set_user_input(0, 1, 3, "=LET(ä, 2, ä*3)".to_string())
        .unwrap();
    model
        .set_user_input(0, 1, 4, "=привет".to_string())
        .unwrap();
    model.evaluate();

    let bytes = save_xlsx_to_writer(&model, Cursor::new(Vec::new()))
        .unwrap()
        .into_inner();
    let mut model = load_from_xlsx_bytes(&bytes, "model", "en", "UTC", "en").unwrap();
    model.evaluate();

    assert_eq!(model.get_defined_name_list()[0].name, "ñu");
    assert_eq!(model.get_formatted_cell_value(0, 1, 2).unwrap(), "10");
    assert_eq!(model.get_formatted_cell_value(0, 1, 3).unwrap(), "6");
    assert_eq!(model.get_formatted_cell_value(0, 1, 4).unwrap(), "#NAME?");
    assert_eq!(model.get_localized_cell_content(0, 1, 2).unwrap(), "=ñu*2");
}
