#![allow(clippy::unwrap_used)]

use ironcalc::export::save_to_xlsx;
use ironcalc::import::load_from_xlsx;
use ironcalc_base::types::{Color, StyleIncludes};
use ironcalc_base::Model;
use std::fs;

#[test]
// A cell formatted on top of a named style still follows it after a roundtrip.
fn test_formatted_cell_follows_named_style_after_roundtrip() {
    let mut model = Model::new_empty("model", "en", "UTC", "en").unwrap();
    let mut style = model.get_style_for_cell(0, 1, 1).unwrap();
    style.fill.color = Color::Rgb("#0000FF".to_string());
    model
        .create_named_style("My style", &style, StyleIncludes::default())
        .unwrap();
    model.set_cell_style_by_name(0, 1, 1, "My style").unwrap();
    let mut style = model.get_style_for_cell(0, 1, 1).unwrap();
    style.font.b = true;
    model.set_cell_style(0, 1, 1, &style).unwrap();

    let temp_file_name = "temp_file_test_formatted_cell_follows_named_style.xlsx";
    save_to_xlsx(&model, temp_file_name).unwrap();
    let mut model = load_from_xlsx(temp_file_name, "en", "UTC", "en").unwrap();
    fs::remove_file(temp_file_name).unwrap();

    let name = model.get_named_style_list()[1].clone();
    let mut style = model.get_named_style(&name).unwrap();
    assert_eq!(style.fill.color, Color::Rgb("#0000FF".to_string()));
    style.fill.color = Color::Rgb("#00FF00".to_string());
    model
        .update_named_style(&name, &name, &style, StyleIncludes::default())
        .unwrap();

    let style = model.get_style_for_cell(0, 1, 1).unwrap();
    assert_eq!(style.fill.color, Color::Rgb("#00FF00".to_string()));
    assert!(style.font.b);
}
