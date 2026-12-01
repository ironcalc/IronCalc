#![allow(clippy::unwrap_used)]
#![allow(clippy::panic)]

use crate::expressions::types::{Area, CellReferenceIndex};
use crate::test::util::new_empty_model;
use crate::types::{Cell, FormulaValue};

#[test]
fn test_simple_error_propagation() {
    let mut model = new_empty_model();
    model._set("A1", "=1/0");
    model._set("A2", "=2+A1");
    model._set("A3", "=C2+A2");
    model.evaluate();
    match &model._get_cell("Sheet1!A3") {
        Cell::CellFormula {
            v: FormulaValue::Error { d, .. },
            ..
        } => {
            assert_eq!(d.o, "Sheet1!A1");
        }
        _ => unreachable!(),
    }
}

#[test]
fn test_simple_errors() {
    let mut model = new_empty_model();
    model._set("A1", "#CALC!");
    model._set("A2", "#SPILL!");
    model._set("A3", "#OTHER!");

    model._set("B1", "=ISERROR(A1)");
    model._set("B2", "=ISERROR(A2)");
    model._set("B3", "=ISERROR(A3)");
    model.evaluate();

    assert_eq!(model._get_text("A1"), "#CALC!");
    assert_eq!(model._get_text("A2"), "#SPILL!");
    assert_eq!(model._get_text("A3"), "#OTHER!");
    assert_eq!(model._get_text("B1"), "TRUE");
    assert_eq!(model._get_text("B2"), "TRUE");
    assert_eq!(model._get_text("B3"), "FALSE");
}

#[test]
fn sheet_reference_to_deleted_cells() {
    // `Sheet1!#REF!` is what Excel writes in a formula when the cells it
    // read on another sheet are deleted
    let mut model = new_empty_model();
    model.add_sheet("Other Sheet").unwrap();
    model._set("A1", "=Sheet1!#REF!");
    model._set("A2", r#"=IFERROR('Other Sheet'!#REF!, "caught")"#);
    // only for #REF!
    model._set("A3", "=Sheet1!#DIV/0!");
    model.evaluate();

    assert_eq!(model._get_text("A1"), "#REF!");
    assert_eq!(model._get_text("A2"), "caught");
    assert_eq!(model._get_text("A3"), "#ERROR!");
}

#[test]
fn sheet_qualified_ref_error_preserves_sheet_name_and_quoting() {
    let mut model = new_empty_model();
    model.add_sheet("Inputs").unwrap();
    model.add_sheet("Other Sheet").unwrap();
    model.add_sheet("It's").unwrap();
    model.add_sheet("2024").unwrap();

    model._set("A1", "=Inputs!#REF!");
    model._set("A2", "='Other Sheet'!#REF!");
    model._set("A3", "='It''s'!#REF!");
    model._set("A4", "='2024'!#REF!");
    model._set("A5", r#"=IFERROR('Other Sheet'!#REF!, "caught")"#);
    model._set("A6", "=Inputs!#REF!+1");
    model._set("A7", "=SUM(Inputs!#REF!, 1)");
    model._set("A8", "=MissingSheet!#REF!");
    model._set("A9", "=#REF!");
    model._set("A10", "={Sheet1!#REF!}");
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
        "='It''s'!#REF!"
    );
    assert_eq!(
        model.get_cell_formula(0, 4, 1).unwrap().unwrap(),
        "='2024'!#REF!"
    );
    assert_eq!(
        model.get_cell_formula(0, 5, 1).unwrap().unwrap(),
        r#"=IFERROR('Other Sheet'!#REF!,"caught")"#
    );
    assert_eq!(
        model.get_cell_formula(0, 6, 1).unwrap().unwrap(),
        "=Inputs!#REF!+1"
    );
    assert_eq!(
        model.get_cell_formula(0, 7, 1).unwrap().unwrap(),
        "=SUM(Inputs!#REF!,1)"
    );
    assert_eq!(
        model.get_cell_formula(0, 8, 1).unwrap().unwrap(),
        "=MissingSheet!#REF!"
    );
    assert_eq!(model.get_cell_formula(0, 9, 1).unwrap().unwrap(), "=#REF!");

    assert_eq!(model._get_text("A1"), "#REF!");
    assert_eq!(model._get_text("A2"), "#REF!");
    assert_eq!(model._get_text("A3"), "#REF!");
    assert_eq!(model._get_text("A4"), "#REF!");
    assert_eq!(model._get_text("A5"), "caught");
    assert_eq!(model._get_text("A6"), "#REF!");
    assert_eq!(model._get_text("A7"), "#REF!");
    assert_eq!(model._get_text("A8"), "#REF!");
    assert_eq!(model._get_text("A9"), "#REF!");
    assert_eq!(model._get_text("A10"), "#ERROR!");
}

#[test]
fn sheet_qualified_ref_error_tracks_rename_and_move() {
    let mut model = new_empty_model();
    model.add_sheet("Inputs").unwrap();
    model._set("A1", "=Inputs!#REF!");
    model._set("A2", "=MissingSheet!#REF!");
    model.evaluate();

    model.rename_sheet("Inputs", "New Inputs").unwrap();
    assert_eq!(
        model.get_cell_formula(0, 1, 1).unwrap().unwrap(),
        "='New Inputs'!#REF!"
    );
    assert_eq!(
        model.get_cell_formula(0, 2, 1).unwrap().unwrap(),
        "=MissingSheet!#REF!"
    );

    let source = &CellReferenceIndex {
        sheet: 0,
        column: 1,
        row: 1,
    };
    let target = &CellReferenceIndex {
        sheet: 0,
        column: 2,
        row: 2,
    };
    let area = &Area {
        sheet: 0,
        row: 1,
        column: 1,
        width: 1,
        height: 1,
    };
    let moved = model
        .move_cell_value_to_area("='New Inputs'!#REF!", source, target, area)
        .unwrap();
    assert_eq!(moved, "='New Inputs'!#REF!");
}
