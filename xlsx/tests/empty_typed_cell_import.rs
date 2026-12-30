#![allow(clippy::unwrap_used)]

use std::io::{Cursor, Read, Write};

use ironcalc::{
    export::save_xlsx_to_writer,
    import::{load_from_xlsx, load_from_xlsx_bytes_cached},
};
use ironcalc_base::{
    types::{Cell, Color},
    Model,
};

// openpyxl writes a cell that only has a style with a type and no value,
// <c r="B1" s="1" t="n"></c>. It was imported as the number 0 (issue #1692)

/// A workbook saved by IronCalc, with `cells` as the first row of its sheet.
/// Style 1 is bold.
fn load(cells: &str) -> Model<'static> {
    let mut model = Model::new_empty("model", "en", "UTC", "en").unwrap();
    let mut style = model.get_style_for_cell(0, 1, 1).unwrap();
    style.font.b = true;
    model.set_cell_style(0, 1, 1, &style).unwrap();
    let saved = save_xlsx_to_writer(&model, Cursor::new(Vec::new())).unwrap();

    let mut archive = zip::ZipArchive::new(saved).unwrap();
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for index in 0..archive.len() {
        let mut file = archive.by_index(index).unwrap();
        let name = file.name().unwrap().into_owned();
        let mut text = String::new();
        file.read_to_string(&mut text).unwrap();
        if name == "xl/worksheets/sheet1.xml" {
            let start = text.find("<sheetData>").unwrap() + "<sheetData>".len();
            let end = text.find("</sheetData>").unwrap();
            text.replace_range(start..end, &format!(r#"<row r="1">{cells}</row>"#));
        }
        writer
            .start_file(name, zip::write::SimpleFileOptions::default())
            .unwrap();
        writer.write_all(text.as_bytes()).unwrap();
    }
    let bytes = writer.finish().unwrap().into_inner();
    let workbook = load_from_xlsx_bytes_cached(&bytes, "model", "en", "UTC").unwrap();
    Model::from_workbook(workbook, "en").unwrap()
}

fn cell(model: &Model, column: i32) -> Cell {
    let worksheet = model.workbook.worksheet(0).unwrap();
    worksheet.cell(1, column).unwrap().into_owned()
}

#[test]
fn typed_cells_without_a_value_are_empty() {
    for t in ["n", "s", "b", "e", "str", "inlineStr"] {
        let mut model = load(&format!(
            r#"<c r="A1" t="inlineStr"><is><t>first string</t></is></c>
               <c r="B1" s="1" t="{t}"></c><c r="C1"><f>ISBLANK(B1)</f></c>"#
        ));
        model.evaluate();
        assert_eq!(cell(&model, 2), Cell::EmptyCell { s: 1 }, "{t}");
        assert!(model.get_style_for_cell(0, 1, 2).unwrap().font.b, "{t}");
        assert_eq!(model.get_formatted_cell_value(0, 1, 2).unwrap(), "", "{t}");
        assert_eq!(
            model.get_formatted_cell_value(0, 1, 3).unwrap(),
            "TRUE",
            "{t}"
        );
    }
}

#[test]
fn cells_with_a_value_a_text_or_a_formula_are_not_empty() {
    let mut model = load(
        r#"<c r="A1" s="1" t="n"><v>0</v></c>
           <c r="B1" t="inlineStr"><is><t>text</t></is></c>
           <c r="C1" t="str"><v></v></c>
           <c r="D1" t="n"><f>1+1</f></c>
           <c r="E1"><f>ISBLANK(C1)</f></c>"#,
    );
    model.evaluate();
    assert_eq!(cell(&model, 1), Cell::NumberCell { v: 0.0, s: 1 });
    assert_eq!(model.get_formatted_cell_value(0, 1, 2).unwrap(), "text");
    assert_eq!(model.get_formatted_cell_value(0, 1, 4).unwrap(), "2");
    assert_eq!(model.get_formatted_cell_value(0, 1, 5).unwrap(), "FALSE");
}

#[test]
fn cells_of_an_array_formula_keep_their_anchor() {
    for t in ["n", "b", "e", "str"] {
        let mut model = load(&format!(
            r#"<c r="A1"><f t="array" ref="A1:B1">{{1,2}}</f><v>1</v></c><c r="B1" t="{t}"/>"#
        ));
        assert!(
            matches!(cell(&model, 2), Cell::SpillCell { a: (1, 1), .. }),
            "{t}"
        );
        model.evaluate();
        assert_eq!(model.get_formatted_cell_value(0, 1, 2).unwrap(), "2", "{t}");
    }
}

// The file is created with openpyxl/empty_styled_cells.py
#[test]
fn openpyxl_cells_with_only_a_style_are_empty() {
    let mut model =
        load_from_xlsx("tests/openpyxl/empty_styled_cells.xlsx", "en", "UTC", "en").unwrap();
    model.evaluate();

    // B1:B3 have a style and no value
    for row in 1..=3 {
        let b = model.workbook.worksheet(0).unwrap().cell(row, 2).unwrap();
        assert!(matches!(*b, Cell::EmptyCell { .. }), "B{row}: {b:?}");
        assert_eq!(model.get_formatted_cell_value(0, row, 2).unwrap(), "");
    }
    assert!(model.get_style_for_cell(0, 1, 2).unwrap().font.b);
    assert_eq!(model.get_style_for_cell(0, 2, 2).unwrap().num_fmt, "0.0%");
    assert_eq!(
        model.get_style_for_cell(0, 3, 2).unwrap().fill.color,
        Color::Rgb("#FFFF00".to_string())
    );

    // B4 is a real 0
    assert_eq!(model.get_formatted_cell_value(0, 4, 2).unwrap(), "0.0%");

    // ISBLANK(B1), COUNT(B1:B4), COUNTA(B1:B4) and ISBLANK(B4)
    for (row, expected) in [(1, "TRUE"), (2, "1"), (3, "1"), (4, "FALSE")] {
        assert_eq!(
            model.get_formatted_cell_value(0, row, 3).unwrap(),
            expected,
            "C{row}"
        );
    }
}
