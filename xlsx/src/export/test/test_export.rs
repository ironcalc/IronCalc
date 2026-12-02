use ironcalc_base::{DefinedNameEntry, NamedFunctionEntry};
use std::fs;
use std::io::Read;

use ironcalc_base::types::{Color, NamedFunctionParameter, StyleIncludes};
use ironcalc_base::Model;

use crate::error::XlsxError;
use crate::export::save_to_icalc;
use crate::import::load_from_icalc;
use crate::{export::save_to_xlsx, import::load_from_xlsx};

pub fn new_empty_model<'a>() -> Model<'a> {
    Model::new_empty("model", "en", "UTC", "en").unwrap()
}

#[test]
fn test_values() {
    let mut model = new_empty_model();
    // numbers
    model
        .set_user_input(0, 1, 1, "123.456".to_string())
        .unwrap();
    // strings
    model
        .set_user_input(0, 2, 1, "Hello world!".to_string())
        .unwrap();
    model
        .set_user_input(0, 3, 1, "Hello world!".to_string())
        .unwrap();
    model
        .set_user_input(0, 4, 1, "你好世界！".to_string())
        .unwrap();
    // booleans
    model.set_user_input(0, 5, 1, "TRUE".to_string()).unwrap();
    model.set_user_input(0, 6, 1, "FALSE".to_string()).unwrap();
    // errors
    model
        .set_user_input(0, 7, 1, "#VALUE!".to_string())
        .unwrap();

    // noop
    model.evaluate();
    {
        let temp_file_name = "temp_file_test_values.xlsx";
        save_to_xlsx(&model, temp_file_name).unwrap();

        let model = load_from_xlsx(temp_file_name, "en", "UTC", "en").unwrap();
        assert_eq!(model.get_formatted_cell_value(0, 1, 1).unwrap(), "123.456");
        assert_eq!(
            model.get_formatted_cell_value(0, 2, 1).unwrap(),
            "Hello world!"
        );
        assert_eq!(
            model.get_formatted_cell_value(0, 3, 1).unwrap(),
            "Hello world!"
        );
        assert_eq!(
            model.get_formatted_cell_value(0, 4, 1).unwrap(),
            "你好世界！"
        );
        assert_eq!(model.get_formatted_cell_value(0, 5, 1).unwrap(), "TRUE");
        assert_eq!(model.get_formatted_cell_value(0, 6, 1).unwrap(), "FALSE");
        assert_eq!(model.get_formatted_cell_value(0, 7, 1).unwrap(), "#VALUE!");

        fs::remove_file(temp_file_name).unwrap();
    }
    {
        let temp_file_name = "temp_file_test_values.ic";
        save_to_icalc(&model, temp_file_name).unwrap();

        let model = load_from_icalc(temp_file_name, "en").unwrap();
        assert_eq!(model.get_formatted_cell_value(0, 1, 1).unwrap(), "123.456");
        assert_eq!(
            model.get_formatted_cell_value(0, 2, 1).unwrap(),
            "Hello world!"
        );
        assert_eq!(
            model.get_formatted_cell_value(0, 3, 1).unwrap(),
            "Hello world!"
        );
        assert_eq!(
            model.get_formatted_cell_value(0, 4, 1).unwrap(),
            "你好世界！"
        );
        assert_eq!(model.get_formatted_cell_value(0, 5, 1).unwrap(), "TRUE");
        assert_eq!(model.get_formatted_cell_value(0, 6, 1).unwrap(), "FALSE");
        assert_eq!(model.get_formatted_cell_value(0, 7, 1).unwrap(), "#VALUE!");

        fs::remove_file(temp_file_name).unwrap();
    }
}

#[test]
fn sheet_tab_colours() {
    let mut model = new_empty_model();
    model.add_sheet("Second").unwrap();
    model.add_sheet("Third").unwrap();
    model
        .set_sheet_color(0, &Color::Rgb("#1F4E78".to_string()))
        .unwrap();
    model.set_sheet_color(1, &Color::Theme(5, -0.25)).unwrap();
    model.evaluate();
    let temp_file_name = "temp_file_test_sheet_tab_colours.xlsx";
    save_to_xlsx(&model, temp_file_name).unwrap();
    let model = load_from_xlsx(temp_file_name, "en", "UTC", "en").unwrap();
    let colours: Vec<Color> = model
        .workbook
        .worksheets
        .iter()
        .map(|sheet| sheet.color.clone())
        .collect();
    assert_eq!(
        colours,
        vec![
            Color::Rgb("#1F4E78".to_string()),
            Color::Theme(5, -0.25),
            Color::None
        ]
    );
    fs::remove_file(temp_file_name).unwrap();
}

#[test]
fn frozen_rows() {
    let mut model = new_empty_model();
    model.set_frozen_rows(0, 23).unwrap();
    model.evaluate();
    let temp_file_name = "temp_file_test_frozen_rows.xlsx";
    save_to_xlsx(&model, temp_file_name).unwrap();
    let model = load_from_xlsx(temp_file_name, "en", "UTC", "en").unwrap();
    assert_eq!(model.get_frozen_rows_count(0).unwrap(), 23);
    fs::remove_file(temp_file_name).unwrap();
}

#[test]
fn frozen_columns() {
    let mut model = new_empty_model();
    model.set_frozen_columns(0, 42).unwrap();
    model.evaluate();
    let temp_file_name = "temp_file_test_frozen_columns.xlsx";
    save_to_xlsx(&model, temp_file_name).unwrap();
    let model = load_from_xlsx(temp_file_name, "en", "UTC", "en").unwrap();
    assert_eq!(model.get_frozen_columns_count(0).unwrap(), 42);
    fs::remove_file(temp_file_name).unwrap();
}

#[test]
fn frozen_rows_and_columns() {
    let mut model = new_empty_model();
    model.set_frozen_rows(0, 23).unwrap();
    model.set_frozen_columns(0, 42).unwrap();
    model.evaluate();
    let temp_file_name = "temp_file_test_frozen_rows_and_columns.xlsx";
    save_to_xlsx(&model, temp_file_name).unwrap();
    let model = load_from_xlsx(temp_file_name, "en", "UTC", "en").unwrap();
    assert_eq!(model.get_frozen_rows_count(0).unwrap(), 23);
    assert_eq!(model.get_frozen_columns_count(0).unwrap(), 42);
    fs::remove_file(temp_file_name).unwrap();
}

#[test]
fn test_formulas() {
    let mut model = new_empty_model();
    model.set_user_input(0, 1, 1, "5.5".to_string()).unwrap();
    model.set_user_input(0, 2, 1, "6.5".to_string()).unwrap();
    model.set_user_input(0, 3, 1, "7.5".to_string()).unwrap();

    model.set_user_input(0, 1, 2, "=A1*2".to_string()).unwrap();
    model.set_user_input(0, 2, 2, "=A2*2".to_string()).unwrap();
    model.set_user_input(0, 3, 2, "=A3*2".to_string()).unwrap();
    model
        .set_user_input(0, 4, 2, "=SUM(A1:B3)".to_string())
        .unwrap();

    model.evaluate();
    let temp_file_name = "temp_file_test_formulas.xlsx";
    save_to_xlsx(&model, temp_file_name).unwrap();

    let model = load_from_xlsx(temp_file_name, "en", "UTC", "en").unwrap();
    assert_eq!(model.get_formatted_cell_value(0, 1, 2).unwrap(), "11");
    assert_eq!(model.get_formatted_cell_value(0, 2, 2).unwrap(), "13");
    assert_eq!(model.get_formatted_cell_value(0, 3, 2).unwrap(), "15");
    assert_eq!(model.get_formatted_cell_value(0, 4, 2).unwrap(), "58.5");
    fs::remove_file(temp_file_name).unwrap();
}

#[test]
fn test_array_formulas_keep_implicit_intersection() {
    // The `@` of an array formula is not put back when the file is read, so it
    // has to be written. Without it `@A1:A3` in row 2 would be all of A1:A3.
    let mut model = new_empty_model();
    model.set_user_input(0, 1, 1, "1".to_string()).unwrap();
    model.set_user_input(0, 2, 1, "2".to_string()).unwrap();
    model.set_user_input(0, 3, 1, "3".to_string()).unwrap();
    // A CSE formula in C2 and one in D2:D3
    model
        .set_user_array_formula(0, 2, 3, 1, 1, "=POWER(@A1:A3, 3)")
        .unwrap();
    model
        .set_user_array_formula(0, 2, 4, 1, 2, "=SIN(@A1:A3)+A1:A2")
        .unwrap();
    model.evaluate();
    assert_eq!(model.get_formatted_cell_value(0, 2, 3).unwrap(), "8");

    let temp_file_name = "temp_file_test_array_formulas_intersection.xlsx";
    save_to_xlsx(&model, temp_file_name).unwrap();

    let mut model = load_from_xlsx(temp_file_name, "en", "UTC", "en").unwrap();
    fs::remove_file(temp_file_name).unwrap();
    assert_eq!(
        model.get_cell_formula(0, 2, 3).unwrap(),
        Some("=POWER(@A1:A3,3)".to_string())
    );
    assert_eq!(
        model.get_cell_formula(0, 2, 4).unwrap(),
        Some("=SIN(@A1:A3)+A1:A2".to_string())
    );
    model.evaluate();
    assert_eq!(model.get_formatted_cell_value(0, 2, 3).unwrap(), "8");
    // sin(2) + 1 and sin(2) + 2
    assert_eq!(
        model.get_formatted_cell_value(0, 2, 4).unwrap(),
        "1.909297427"
    );
    assert_eq!(
        model.get_formatted_cell_value(0, 3, 4).unwrap(),
        "2.909297427"
    );
}

#[test]
fn test_sheets() {
    let mut model = new_empty_model();
    model.add_sheet("With space").unwrap();
    // xml escaped
    model.add_sheet("Tango & Cash").unwrap();
    model.add_sheet("你好世界").unwrap();

    // noop
    model.evaluate();

    let temp_file_name = "temp_file_test_sheets.xlsx";
    save_to_xlsx(&model, temp_file_name).unwrap();

    let model = load_from_xlsx(temp_file_name, "en", "UTC", "en").unwrap();
    assert_eq!(
        model.workbook.get_worksheet_names(),
        vec!["Sheet1", "With space", "Tango & Cash", "你好世界"]
    );
    fs::remove_file(temp_file_name).unwrap();
}

#[test]
fn test_move_sheet_order_roundtrips() {
    let mut model = new_empty_model();
    model.add_sheet("Second").unwrap();
    model.add_sheet("Third").unwrap();
    // A cross-sheet reference so we can confirm it survives the reorder + save.
    model.set_user_input(1, 1, 1, "42".to_string()).unwrap(); // Second!A1
    model
        .set_user_input(0, 1, 1, "=Second!A1".to_string())
        .unwrap(); // Sheet1!A1

    // Reorder: Sheet1 goes to the end.
    model.move_sheet(0, 2).unwrap();
    assert_eq!(
        model.workbook.get_worksheet_names(),
        vec!["Second", "Third", "Sheet1"]
    );

    let temp_file_name = "temp_file_test_move_sheet_order.xlsx";
    save_to_xlsx(&model, temp_file_name).unwrap();

    let model = load_from_xlsx(temp_file_name, "en", "UTC", "en").unwrap();
    // The saved order is preserved on reload.
    assert_eq!(
        model.workbook.get_worksheet_names(),
        vec!["Second", "Third", "Sheet1"]
    );
    // Sheet1 (now index 2) still resolves its reference to Second by name.
    assert_eq!(model.get_formatted_cell_value(2, 1, 1).unwrap(), "42");
    fs::remove_file(temp_file_name).unwrap();
}

#[test]
fn test_named_styles() {
    let mut model = new_empty_model();
    model.set_user_input(0, 1, 1, "5.5".to_string()).unwrap();
    let mut style = model.get_style_for_cell(0, 1, 1).unwrap();
    style.font.b = true;
    style.font.i = true;
    let e = model.workbook.styles.create_named_style(
        "bold & italics",
        &style,
        StyleIncludes::default(),
    );
    assert!(e.is_ok());
    assert!(model
        .set_cell_style_by_name(0, 1, 1, "bold & italics")
        .is_ok());

    // noop
    model.evaluate();

    let temp_file_name = "temp_file_test_named_styles.xlsx";
    save_to_xlsx(&model, temp_file_name).unwrap();

    let mut model = load_from_xlsx(temp_file_name, "en", "UTC", "en").unwrap();
    assert!(model
        .workbook
        .styles
        .get_style_index_by_name("bold & italics")
        .is_ok());
    // After the roundtrip the style record must still include every formatting
    // category (in cellStyleXfs absent apply* attributes mean "included";
    // exporting applyX="0" would make Excel treat the style as empty).
    let cell_style = model
        .workbook
        .styles
        .cell_styles
        .iter()
        .find(|cs| cs.name == "bold & italics")
        .unwrap();
    let record = &model.workbook.styles.cell_style_xfs[cell_style.xf_id as usize];
    assert!(record.apply_number_format);
    assert!(record.apply_font);
    assert!(record.apply_fill);
    assert!(record.apply_border);
    assert!(record.apply_alignment);
    assert!(record.apply_protection);

    // The cell is still linked to the named style: updating it restyles the cell
    let mut style = model.get_named_style("bold & italics").unwrap();
    assert!(style.font.b);
    style.font.u = true;
    model
        .update_named_style(
            "bold & italics",
            "bold & italics",
            &style,
            StyleIncludes::default(),
        )
        .unwrap();
    assert!(model.get_style_for_cell(0, 1, 1).unwrap().font.u);
    fs::remove_file(temp_file_name).unwrap();
}

#[test]
fn test_existing_file() {
    let file_name = "existing_file.xlsx";
    fs::File::create(file_name).unwrap();

    assert_eq!(
        save_to_xlsx(&new_empty_model(), file_name),
        Err(XlsxError::IO(
            "file existing_file.xlsx already exists".to_string()
        )),
    );

    fs::remove_file(file_name).unwrap();
}

#[test]
fn test_defined_name_lambda_exports_excel_prefixes() {
    let mut model = new_empty_model();
    model
        .new_defined_name(DefinedNameEntry::new("cal_year", "Sheet1!$A$1"))
        .unwrap();
    model
        .new_defined_name(DefinedNameEntry::new(
            "month_start",
            "LAMBDA(mo,LET(anchor,DATE(cal_year,mo,1),anchor+1))",
        ))
        .unwrap();
    model.set_user_input(0, 1, 1, "2024".to_string()).unwrap();
    model
        .set_user_input(0, 2, 1, "=month_start(3)".to_string())
        .unwrap();
    // reference value computed without defined names
    model
        .set_user_input(0, 3, 1, "=DATE(2024,3,1)+1".to_string())
        .unwrap();
    model.evaluate();
    let expected_value = model.get_cell_value_by_index(0, 3, 1).unwrap();
    assert_eq!(
        model.get_cell_value_by_index(0, 2, 1).unwrap(),
        expected_value
    );

    let temp_file_name = "temp_file_test_defined_name_lambda.xlsx";
    save_to_xlsx(&model, temp_file_name).unwrap();

    // The workbook part must store the formula in Excel's form: future
    // functions prefixed with `_xlfn.` and lambda/let variables with `_xlpm.`.
    let file = fs::File::open(temp_file_name).unwrap();
    let mut archive = zip::ZipArchive::new(file).unwrap();
    let mut workbook_xml = String::new();
    std::io::Read::read_to_string(
        &mut archive.by_name("xl/workbook.xml").unwrap(),
        &mut workbook_xml,
    )
    .unwrap();
    drop(archive);
    assert!(
        workbook_xml.contains(
            "_xlfn.LAMBDA(_xlpm.mo,_xlfn.LET(_xlpm.anchor,DATE(cal_year,_xlpm.mo,1),_xlpm.anchor+1))"
        ),
        "workbook.xml does not contain the Excel form of the defined name: {workbook_xml}"
    );
    // The plain range name is stored untouched.
    assert!(workbook_xml.contains("<definedName name=\"cal_year\">Sheet1!$A$1</definedName>"));

    // And the file round-trips: the lambda still evaluates and comes back as
    // a named function, its body without the prefixes.
    let model = load_from_xlsx(temp_file_name, "en", "UTC", "en").unwrap();
    assert_eq!(
        model.get_cell_value_by_index(0, 2, 1).unwrap(),
        expected_value
    );
    let defined_names = model.get_defined_name_list();
    assert_eq!(defined_names.len(), 1);
    assert_eq!(defined_names[0].name, "cal_year");
    let functions = model.get_named_function_list();
    assert_eq!(functions.len(), 1);
    assert_eq!(functions[0].name, "month_start");
    assert_eq!(functions[0].parameters.len(), 1);
    assert_eq!(functions[0].parameters[0].name, "mo");
    assert_eq!(
        functions[0].formula,
        "LET(anchor,DATE(cal_year,mo,1),anchor+1)"
    );
    fs::remove_file(temp_file_name).unwrap();
}

#[test]
fn test_hidden_named_function_round_trips() {
    let mut model = new_empty_model();
    model
        .new_named_function(
            NamedFunctionEntry::new("twice", "2*x")
                .parameters(vec![NamedFunctionParameter::new("x")])
                .hidden(true),
        )
        .unwrap();
    model
        .new_named_function(
            NamedFunctionEntry::new("thrice", "3*x")
                .parameters(vec![NamedFunctionParameter::new("x")]),
        )
        .unwrap();

    let temp_file_name = "temp_file_test_hidden_named_function.xlsx";
    save_to_xlsx(&model, temp_file_name).unwrap();

    let file = fs::File::open(temp_file_name).unwrap();
    let mut archive = zip::ZipArchive::new(file).unwrap();
    let mut workbook_xml = String::new();
    std::io::Read::read_to_string(
        &mut archive.by_name("xl/workbook.xml").unwrap(),
        &mut workbook_xml,
    )
    .unwrap();
    drop(archive);
    assert!(
        workbook_xml.contains("<definedName name=\"twice\" hidden=\"1\">"),
        "{workbook_xml}"
    );
    assert!(
        workbook_xml.contains("<definedName name=\"thrice\">"),
        "{workbook_xml}"
    );

    let model = load_from_xlsx(temp_file_name, "en", "UTC", "en").unwrap();
    let functions = model.get_named_function_list();
    assert_eq!(functions.len(), 2);
    assert_eq!(functions[0].name, "twice");
    assert!(functions[0].hidden);
    assert!(!functions[1].hidden);
    fs::remove_file(temp_file_name).unwrap();
}

// A function created in Spanish whose name is a built-in function in English
// has the `_xludf.` prefix in the file, in its definition and in its calls
#[test]
fn test_named_function_called_like_a_builtin_round_trips() {
    let mut model = new_empty_model();
    model.set_language("es").unwrap();
    model
        .new_named_function(
            NamedFunctionEntry::new("NOW", "x+7")
                .parameters(vec![NamedFunctionParameter::new("x")]),
        )
        .unwrap();
    model
        .new_named_function(NamedFunctionEntry::new("TWICE", "2*NOW(1)"))
        .unwrap();
    model
        .set_user_input(0, 1, 1, "=NOW(1)".to_string())
        .unwrap();
    model
        .set_user_input(0, 2, 1, "=TWICE()".to_string())
        .unwrap();
    model
        .set_user_input(0, 3, 1, "=TIPO(AHORA())".to_string())
        .unwrap();
    model.evaluate();

    let temp_file_name = "temp_file_test_named_function_builtin_name.xlsx";
    save_to_xlsx(&model, temp_file_name).unwrap();

    let file = fs::File::open(temp_file_name).unwrap();
    let mut archive = zip::ZipArchive::new(file).unwrap();
    let mut workbook_xml = String::new();
    std::io::Read::read_to_string(
        &mut archive.by_name("xl/workbook.xml").unwrap(),
        &mut workbook_xml,
    )
    .unwrap();
    let mut sheet_xml = String::new();
    std::io::Read::read_to_string(
        &mut archive.by_name("xl/worksheets/sheet1.xml").unwrap(),
        &mut sheet_xml,
    )
    .unwrap();
    drop(archive);
    assert!(
        workbook_xml.contains(
            "<definedName name=\"_xludf.NOW\">_xlfn.LAMBDA(_xlpm.x,_xlpm.x+7)</definedName>"
        ),
        "{workbook_xml}"
    );
    assert!(
        workbook_xml
            .contains("<definedName name=\"TWICE\">_xlfn.LAMBDA(2*_xludf.NOW(1))</definedName>"),
        "{workbook_xml}"
    );
    assert!(sheet_xml.contains(">_xludf.NOW(1)</f>"), "{sheet_xml}");
    assert!(sheet_xml.contains(">TYPE(NOW())</f>"), "{sheet_xml}");

    // In English it is listed with the prefix
    let model = load_from_xlsx(temp_file_name, "en", "UTC", "en").unwrap();
    assert_eq!(model.workbook.named_functions[0].name, "NOW");
    let functions = model.get_named_function_list();
    assert_eq!(functions[0].name, "_xludf.NOW");
    assert_eq!(functions[1].formula, "2*_xludf.NOW(1)");
    assert_eq!(model.get_formatted_cell_value(0, 1, 1).unwrap(), "8");
    assert_eq!(model.get_formatted_cell_value(0, 2, 1).unwrap(), "16");
    assert_eq!(model.get_formatted_cell_value(0, 3, 1).unwrap(), "1");

    // In Spanish without it
    let model = load_from_xlsx(temp_file_name, "en", "UTC", "es").unwrap();
    assert_eq!(model.get_named_function_list()[0].name, "NOW");
    assert_eq!(
        model.get_cell_formula(0, 1, 1).unwrap(),
        Some("=NOW(1)".to_string())
    );
    assert_eq!(model.get_formatted_cell_value(0, 1, 1).unwrap(), "8");
    fs::remove_file(temp_file_name).unwrap();
}

#[test]
fn rows_without_cells_keep_height_and_hidden() {
    let mut model = new_empty_model();
    model.set_row_height(0, 1, 40.0).unwrap();
    model.set_row_hidden(0, 3, true).unwrap();
    model.set_user_input(0, 2, 1, "1".to_string()).unwrap();
    model.evaluate();
    let temp_file_name = "temp_file_test_rows_without_cells.xlsx";
    save_to_xlsx(&model, temp_file_name).unwrap();
    let model = load_from_xlsx(temp_file_name, "en", "UTC", "en").unwrap();
    assert_eq!(model.get_row_height(0, 1).unwrap(), 40.0);
    assert!(model.is_row_hidden(0, 3).unwrap());
    fs::remove_file(temp_file_name).unwrap();
}

#[test]
fn theme_tints_keep_every_digit() {
    let mut model = new_empty_model();
    let mut style = model.get_style_for_cell(0, 1, 1).unwrap();
    style.font.color = Color::Theme(4, -0.14996795556505021);
    model.set_cell_style(0, 1, 1, &style).unwrap();
    let mut style = model.get_style_for_cell(0, 2, 1).unwrap();
    style.font.color = Color::Theme(1, -0.0499893185216834);
    model.set_cell_style(0, 2, 1, &style).unwrap();
    model.evaluate();
    let temp_file_name = "temp_file_test_theme_tints.xlsx";
    save_to_xlsx(&model, temp_file_name).unwrap();
    let model = load_from_xlsx(temp_file_name, "en", "UTC", "en").unwrap();
    let a1 = model.get_style_for_cell(0, 1, 1).unwrap();
    let a2 = model.get_style_for_cell(0, 2, 1).unwrap();
    assert_eq!(a1.font.color, Color::Theme(4, -0.14996795556505021));
    assert_eq!(a2.font.color, Color::Theme(1, -0.0499893185216834));
    fs::remove_file(temp_file_name).unwrap();
}

#[test]
fn sumifs_criteria_intersection_round_trips() {
    // Legacy SUMIFS criteria are scalars. `@$A:$A` is what import stores for
    // `$A:$A`; export writes the range without `@`, and the next import puts
    // the operator back. Each row sums Data!B where Data!A matches column A.
    let mut model = new_empty_model();
    model.new_sheet();
    model.rename_sheet("Sheet2", "Data").unwrap();
    model.set_user_input(1, 2, 1, "apple".to_string()).unwrap();
    model.set_user_input(1, 2, 2, "10".to_string()).unwrap();
    model.set_user_input(1, 3, 1, "banana".to_string()).unwrap();
    model.set_user_input(1, 3, 2, "20".to_string()).unwrap();
    model.set_user_input(1, 4, 1, "apple".to_string()).unwrap();
    model.set_user_input(1, 4, 2, "30".to_string()).unwrap();

    model.set_user_input(0, 2, 1, "apple".to_string()).unwrap();
    model
        .set_user_input(0, 10, 1, "banana".to_string())
        .unwrap();
    model
        .set_user_input(0, 2, 6, "=SUMIFS(Data!B:B,Data!A:A,@$A:$A)".to_string())
        .unwrap();
    model
        .set_user_input(0, 10, 6, "=SUMIFS(Data!B:B,Data!A:A,@$A:$A)".to_string())
        .unwrap();
    model.evaluate();
    assert_eq!(model.get_formatted_cell_value(0, 2, 6).unwrap(), "40");
    assert_eq!(model.get_formatted_cell_value(0, 10, 6).unwrap(), "20");

    let temp_file_name = "temp_file_test_sumifs_criteria_intersection.xlsx";
    save_to_xlsx(&model, temp_file_name).unwrap();

    let file = fs::File::open(temp_file_name).unwrap();
    let mut archive = zip::ZipArchive::new(file).unwrap();
    let mut sheet = String::new();
    archive
        .by_name("xl/worksheets/sheet1.xml")
        .unwrap()
        .read_to_string(&mut sheet)
        .unwrap();

    let model = load_from_xlsx(temp_file_name, "en", "UTC", "en").unwrap();
    fs::remove_file(temp_file_name).unwrap();

    assert!(
        sheet.contains(">SUMIFS(Data!B:B,Data!A:A,$A:$A)</f>"),
        "{sheet}"
    );
    assert!(!sheet.contains("@$A:$A"), "{sheet}");
    assert!(!sheet.contains("_xlfn.SINGLE"), "{sheet}");
    assert_eq!(
        model.get_cell_formula(0, 10, 6).unwrap(),
        Some("=SUMIFS(Data!B:B,Data!A:A,@$A:$A)".to_string())
    );
    assert_eq!(model.get_formatted_cell_value(0, 2, 6).unwrap(), "40");
    assert_eq!(model.get_formatted_cell_value(0, 10, 6).unwrap(), "20");
}
