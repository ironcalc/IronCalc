#![allow(clippy::unwrap_used)]

use crate::test::util::new_empty_model;

#[test]
fn sheet_number_name() {
    let mut model = new_empty_model();
    model.new_sheet();
    model._set("A1", "7");
    model._set("A2", "=Sheet2!C3");
    model.evaluate();
    model.rename_sheet("Sheet2", "2024").unwrap();
    model.evaluate();
    assert_eq!(model.workbook.get_worksheet_names(), ["Sheet1", "2024"]);
    assert_eq!(model._get_text("A2"), "0");
}

#[test]
fn sheet_name_any_case() {
    let mut model = new_empty_model();
    model.new_sheet();
    model.add_sheet("My Data").unwrap();
    model._set("Sheet2!C3", "5");
    model._set("Sheet2!C4", "6");
    model._set("My Data!A1", "10");
    model._set("A1", "=sheet2!C3");
    model._set("A2", "=SUM(SHEET2!C3:C4)");
    model._set("A3", "='my data'!A1*2");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "5");
    assert_eq!(model._get_text("A2"), "11");
    assert_eq!(model._get_text("A3"), "20");
    // Written back as the sheet is called
    assert_eq!(model._get_formula("A1"), "=Sheet2!C3");
    assert_eq!(model._get_formula("A2"), "=SUM(Sheet2!C3:C4)");
    assert_eq!(model._get_formula("A3"), "='My Data'!A1*2");

    // And it follows the sheet when renamed
    model.rename_sheet("Sheet2", "Numbers").unwrap();
    model.evaluate();
    assert_eq!(model._get_formula("A1"), "=Numbers!C3");
    assert_eq!(model._get_text("A1"), "5");
}
