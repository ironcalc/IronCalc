#![allow(clippy::unwrap_used)]

use std::io::{Cursor, Read, Write};

use ironcalc::export::save_xlsx_to_writer;
use ironcalc::import::load_from_xlsx_bytes;
use ironcalc_base::types::Color;
use ironcalc_base::Model;

// A rule with "No Format Set" in Excel has no `dxfId` in the file. The importer
// read it as `dxfId="0"`, so its cells got the first format of the workbook.

const RED: &str = "#9C0006";

fn save(model: &Model) -> Vec<u8> {
    save_xlsx_to_writer(model, Cursor::new(Vec::new()))
        .unwrap()
        .into_inner()
}

fn load(bytes: &[u8]) -> Model<'static> {
    load_from_xlsx_bytes(bytes, "model", "en", "UTC", "en").unwrap()
}

/// A1:A3 is -5, 50 and 200, with `rules` and one format, red text.
fn workbook_with_rules(rules: &str) -> Vec<u8> {
    let mut model = Model::new_empty("model", "en", "UTC", "en").unwrap();
    for (row, value) in [(1, "-5"), (2, "50"), (3, "200")] {
        model.set_user_input(0, row, 1, value.to_string()).unwrap();
    }

    let mut archive = zip::ZipArchive::new(Cursor::new(save(&model))).unwrap();
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for index in 0..archive.len() {
        let mut file = archive.by_index(index).unwrap();
        let name = file.name().unwrap().into_owned();
        let mut data = Vec::new();
        file.read_to_end(&mut data).unwrap();
        let (old, new) = match name.as_str() {
            "xl/styles.xml" => (
                r#"<dxfs count="0"/>"#,
                r#"<dxfs count="1"><dxf><font><color rgb="FF9C0006"/></font></dxf></dxfs>"#
                    .to_string(),
            ),
            "xl/worksheets/sheet1.xml" => ("</sheetData>", format!("</sheetData>{rules}")),
            _ => ("", String::new()),
        };
        if !old.is_empty() {
            let text = String::from_utf8(data).unwrap();
            assert!(text.contains(old), "{name}");
            data = text.replace(old, &new).into_bytes();
        }
        writer
            .start_file(name, zip::write::SimpleFileOptions::default())
            .unwrap();
        writer.write_all(&data).unwrap();
    }
    writer.finish().unwrap().into_inner()
}

/// The rows of A1:A3 with red text
fn red_rows(model: &Model) -> Vec<i32> {
    let red = Color::Rgb(RED.to_string());
    (1..=3)
        .filter(|row| {
            let style = model.get_extended_style_for_cell(0, *row, 1).unwrap().style;
            style.font.color == red
        })
        .collect()
}

#[test]
fn rule_without_format_does_not_format() {
    let model = load(&workbook_with_rules(
        r#"<conditionalFormatting sqref="A1:A3">
            <cfRule type="cellIs" priority="1" operator="greaterThan"><formula>100</formula></cfRule>
            <cfRule type="cellIs" dxfId="0" priority="2" operator="lessThan"><formula>0</formula></cfRule>
        </conditionalFormatting>"#,
    ));
    assert_eq!(red_rows(&model), [1]);
    // It is saved as a rule with an empty format
    assert_eq!(red_rows(&load(&save(&model))), [1]);
}

#[test]
fn rule_without_format_stops_the_rules_below() {
    // Everything above 0 is red, except above 100
    let model = load(&workbook_with_rules(
        r#"<conditionalFormatting sqref="A1:A3">
            <cfRule type="cellIs" priority="1" stopIfTrue="1" operator="greaterThan"><formula>100</formula></cfRule>
            <cfRule type="cellIs" dxfId="0" priority="2" operator="greaterThan"><formula>0</formula></cfRule>
        </conditionalFormatting>"#,
    ));
    assert_eq!(red_rows(&model), [2]);
    assert_eq!(red_rows(&load(&save(&model))), [2]);
}

#[test]
fn extension_rule_without_format_does_not_format() {
    // Rules that refer to another sheet are in the extension list
    let model = load(&workbook_with_rules(
        r#"<extLst><ext uri="{78C0D931-6437-407d-A8EE-F0AAD7539E65}" xmlns:x14="http://schemas.microsoft.com/office/spreadsheetml/2009/9/main"><x14:conditionalFormattings>
            <x14:conditionalFormatting xmlns:xm="http://schemas.microsoft.com/office/excel/2006/main">
                <x14:cfRule type="expression" priority="1" id="{00000001-0000-0000-0000-000000000000}"><xm:f>A1&gt;100</xm:f></x14:cfRule>
                <xm:sqref>A1:A3</xm:sqref>
            </x14:conditionalFormatting>
        </x14:conditionalFormattings></ext></extLst>"#,
    ));
    assert_eq!(model.workbook.worksheets[0].conditional_formatting.len(), 1);
    assert_eq!(red_rows(&model), [] as [i32; 0]);
}

#[test]
fn color_scale_adds_no_format() {
    let model = load(&workbook_with_rules(
        r#"<conditionalFormatting sqref="A1:A3">
            <cfRule type="colorScale" priority="1"><colorScale><cfvo type="min"/><cfvo type="max"/><color rgb="FFFFFFFF"/><color rgb="FF63BE7B"/></colorScale></cfRule>
        </conditionalFormatting>"#,
    ));
    assert_eq!(model.workbook.styles.dxfs.len(), 1);
}
