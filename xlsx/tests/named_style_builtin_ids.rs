#![allow(clippy::unwrap_used)]

use ironcalc::export::save_to_xlsx;
use ironcalc::import::load_from_xlsx;
use ironcalc_base::types::StyleIncludes;
use ironcalc_base::Model;
use std::fs;

#[test]
// Custom styles stay custom and "Normal" stays built-in after a roundtrip.
fn test_builtin_ids_after_roundtrip() {
    let mut model = Model::new_empty("model", "en", "UTC", "en").unwrap();
    let mut style = model.get_style_for_cell(0, 1, 1).unwrap();
    style.font.b = true;
    model
        .create_named_style("My style", &style, StyleIncludes::default())
        .unwrap();

    let temp_file_name = "temp_file_test_builtin_ids_after_roundtrip.xlsx";
    save_to_xlsx(&model, temp_file_name).unwrap();
    let model = load_from_xlsx(temp_file_name, "en", "UTC", "en").unwrap();
    fs::remove_file(temp_file_name).unwrap();

    let cell_styles: Vec<_> = model
        .workbook
        .styles
        .cell_styles
        .iter()
        .map(|cs| (cs.name.to_lowercase(), cs.builtin_id))
        .collect();
    assert_eq!(
        cell_styles,
        vec![
            ("normal".to_string(), Some(0)),
            ("my style".to_string(), None)
        ]
    );
}
