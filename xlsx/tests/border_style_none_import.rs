#![allow(clippy::unwrap_used)]
#![allow(clippy::panic)]

use std::io::{Cursor, Read, Write};

use ironcalc::import::load_from_xlsx_bytes_cached;
use ironcalc_base::types::BorderStyle;
use ironcalc_base::Model;

// A border side may have the style "none", often with a color:
// <left style="none"><color rgb="FF000000"/></left>. It means no line, like a
// side without a style. The importer read every style it did not know as
// thin, so these cells were drawn with a thin black line on every side.

/// tests/example.xlsx with its first border (the one of the default style)
/// replaced by `border`.
fn example_with_first_border(border: &str) -> Vec<u8> {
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
                let text = String::from_utf8(data).unwrap();
                let empty_border = "<border><left/><right/><top/><bottom/><diagonal/></border>";
                assert!(text.contains(empty_border));
                data = text.replacen(empty_border, border, 1).into_bytes();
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
fn border_style_none_has_no_line() {
    let model = load(&example_with_first_border(concat!(
        r#"<border>"#,
        r#"<left style="none"><color rgb="FF000000"/></left>"#,
        r#"<right style="none"><color rgb="FF000000"/></right>"#,
        r#"<top style="none"><color rgb="FF000000"/></top>"#,
        r#"<bottom style="thick"><color rgb="FFA2B8E1"/></bottom>"#,
        r#"<diagonal style="none"><color rgb="FF000000"/></diagonal>"#,
        r#"</border>"#,
    )));
    let border = &model.workbook.styles.borders[0];
    assert_eq!(border.left, None);
    assert_eq!(border.right, None);
    assert_eq!(border.top, None);
    assert_eq!(border.diagonal, None);
    assert_eq!(border.bottom.as_ref().unwrap().style, BorderStyle::Thick);

    // A cell with the default style only has the thick bottom border
    let style = model.get_style_for_cell(0, 100, 30).unwrap();
    assert_eq!(style.border.left, None);
    assert_eq!(style.border.top, None);
    assert_eq!(style.border.bottom.unwrap().style, BorderStyle::Thick);
}
