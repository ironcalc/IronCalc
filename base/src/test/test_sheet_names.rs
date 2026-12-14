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

// A reference to a sheet that does not exist points to no sheet: renaming a
// sheet must not change it, or a #REF! would silently read other data.
#[test]
fn rename_sheet_keeps_broken_ranges_after_delete() {
    let mut model = new_empty_model();
    model.new_sheet(); // Sheet2
    model.new_sheet(); // Sheet3
    model._set("Sheet2!A1", "5");
    model._set("Sheet3!A1", "100");
    model._set("Sheet3!B2", "200");
    model._set("A1", "=SUM(Sheet2!A1:B2)");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "5");

    model.delete_sheet(1).unwrap();
    model.evaluate();
    assert_eq!(model._get_formula("A1"), "=SUM(Sheet2!A1:B2)");
    assert_eq!(model._get_text("A1"), "#REF!");

    model.rename_sheet("Sheet3", "Budget").unwrap();
    model.evaluate();
    assert_eq!(model._get_formula("A1"), "=SUM(Sheet2!A1:B2)");
    assert_eq!(model._get_text("A1"), "#REF!");
}

#[test]
fn rename_sheet_keeps_broken_references() {
    let mut model = new_empty_model();
    model.new_sheet(); // Sheet2
    model._set("Sheet2!A1", "1");
    model._set("A1", "=Gone!A1");
    model._set("A2", "=SUM(Gone!A1:B2)");
    model._set("A3", "=SUM(Gone!A1:B2, Sheet2!A1:B2)");
    model._set("A4", "=SUM((Gone!A1:B2,Sheet2!A1))");
    model.evaluate();

    model.rename_sheet("Sheet2", "Data").unwrap();
    model.evaluate();
    assert_eq!(model._get_formula("A1"), "=Gone!A1");
    assert_eq!(model._get_formula("A2"), "=SUM(Gone!A1:B2)");
    // The valid reference next to it is still renamed
    assert_eq!(model._get_formula("A3"), "=SUM(Gone!A1:B2,Data!A1:B2)");
    assert_eq!(model._get_formula("A4"), "=SUM((Gone!A1:B2,Data!A1))");
    for cell in ["A1", "A2", "A3", "A4"] {
        assert_eq!(model._get_text(cell), "#REF!", "{cell}");
    }
}
