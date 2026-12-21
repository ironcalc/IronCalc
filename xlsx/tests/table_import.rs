#![allow(clippy::unwrap_used)]

//! In a table part, `displayName` is required and `name` is optional
//! (`CT_Table` in the ECMA-376 schema, sml.xsd). LibreOffice writes
//! tables with only `displayName`. Such a table loads under its display name,
//! and a table that has both keeps its `name`.

use std::io::{Cursor, Write};

use ironcalc::export::save_xlsx_to_writer;
use ironcalc::import::{load_from_xlsx_bytes, load_from_xlsx_bytes_cached};

const MAIN: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const RELS: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const TABLE_TYPE: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.table+xml";

/// A workbook with one sheet and two tables:
/// * A1:B4, `displayName="Table1"` and no `name`
/// * D1:E3, `name="Internal"` and `displayName="Shown"`
///
/// G1 holds `=SUM(Table1[Amount])`, with a stale cached value of 0.
fn xlsx() -> Vec<u8> {
    let parts = [
        (
            "[Content_Types].xml",
            format!(
                "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
                 <Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">\
                 <Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\
                 <Default Extension=\"xml\" ContentType=\"application/xml\"/>\
                 <Override PartName=\"/xl/workbook.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml\"/>\
                 <Override PartName=\"/xl/worksheets/sheet1.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml\"/>\
                 <Override PartName=\"/xl/tables/table1.xml\" ContentType=\"{TABLE_TYPE}\"/>\
                 <Override PartName=\"/xl/tables/table2.xml\" ContentType=\"{TABLE_TYPE}\"/>\
                 <Override PartName=\"/xl/styles.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml\"/>\
                 </Types>"
            ),
        ),
        (
            "_rels/.rels",
            "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
             <Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
             <Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"xl/workbook.xml\"/>\
             </Relationships>"
                .to_string(),
        ),
        (
            "xl/workbook.xml",
            format!(
                "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
                 <workbook xmlns=\"{MAIN}\" xmlns:r=\"{RELS}\">\
                 <sheets><sheet name=\"Data\" sheetId=\"1\" r:id=\"rId1\"/></sheets>\
                 </workbook>"
            ),
        ),
        (
            "xl/_rels/workbook.xml.rels",
            "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
             <Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
             <Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet\" Target=\"worksheets/sheet1.xml\"/>\
             <Relationship Id=\"rId2\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles\" Target=\"styles.xml\"/>\
             </Relationships>"
                .to_string(),
        ),
        (
            "xl/worksheets/sheet1.xml",
            format!(
                "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
                 <worksheet xmlns=\"{MAIN}\" xmlns:r=\"{RELS}\"><sheetData>\
                 <row r=\"1\">\
                 <c r=\"A1\" t=\"inlineStr\"><is><t>Item</t></is></c>\
                 <c r=\"B1\" t=\"inlineStr\"><is><t>Amount</t></is></c>\
                 <c r=\"D1\" t=\"inlineStr\"><is><t>Key</t></is></c>\
                 <c r=\"E1\" t=\"inlineStr\"><is><t>Value</t></is></c>\
                 <c r=\"G1\"><f>SUM(Table1[Amount])</f><v>0</v></c>\
                 </row>\
                 <row r=\"2\"><c r=\"A2\" t=\"inlineStr\"><is><t>a</t></is></c><c r=\"B2\"><v>10</v></c>\
                 <c r=\"D2\" t=\"inlineStr\"><is><t>x</t></is></c><c r=\"E2\"><v>1</v></c></row>\
                 <row r=\"3\"><c r=\"A3\" t=\"inlineStr\"><is><t>b</t></is></c><c r=\"B3\"><v>20</v></c>\
                 <c r=\"D3\" t=\"inlineStr\"><is><t>y</t></is></c><c r=\"E3\"><v>2</v></c></row>\
                 <row r=\"4\"><c r=\"A4\" t=\"inlineStr\"><is><t>c</t></is></c><c r=\"B4\"><v>30</v></c></row>\
                 </sheetData>\
                 <tableParts count=\"2\"><tablePart r:id=\"rId1\"/><tablePart r:id=\"rId2\"/></tableParts>\
                 </worksheet>"
            ),
        ),
        (
            "xl/worksheets/_rels/sheet1.xml.rels",
            "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
             <Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
             <Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/table\" Target=\"../tables/table1.xml\"/>\
             <Relationship Id=\"rId2\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/table\" Target=\"../tables/table2.xml\"/>\
             </Relationships>"
                .to_string(),
        ),
        (
            "xl/tables/table1.xml",
            format!(
                "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
                 <table xmlns=\"{MAIN}\" id=\"1\" displayName=\"Table1\" ref=\"A1:B4\">\
                 <autoFilter ref=\"A1:B4\"/>\
                 <tableColumns count=\"2\">\
                 <tableColumn id=\"1\" name=\"Item\"/><tableColumn id=\"2\" name=\"Amount\"/>\
                 </tableColumns>\
                 </table>"
            ),
        ),
        (
            "xl/tables/table2.xml",
            format!(
                "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
                 <table xmlns=\"{MAIN}\" id=\"2\" name=\"Internal\" displayName=\"Shown\" ref=\"D1:E3\">\
                 <autoFilter ref=\"D1:E3\"/>\
                 <tableColumns count=\"2\">\
                 <tableColumn id=\"1\" name=\"Key\"/><tableColumn id=\"2\" name=\"Value\"/>\
                 </tableColumns>\
                 </table>"
            ),
        ),
        (
            "xl/styles.xml",
            format!(
                "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
                 <styleSheet xmlns=\"{MAIN}\">\
                 <fonts count=\"1\"><font><sz val=\"11\"/><name val=\"Calibri\"/></font></fonts>\
                 <fills count=\"1\"><fill><patternFill patternType=\"none\"/></fill></fills>\
                 <borders count=\"1\"><border><left/><right/><top/><bottom/><diagonal/></border></borders>\
                 <cellStyleXfs count=\"1\"><xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\"/></cellStyleXfs>\
                 <cellXfs count=\"1\"><xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\" xfId=\"0\"/></cellXfs>\
                 </styleSheet>"
            ),
        ),
    ];
    let mut bytes = Cursor::new(Vec::new());
    {
        let mut zip = zip::ZipWriter::new(&mut bytes);
        let options = zip::write::SimpleFileOptions::default();
        for (name, content) in parts {
            zip.start_file(name, options).unwrap();
            zip.write_all(content.as_bytes()).unwrap();
        }
        zip.finish().unwrap();
    }
    bytes.into_inner()
}

#[test]
fn table_without_name_loads_under_its_display_name() {
    let workbook = load_from_xlsx_bytes_cached(&xlsx(), "tables", "en", "UTC").unwrap();
    let table = workbook.tables.get("Table1").unwrap();
    assert_eq!(table.name, "Table1");
    assert_eq!(table.display_name, "Table1");
    assert_eq!(table.reference, "A1:B4");
}

#[test]
fn table_with_name_and_display_name_keeps_both() {
    let workbook = load_from_xlsx_bytes_cached(&xlsx(), "tables", "en", "UTC").unwrap();
    let table = workbook.tables.get("Internal").unwrap();
    assert_eq!(table.name, "Internal");
    assert_eq!(table.display_name, "Shown");
}

#[test]
fn structured_reference_to_table_without_name_evaluates() {
    let mut model = load_from_xlsx_bytes(&xlsx(), "tables", "en", "UTC", "en").unwrap();
    // Structured references are read as the cells they stand for
    assert_eq!(
        model.get_cell_formula(0, 1, 7).unwrap(),
        Some("=SUM($B$2:$B$4)".to_string())
    );
    model.evaluate();
    assert_eq!(model.get_formatted_cell_value(0, 1, 7).unwrap(), "60");

    // Saving and loading again keeps the value
    let saved = save_xlsx_to_writer(&model, Cursor::new(Vec::new()))
        .unwrap()
        .into_inner();
    let mut model = load_from_xlsx_bytes(&saved, "tables", "en", "UTC", "en").unwrap();
    model.evaluate();
    assert_eq!(model.get_formatted_cell_value(0, 1, 7).unwrap(), "60");
}
