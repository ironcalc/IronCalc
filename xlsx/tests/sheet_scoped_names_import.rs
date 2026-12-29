#![allow(clippy::unwrap_used)]

use std::io::{Cursor, Read};

use ironcalc::base::{DefinedNameEntry, Model};
use ironcalc::export::save_xlsx_to_writer;
use ironcalc::import::load_from_xlsx_bytes;

fn defined_name(model: &Model, name: &str) -> DefinedNameEntry {
    model
        .get_defined_name_list()
        .into_iter()
        .find(|dn| dn.name == name)
        .unwrap()
}

// Issue #1699: a defined name whose formula uses a name local to a sheet,
// qualified with that sheet (`Sheet2!StartColumn`). The importer read
// `StartColumn` as the column of a reference and panicked with an overflow.
#[test]
fn defined_name_using_a_sheet_scoped_name() {
    let mut model = Model::new_empty("model", "en", "UTC", "en").unwrap();
    model.add_sheet("Sheet2").unwrap();
    model.set_user_input(0, 2, 1, "10".to_string()).unwrap();
    model.set_user_input(0, 2, 2, "20".to_string()).unwrap();
    model.set_user_input(0, 2, 3, "30".to_string()).unwrap();
    model.set_user_input(1, 1, 1, "3".to_string()).unwrap();
    model
        .new_defined_name(DefinedNameEntry::new("StartColumn", "Sheet2!$A$1").scope(1))
        .unwrap();
    model
        .new_defined_name(DefinedNameEntry::new(
            "StartPeriod",
            "INDEX(Sheet1!$2:$2,Sheet2!StartColumn)",
        ))
        .unwrap();
    model
        .set_user_input(0, 5, 1, "=StartPeriod".to_string())
        .unwrap();
    model
        .set_user_input(0, 6, 1, "=Sheet2!StartColumn".to_string())
        .unwrap();
    model.evaluate();
    assert_eq!(model.get_formatted_cell_value(0, 5, 1).unwrap(), "30");

    let bytes = save_xlsx_to_writer(&model, Cursor::new(Vec::new()))
        .unwrap()
        .into_inner();

    // The file holds the formula the importer used to panic on
    let mut archive = zip::ZipArchive::new(Cursor::new(&bytes)).unwrap();
    let mut workbook_xml = String::new();
    archive
        .by_name("xl/workbook.xml")
        .unwrap()
        .read_to_string(&mut workbook_xml)
        .unwrap();
    assert!(
        workbook_xml.contains("INDEX(Sheet1!$2:$2,Sheet2!StartColumn)"),
        "{workbook_xml}"
    );

    let mut imported = load_from_xlsx_bytes(&bytes, "model", "en", "UTC", "en").unwrap();

    // Both names keep their scope and their formula
    let start_column = defined_name(&imported, "StartColumn");
    assert_eq!(start_column.scope, Some(1));
    assert_eq!(start_column.formula, "Sheet2!$A$1");
    let start_period = defined_name(&imported, "StartPeriod");
    assert_eq!(start_period.scope, None);
    assert_eq!(
        start_period.formula,
        "INDEX(Sheet1!$2:$2,Sheet2!StartColumn)"
    );

    // And they resolve
    imported.evaluate();
    assert_eq!(imported.get_formatted_cell_value(0, 5, 1).unwrap(), "30");
    assert_eq!(imported.get_formatted_cell_value(0, 6, 1).unwrap(), "3");

    // They follow the inputs
    imported.set_user_input(1, 1, 1, "2".to_string()).unwrap();
    imported.evaluate();
    assert_eq!(imported.get_formatted_cell_value(0, 5, 1).unwrap(), "20");
}
