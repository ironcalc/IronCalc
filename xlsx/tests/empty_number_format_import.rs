#![allow(clippy::unwrap_used)]
#![allow(clippy::panic)]

use std::io::{Cursor, Read, Write};

use ironcalc::import::load_from_xlsx_bytes_cached;
use ironcalc_base::number_format::get_num_fmt;
use ironcalc_base::Model;

// Some writers redefine the built-in number format 0 (General) with an empty
// format code: <numFmt numFmtId="0" formatCode=""/>. The importer kept the
// empty code, and every number in a cell with that format showed #VALUE!.

/// tests/example.xlsx with `num_fmts` added as the first child of the stylesheet.
fn example_with_num_fmts(num_fmts: &str) -> Vec<u8> {
    let bytes = std::fs::read("tests/example.xlsx").unwrap();
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    let mut out = Vec::new();
    {
        let mut writer = zip::ZipWriter::new(Cursor::new(&mut out));
        for index in 0..archive.len() {
            let mut file = archive.by_index(index).unwrap();
            let name = file.name().unwrap().into_owned();
            let mut data = Vec::new();
            file.read_to_end(&mut data).unwrap();
            if name == "xl/styles.xml" {
                let mut text = String::from_utf8(data).unwrap();
                assert!(!text.contains("<numFmts"));
                let fonts = text.find("<fonts ").unwrap();
                text.insert_str(fonts, num_fmts);
                data = text.into_bytes();
            }
            writer
                .start_file(name, zip::write::SimpleFileOptions::default())
                .unwrap();
            writer.write_all(&data).unwrap();
        }
        writer.finish().unwrap();
    }
    out
}

fn load(bytes: &[u8]) -> Model<'static> {
    let workbook = load_from_xlsx_bytes_cached(bytes, "example", "en", "UTC").unwrap();
    Model::from_workbook(workbook, "en").unwrap()
}

#[test]
fn empty_format_code_is_general() {
    let mut model = load(&example_with_num_fmts(
        r#"<numFmts count="2"><numFmt numFmtId="0" formatCode=""/><numFmt numFmtId="164" formatCode=""/></numFmts>"#,
    ));
    let num_fmts = &model.workbook.styles.num_fmts;
    assert!(num_fmts
        .iter()
        .all(|num_fmt| !num_fmt.format_code.is_empty()));
    assert_eq!(get_num_fmt(0, num_fmts), "general");
    assert_eq!(get_num_fmt(164, num_fmts), "general");

    // A cell with the default style (number format 0) shows its number
    model
        .set_user_input(0, 100, 30, "61.1".to_string())
        .unwrap();
    model.evaluate();
    assert_eq!(model.get_formatted_cell_value(0, 100, 30).unwrap(), "61.1");
    assert_eq!(
        model.get_style_for_cell(0, 100, 30).unwrap().num_fmt,
        "general"
    );
}

#[test]
fn format_codes_that_are_not_empty_are_kept() {
    let model = load(&example_with_num_fmts(
        r#"<numFmts count="2"><numFmt numFmtId="0" formatCode=""/><numFmt numFmtId="164" formatCode="0.0%"/></numFmts>"#,
    ));
    let num_fmts = &model.workbook.styles.num_fmts;
    assert_eq!(num_fmts.len(), 1);
    assert_eq!(get_num_fmt(164, num_fmts), "0.0%");
}
