#![allow(clippy::unwrap_used)]
#![allow(clippy::panic)]

//! Cells of type `d` hold their value as ISO 8601 text (ECMA-376 Part 1,
//! 18.17.4 and 18.18.11). openpyxl writes them with `iso_dates` and SheetJS
//! with `cellDates`.

use std::io::{Cursor, Write};

use ironcalc::{export::save_xlsx_to_writer, import::load_from_xlsx_bytes_cached};
use ironcalc_base::{cell::CellValue, types::DateSystem, Model};

const MAIN: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const RELATIONSHIPS: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const PACKAGE: &str = "http://schemas.openxmlformats.org/package/2006/relationships";

/// A file with one sheet, whose first row is `cells`. `application` is the
/// program named in docProps/app.xml. Style 1 is the short date format.
fn load(workbook_pr: &str, application: &str, cells: &str) -> Model<'static> {
    let parts = [
        (
            "_rels/.rels",
            format!("<Relationships xmlns=\"{PACKAGE}\"><Relationship Id=\"rId1\" Type=\"{RELATIONSHIPS}/officeDocument\" Target=\"xl/workbook.xml\"/></Relationships>"),
        ),
        (
            "docProps/app.xml",
            format!("<Properties xmlns=\"http://schemas.openxmlformats.org/officeDocument/2006/extended-properties\"><Application>{application}</Application><AppVersion>1.0</AppVersion></Properties>"),
        ),
        (
            "docProps/core.xml",
            "<cp:coreProperties xmlns:cp=\"http://schemas.openxmlformats.org/package/2006/metadata/core-properties\"/>".to_string(),
        ),
        (
            "xl/workbook.xml",
            format!("<workbook xmlns=\"{MAIN}\" xmlns:r=\"{RELATIONSHIPS}\">{workbook_pr}<sheets><sheet name=\"Sheet1\" sheetId=\"1\" r:id=\"rId1\"/></sheets></workbook>"),
        ),
        (
            "xl/_rels/workbook.xml.rels",
            format!("<Relationships xmlns=\"{PACKAGE}\"><Relationship Id=\"rId1\" Type=\"{RELATIONSHIPS}/worksheet\" Target=\"worksheets/sheet1.xml\"/><Relationship Id=\"rId2\" Type=\"{RELATIONSHIPS}/styles\" Target=\"styles.xml\"/></Relationships>"),
        ),
        (
            "xl/styles.xml",
            format!("<styleSheet xmlns=\"{MAIN}\"><fonts count=\"1\"><font><sz val=\"11\"/><name val=\"Calibri\"/></font></fonts><fills count=\"1\"><fill><patternFill patternType=\"none\"/></fill></fills><borders count=\"1\"><border/></borders><cellStyleXfs count=\"1\"><xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\"/></cellStyleXfs><cellXfs count=\"2\"><xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\" xfId=\"0\"/><xf numFmtId=\"14\" fontId=\"0\" fillId=\"0\" borderId=\"0\" xfId=\"0\" applyNumberFormat=\"1\"/></cellXfs></styleSheet>"),
        ),
        (
            "xl/worksheets/sheet1.xml",
            format!("<worksheet xmlns=\"{MAIN}\"><sheetData><row r=\"1\">{cells}</row></sheetData></worksheet>"),
        ),
    ];
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, content) in parts {
        zip.start_file(name, zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(content.as_bytes()).unwrap();
    }
    let bytes = zip.finish().unwrap().into_inner();
    let workbook = load_from_xlsx_bytes_cached(&bytes, "model", "en", "UTC").unwrap();
    Model::from_workbook(workbook, "en").unwrap()
}

/// What the cell A1 holds when its `<v>` is `text`
fn read(workbook_pr: &str, application: &str, text: &str) -> CellValue {
    let cell = format!("<c r=\"A1\" s=\"1\" t=\"d\"><v>{text}</v></c>");
    load(workbook_pr, application, &cell)
        .get_cell_value_by_index(0, 1, 1)
        .unwrap()
}

fn assert_serial(value: CellValue, expected: f64, context: &str) {
    match value {
        CellValue::Number(n) => assert!((n - expected).abs() < 1e-9, "{context}: {n}"),
        other => panic!("{context}: {other:?}"),
    }
}

#[test]
fn iso_dates_are_serial_numbers() {
    let noon = 46332.5;
    for (text, serial) in [
        ("2026-11-06", 46332.0),
        ("2026-11-06T12:00", noon),
        ("2026-11-06T12:00:00", noon),
        ("2026-11-06T12:00:00.000", noon),
        // SheetJS writes Date.toISOString(). Excel ignores the Z
        ("2026-11-06T12:00:00.000Z", noon),
        ("2026-11-06T12:00:00.500", noon + 0.5 / 86400.0),
        ("2026-11-06T23:59:59", 46332.0 + 86399.0 / 86400.0),
        // A time alone is a fraction of a day
        ("12:00", 0.5),
        ("06:00:00", 0.25),
        ("18:00:00.000", 0.75),
        ("9999-12-31", 2958465.0),
        // Whitespace around the text is not part of it
        (" 2026-11-06\n", 46332.0),
    ] {
        assert_serial(read("", "Microsoft Excel", text), serial, text);
    }
}

#[test]
fn iso_dates_follow_the_date_system() {
    let excel = "Microsoft Excel";
    let date1904 = "<workbookPr date1904=\"1\"/>";
    // The two systems of 1900 disagree before 1900-03-01, and only Excel's has
    // a 29 February 1900
    assert_serial(read("", excel, "1900-01-01"), 1.0, "1900");
    assert_serial(read("", excel, "1900-02-29"), 60.0, "1900");
    assert_serial(read("", excel, "1900-03-01"), 61.0, "1900");
    let libreoffice = "LibreOffice/7.4";
    assert_serial(read("", libreoffice, "1900-01-01"), 2.0, "LibreOffice");
    assert_serial(read("", libreoffice, "1900-03-01"), 61.0, "LibreOffice");

    assert_serial(read(date1904, excel, "1904-01-01"), 0.0, "1904");
    assert_serial(
        read(date1904, excel, "2026-11-06T12:00:00"),
        44870.5,
        "1904",
    );
    // A time does not depend on the first day
    assert_serial(read(date1904, excel, "12:00:00"), 0.5, "1904");
}

#[test]
fn text_that_is_not_a_date_is_an_error() {
    for text in [
        "tomorrow",
        "2026-13-01",
        "2026-02-29",
        "2026-11-06T24:00:00",
        "2026-11-06T12:00:60",
        "2026-11-06T",
        "26-11-06",
        "2026-11-06T12:00:00.",
        // Excel does not open a file with an offset
        "2026-11-06T12:00:00+02:00",
        // Before the first day of the date system
        "1899-12-30",
        "2026-11-06é",
    ] {
        assert_eq!(
            read("", "Microsoft Excel", text),
            CellValue::String("#VALUE!".to_string()),
            "{text}"
        );
    }
}

#[test]
fn a_date_cell_without_a_value_is_empty() {
    for cell in [
        "<c r=\"A1\" s=\"1\" t=\"d\"/>",
        "<c r=\"A1\" s=\"1\" t=\"d\"><v></v></c>",
    ] {
        let model = load("", "Microsoft Excel", cell);
        assert_eq!(
            model.get_cell_value_by_index(0, 1, 1).unwrap(),
            CellValue::None,
            "{cell}"
        );
        assert_eq!(
            model.get_style_for_cell(0, 1, 1).unwrap().num_fmt,
            "mm-dd-yy"
        );
    }
}

#[test]
fn formulas_and_spilled_cells_keep_their_iso_dates() {
    let model = load(
        "",
        "Microsoft Excel",
        "<c r=\"A1\" s=\"1\" t=\"d\"><f>DATE(2026,11,6)</f><v>2026-11-06</v></c>\
         <c r=\"B1\" s=\"1\" t=\"d\"><f t=\"array\" ref=\"B1:C1\">A1+{0,1}</f><v>2026-11-06</v></c>\
         <c r=\"C1\" s=\"1\" t=\"d\"><v>2026-11-07</v></c>",
    );
    // These are the values of the file: the model is not evaluated
    for (column, serial) in [(1, 46332.0), (2, 46332.0), (3, 46333.0)] {
        let value = model.get_cell_value_by_index(0, 1, column).unwrap();
        assert_serial(value, serial, &format!("column {column}"));
    }
}

#[test]
fn iso_dates_survive_a_round_trip() {
    let mut model = load(
        "",
        "Microsoft Excel",
        "<c r=\"A1\" s=\"1\" t=\"d\"><v>2026-11-06T00:00:00.000Z</v></c>\
         <c r=\"B1\"><f>YEAR(A1)</f></c>",
    );
    assert_eq!(model.workbook.settings.date_system, DateSystem::Excel1900);
    model.evaluate();
    let writer = save_xlsx_to_writer(&model, Cursor::new(Vec::new())).unwrap();
    let workbook = load_from_xlsx_bytes_cached(&writer.into_inner(), "model", "en", "UTC").unwrap();
    let mut model = Model::from_workbook(workbook, "en").unwrap();
    model.evaluate();
    assert_eq!(model.get_formatted_cell_value(0, 1, 1).unwrap(), "11-06-26");
    assert_eq!(model.get_formatted_cell_value(0, 1, 2).unwrap(), "2026");
}
