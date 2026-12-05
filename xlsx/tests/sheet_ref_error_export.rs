#![allow(clippy::unwrap_used)]
#![allow(clippy::panic)]

use std::io::{Cursor, Read};

use ironcalc::export::save_xlsx_to_writer;
use ironcalc::import::{load_from_xlsx, load_from_xlsx_bytes};
use ironcalc_base::Model;

fn read_sheet1_xml(bytes: &[u8]) -> String {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    let mut xml = String::new();
    archive
        .by_name("xl/worksheets/sheet1.xml")
        .unwrap()
        .read_to_string(&mut xml)
        .unwrap();
    xml
}

#[test]
fn sheet_qualified_ref_error_round_trips_through_xlsx() {
    let mut model = Model::new_empty("model", "en", "UTC", "en").unwrap();
    model.add_sheet("Inputs").unwrap();
    model.add_sheet("Other Sheet").unwrap();
    model.add_sheet("It's").unwrap();

    model
        .set_user_input(0, 1, 1, "=Inputs!#REF!".to_string())
        .unwrap();
    model
        .set_user_input(0, 2, 1, "='Other Sheet'!#REF!".to_string())
        .unwrap();
    model
        .set_user_input(0, 3, 1, r#"=IFERROR('It''s'!#REF!,"caught")"#.to_string())
        .unwrap();
    model.set_user_input(0, 4, 1, "=#REF!".to_string()).unwrap();
    model.evaluate();

    assert_eq!(
        model.get_cell_formula(0, 1, 1).unwrap().unwrap(),
        "=Inputs!#REF!"
    );
    assert_eq!(
        model.get_cell_formula(0, 2, 1).unwrap().unwrap(),
        "='Other Sheet'!#REF!"
    );
    assert_eq!(
        model.get_cell_formula(0, 3, 1).unwrap().unwrap(),
        r#"=IFERROR('It''s'!#REF!,"caught")"#
    );
    assert_eq!(model.get_cell_formula(0, 4, 1).unwrap().unwrap(), "=#REF!");

    let bytes = save_xlsx_to_writer(&model, Cursor::new(Vec::new()))
        .unwrap()
        .into_inner();
    let sheet1_xml = read_sheet1_xml(&bytes);

    assert!(sheet1_xml.contains("<f>Inputs!#REF!</f>"), "{sheet1_xml}");
    assert!(
        sheet1_xml.contains("<f>&apos;Other Sheet&apos;!#REF!</f>"),
        "{sheet1_xml}"
    );
    assert!(
        sheet1_xml.contains("<f>IFERROR(&apos;It&apos;&apos;s&apos;!#REF!,&quot;caught&quot;)</f>"),
        "{sheet1_xml}"
    );
    assert!(sheet1_xml.contains("<f>#REF!</f>"), "{sheet1_xml}");

    let workbook = load_from_xlsx_bytes(&bytes, "reopened", "en", "UTC").unwrap();
    let mut reopened = Model::from_workbook(workbook, "en").unwrap();
    reopened.evaluate();

    assert_eq!(
        reopened.get_cell_formula(0, 1, 1).unwrap().unwrap(),
        "=Inputs!#REF!"
    );
    assert_eq!(
        reopened.get_cell_formula(0, 2, 1).unwrap().unwrap(),
        "='Other Sheet'!#REF!"
    );
    assert_eq!(
        reopened.get_cell_formula(0, 3, 1).unwrap().unwrap(),
        r#"=IFERROR('It''s'!#REF!,"caught")"#
    );
    assert_eq!(
        reopened.get_cell_formula(0, 4, 1).unwrap().unwrap(),
        "=#REF!"
    );

    assert_eq!(reopened.get_formatted_cell_value(0, 1, 1).unwrap(), "#REF!");
    assert_eq!(reopened.get_formatted_cell_value(0, 2, 1).unwrap(), "#REF!");
    assert_eq!(
        reopened.get_formatted_cell_value(0, 3, 1).unwrap(),
        "caught"
    );
    assert_eq!(reopened.get_formatted_cell_value(0, 4, 1).unwrap(), "#REF!");
}

#[test]
fn sheet_reference_deleted_fixture_preserves_sheet_names_on_export() {
    let mut model = load_from_xlsx(
        "tests/calc_tests/SHEET_REFERENCE_DELETED.xlsx",
        "en",
        "UTC",
        "en",
    )
    .unwrap();
    model.evaluate();

    let expected_formulas = [
        (2, "=Sheet2!#REF!"),
        (3, r#"=IFERROR(Sheet2!#REF!,"caught")"#),
        (4, "=ISERROR(Sheet2!#REF!)"),
        (5, "=SUM(Sheet2!#REF!,1)"),
        (6, "=ERROR.TYPE(Sheet2!#REF!)"),
        (7, "=SUM(Sheet2!#REF!)"),
        (8, "='Other Sheet'!#REF!"),
        (9, r#"=IFERROR('Other Sheet'!#REF!,"caught")"#),
        (10, "=Sheet2!#REF!+1"),
        (11, r#"=IF(ISERROR(Sheet2!#REF!),"gone",Sheet2!#REF!)"#),
        (12, "=#REF!"),
        (13, r#"=IFERROR(#REF!,"caught")"#),
        (14, "=ISERROR(#REF!)"),
        (15, "=SUM(#REF!)"),
    ];

    for (row, expected) in expected_formulas {
        assert_eq!(
            model.get_cell_formula(0, row, 2).unwrap().unwrap(),
            expected
        );
    }

    let bytes = save_xlsx_to_writer(&model, Cursor::new(Vec::new()))
        .unwrap()
        .into_inner();
    let sheet1_xml = read_sheet1_xml(&bytes);

    assert!(sheet1_xml.contains("<f>Sheet2!#REF!</f>"), "{sheet1_xml}");
    assert!(
        sheet1_xml.contains("<f>&apos;Other Sheet&apos;!#REF!</f>"),
        "{sheet1_xml}"
    );
    assert!(sheet1_xml.contains("<f>#REF!</f>"), "{sheet1_xml}");

    let workbook = load_from_xlsx_bytes(&bytes, "reopened", "en", "UTC").unwrap();
    let mut reopened = Model::from_workbook(workbook, "en").unwrap();
    reopened.evaluate();

    for (row, expected) in expected_formulas {
        assert_eq!(
            reopened.get_cell_formula(0, row, 2).unwrap().unwrap(),
            expected
        );
        assert_eq!(
            reopened.get_formatted_cell_value(0, row, 2).unwrap(),
            model.get_formatted_cell_value(0, row, 2).unwrap()
        );
    }
}
