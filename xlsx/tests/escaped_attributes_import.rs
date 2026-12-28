#![allow(clippy::unwrap_used)]

//! Excel writes a line break in an attribute as `_x000a_`, as it does with
//! control characters in the text of a cell.

use std::io::{Cursor, Read, Write};

use ironcalc::export::save_xlsx_to_writer;
use ironcalc::import::load_from_xlsx_bytes;
use ironcalc_base::{types::Link, Model};

fn save(model: &Model) -> Vec<u8> {
    save_xlsx_to_writer(model, Cursor::new(Vec::new()))
        .unwrap()
        .into_inner()
}

fn load(bytes: &[u8]) -> Model<'static> {
    load_from_xlsx_bytes(bytes, "book", "en", "UTC", "en").unwrap()
}

/// An empty workbook with a named style, a defined name and a link
fn workbook_with_escapes() -> Vec<u8> {
    let bytes = save(&Model::new_empty("book", "en", "UTC", "en").unwrap());
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for index in 0..archive.len() {
        let mut file = archive.by_index(index).unwrap();
        let name = file.name().unwrap().to_string();
        let mut xml = String::new();
        file.read_to_string(&mut xml).unwrap();
        let xml = match name.as_str() {
            "xl/styles.xml" => xml.replace(
                "</cellStyles>",
                r#"<cellStyle xfId="0" name="My_x000d__x000a_style"/></cellStyles>"#,
            ),
            "xl/workbook.xml" => xml.replace(
                "</workbook>",
                r#"<definedNames><definedName name="rate" comment="one_x000a_two">Sheet1!$B$3</definedName></definedNames></workbook>"#,
            ),
            "xl/worksheets/sheet1.xml" => xml.replace(
                "</sheetData>",
                r#"</sheetData><hyperlinks><hyperlink ref="D1" location="Sheet1!A1" tooltip="Open_x000a_it"/></hyperlinks>"#,
            ),
            _ => xml,
        };
        writer
            .start_file(name, zip::write::SimpleFileOptions::default())
            .unwrap();
        writer.write_all(xml.as_bytes()).unwrap();
    }
    writer.finish().unwrap().into_inner()
}

#[test]
fn escaped_attributes_are_decoded() {
    let mut model = load(&workbook_with_escapes());
    // As read from the file, and after a round trip
    for _ in 0..2 {
        let styles = &model.workbook.styles.cell_styles;
        assert_eq!(styles.last().unwrap().name, "My\r\nstyle");
        assert_eq!(model.workbook.defined_names[0].comment, "one\ntwo");
        assert_eq!(
            model.get_cell_link(0, 1, 4).unwrap(),
            Some(Link::Internal {
                location: "Sheet1!A1".to_string(),
                tooltip: Some("Open\nit".to_string()),
            })
        );
        model = load(&save(&model));
    }
}
