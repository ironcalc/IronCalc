#![allow(clippy::unwrap_used)]

use std::io::Cursor;

use ironcalc::base::Model;
use ironcalc::export::save_xlsx_to_writer;
use ironcalc::import::load_from_xlsx_bytes;

#[test]
fn a_currency_symbol_of_several_characters_is_kept() {
    // What Excel writes for Swedish kronor and for a date in US English
    let formats = [
        ("#,##0.00 [$kr-41D]", "1,234.50 kr"),
        ("[$CHF-de-CH] #,##0.00", "CHF 1,234.50"),
        ("[$-409]d-mmm-yy", "18-May-03"),
    ];
    let mut model = Model::new_empty("book", "en", "UTC", "en").unwrap();
    for (row, (format, _)) in (1..).zip(formats) {
        model
            .set_user_input(0, row, 1, "1234.5".to_string())
            .unwrap();
        let mut style = model.get_style_for_cell(0, row, 1).unwrap();
        style.num_fmt = format.to_string();
        model.set_cell_style(0, row, 1, &style).unwrap();
    }
    let file = save_xlsx_to_writer(&model, Cursor::new(Vec::new())).unwrap();
    let model = load_from_xlsx_bytes(&file.into_inner(), "book", "en", "UTC", "en").unwrap();
    for (row, (format, text)) in (1..).zip(formats) {
        let style = model.get_style_for_cell(0, row, 1).unwrap();
        assert_eq!(style.num_fmt, format);
        assert_eq!(model.get_formatted_cell_value(0, row, 1).unwrap(), text);
    }
}
