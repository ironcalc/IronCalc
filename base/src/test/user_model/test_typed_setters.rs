#![allow(clippy::unwrap_used)]

use crate::expressions::types::Area;
use crate::test::user_model::util::new_empty_user_model;
use crate::types::{CellType, TypedCellValue};
use crate::UserModel;

fn area(row: i32, column: i32, width: i32, height: i32) -> Area {
    Area {
        sheet: 0,
        row,
        column,
        width,
        height,
    }
}

fn text(value: &str) -> TypedCellValue {
    TypedCellValue::Text(value.to_string())
}

fn formula(value: &str) -> TypedCellValue {
    TypedCellValue::Formula(value.to_string())
}

#[test]
fn set_cell_text_is_undoable_and_stays_text() {
    let mut model = new_empty_user_model();
    model.set_user_input(0, 1, 1, "x").unwrap();
    model.set_cell_text(0, 1, 1, "001").unwrap();
    model.set_cell_text(0, 2, 1, "=1+1").unwrap();
    model.set_cell_text(0, 3, 1, "3/4").unwrap();
    for row in 1..=3 {
        assert_eq!(model.get_cell_type(0, row, 1).unwrap(), CellType::Text);
    }
    assert_eq!(model.get_formatted_cell_value(0, 1, 1).unwrap(), "001");
    assert!(model.get_cell_style(0, 1, 1).unwrap().quote_prefix);

    model.undo().unwrap();
    model.undo().unwrap();
    model.undo().unwrap();
    assert_eq!(model.get_formatted_cell_value(0, 1, 1).unwrap(), "x");
    assert!(!model.get_cell_style(0, 1, 1).unwrap().quote_prefix);
    assert_eq!(model.get_formatted_cell_value(0, 2, 1).unwrap(), "");
    assert_eq!(model.get_formatted_cell_value(0, 3, 1).unwrap(), "");

    // Redo does not read the text as user input: "001" is not the number 1
    model.redo().unwrap();
    model.redo().unwrap();
    model.redo().unwrap();
    assert_eq!(model.get_cell_type(0, 1, 1).unwrap(), CellType::Text);
    assert_eq!(model.get_formatted_cell_value(0, 1, 1).unwrap(), "001");
    assert!(model.get_cell_style(0, 1, 1).unwrap().quote_prefix);
    assert_eq!(model.get_cell_type(0, 2, 1).unwrap(), CellType::Text);
    assert_eq!(model.get_formatted_cell_value(0, 2, 1).unwrap(), "=1+1");
    assert_eq!(model.get_cell_type(0, 3, 1).unwrap(), CellType::Text);
    assert_eq!(model.get_formatted_cell_value(0, 3, 1).unwrap(), "3/4");
}

#[test]
fn set_cell_number_and_boolean_are_undoable() {
    let mut model = new_empty_user_model();
    model.set_user_input(0, 1, 1, "'old").unwrap();
    model.set_cell_number(0, 1, 1, 123456789.125).unwrap();
    model.set_cell_boolean(0, 2, 1, true).unwrap();
    model.set_user_input(0, 3, 1, "=A1*2").unwrap();
    assert_eq!(model.get_cell_type(0, 1, 1).unwrap(), CellType::Number);
    assert_eq!(model.get_cell_content(0, 1, 1).unwrap(), "123456789.125");
    // A number is not text: the quote prefix goes
    assert!(!model.get_cell_style(0, 1, 1).unwrap().quote_prefix);
    assert_eq!(model.get_formatted_cell_value(0, 2, 1).unwrap(), "TRUE");
    assert_eq!(
        model.get_formatted_cell_value(0, 3, 1).unwrap(),
        "246913578.25"
    );

    model.undo().unwrap();
    model.undo().unwrap();
    model.undo().unwrap();
    assert_eq!(model.get_formatted_cell_value(0, 1, 1).unwrap(), "old");
    assert!(model.get_cell_style(0, 1, 1).unwrap().quote_prefix);
    assert_eq!(model.get_formatted_cell_value(0, 2, 1).unwrap(), "");

    model.redo().unwrap();
    model.redo().unwrap();
    model.redo().unwrap();
    assert_eq!(model.get_cell_type(0, 1, 1).unwrap(), CellType::Number);
    assert_eq!(model.get_cell_content(0, 1, 1).unwrap(), "123456789.125");
    assert_eq!(
        model.get_cell_type(0, 2, 1).unwrap(),
        CellType::LogicalValue
    );
    assert_eq!(model.get_formatted_cell_value(0, 2, 1).unwrap(), "TRUE");
    assert_eq!(
        model.get_formatted_cell_value(0, 3, 1).unwrap(),
        "246913578.25"
    );
}

#[test]
fn set_cell_formula_is_english_and_undoable_under_another_locale() {
    let mut model = UserModel::new_empty("model", "de", "UTC", "de").unwrap();
    model.set_cell_number(0, 1, 1, 1.5).unwrap();
    model.set_cell_formula(0, 1, 2, "=SUM(A1,0.5)").unwrap();
    model
        .set_cell_formula(0, 2, 2, "=IF(A1>1,\"big\",\"small\")")
        .unwrap();
    assert_eq!(model.get_formatted_cell_value(0, 1, 2).unwrap(), "2");
    assert_eq!(model.get_formatted_cell_value(0, 2, 2).unwrap(), "big");
    // The user sees the formula in the model's language and locale
    assert_eq!(model.get_cell_content(0, 1, 2).unwrap(), "=SUMME(A1;0,5)");
    // which is still what the user types
    model.set_user_input(0, 3, 2, "=SUMME(A1;0,5)").unwrap();
    assert_eq!(model.get_formatted_cell_value(0, 3, 2).unwrap(), "2");

    model.undo().unwrap();
    model.undo().unwrap();
    model.undo().unwrap();
    assert_eq!(model.get_cell_content(0, 1, 2).unwrap(), "");
    assert_eq!(model.get_cell_content(0, 2, 2).unwrap(), "");

    // Redo reads the formulas in English again
    model.redo().unwrap();
    model.redo().unwrap();
    assert_eq!(model.get_cell_content(0, 1, 2).unwrap(), "=SUMME(A1;0,5)");
    assert_eq!(model.get_formatted_cell_value(0, 1, 2).unwrap(), "2");
    assert_eq!(model.get_formatted_cell_value(0, 2, 2).unwrap(), "big");

    // Not a formula: nothing changes
    assert!(model.set_cell_formula(0, 4, 2, "1+1").is_err());
    assert!(model.set_cell_formula(0, 4, 2, "=").is_err());
    assert_eq!(model.get_cell_content(0, 4, 2).unwrap(), "");
    model.undo().unwrap();
    assert_eq!(model.get_cell_content(0, 2, 2).unwrap(), "");
}

#[test]
fn typed_setters_keep_the_style() {
    let mut model = new_empty_user_model();
    model
        .update_range_style(&area(1, 1, 1, 4), "font.b", "true")
        .unwrap();
    model
        .update_range_style(&area(1, 1, 1, 1), "num_fmt", "0.00")
        .unwrap();
    model.set_cell_number(0, 1, 1, 3.0).unwrap();
    model.set_cell_text(0, 2, 1, "001").unwrap();
    model.set_cell_boolean(0, 3, 1, true).unwrap();
    model.set_cell_formula(0, 4, 1, "=A1*2").unwrap();

    assert_eq!(model.get_formatted_cell_value(0, 1, 1).unwrap(), "3.00");
    assert_eq!(model.get_cell_style(0, 1, 1).unwrap().num_fmt, "0.00");
    for row in 1..=4 {
        assert!(model.get_cell_style(0, row, 1).unwrap().font.b);
    }
    // Unlike user input, a formula does not change the number format
    assert_eq!(model.get_cell_style(0, 4, 1).unwrap().num_fmt, "general");

    for _ in 0..4 {
        model.undo().unwrap();
    }
    for row in 1..=4 {
        assert_eq!(model.get_cell_content(0, row, 1).unwrap(), "");
        assert!(model.get_cell_style(0, row, 1).unwrap().font.b);
    }
    assert!(!model.get_cell_style(0, 2, 1).unwrap().quote_prefix);
    assert_eq!(model.get_cell_style(0, 1, 1).unwrap().num_fmt, "0.00");

    for _ in 0..4 {
        model.redo().unwrap();
    }
    assert_eq!(model.get_formatted_cell_value(0, 1, 1).unwrap(), "3.00");
    assert_eq!(model.get_formatted_cell_value(0, 2, 1).unwrap(), "001");
    assert!(model.get_cell_style(0, 2, 1).unwrap().quote_prefix);
    assert_eq!(model.get_formatted_cell_value(0, 4, 1).unwrap(), "6");
    for row in 1..=4 {
        assert!(model.get_cell_style(0, row, 1).unwrap().font.b);
    }
}

#[test]
fn a_batch_is_one_undo_step() {
    let mut model = new_empty_user_model();
    model.set_user_input(0, 1, 1, "before").unwrap();
    model
        .set_cells_batch(
            0,
            &[
                (1, 1, TypedCellValue::Number(1.0)),
                (2, 1, text("001")),
                (3, 1, TypedCellValue::Boolean(false)),
                (4, 1, formula("=A1+A2")),
                // The same cell twice: the last value stays
                (5, 1, text("first")),
                (5, 1, text("second")),
            ],
        )
        .unwrap();
    // Evaluated once the batch is in. The text "001" reads as 1 in a sum.
    assert_eq!(model.get_formatted_cell_value(0, 4, 1).unwrap(), "2");
    assert_eq!(model.get_formatted_cell_value(0, 5, 1).unwrap(), "second");

    model.undo().unwrap();
    assert_eq!(model.get_formatted_cell_value(0, 1, 1).unwrap(), "before");
    for row in 2..=5 {
        assert_eq!(model.get_cell_content(0, row, 1).unwrap(), "");
    }
    // The input before the batch is the next step
    assert!(model.can_undo());
    model.undo().unwrap();
    assert!(!model.can_undo());

    model.redo().unwrap();
    model.redo().unwrap();
    assert!(!model.can_redo());
    assert_eq!(model.get_formatted_cell_value(0, 1, 1).unwrap(), "1");
    assert_eq!(model.get_cell_type(0, 2, 1).unwrap(), CellType::Text);
    assert_eq!(model.get_formatted_cell_value(0, 3, 1).unwrap(), "FALSE");
    assert_eq!(model.get_formatted_cell_value(0, 4, 1).unwrap(), "2");
    assert_eq!(model.get_formatted_cell_value(0, 5, 1).unwrap(), "second");

    // An empty batch is not a step
    model.set_cells_batch(0, &[]).unwrap();
    model.undo().unwrap();
    assert_eq!(model.get_formatted_cell_value(0, 1, 1).unwrap(), "before");
}

#[test]
fn a_batch_is_evaluated_only_when_evaluation_is_not_paused() {
    let mut model = new_empty_user_model();
    model.pause_evaluation();
    model
        .set_cells_batch(
            0,
            &[
                (1, 1, TypedCellValue::Number(2.0)),
                (1, 2, formula("=A1*3")),
            ],
        )
        .unwrap();
    assert_ne!(model.get_formatted_cell_value(0, 1, 2).unwrap(), "6");
    model.resume_evaluation();
    model.evaluate();
    assert_eq!(model.get_formatted_cell_value(0, 1, 2).unwrap(), "6");
}

#[test]
fn refused_cells_change_nothing() {
    let mut model = new_empty_user_model();
    model.merge_cells(&area(1, 1, 2, 1)).unwrap();
    model
        .set_user_array_formula(0, 3, 1, 1, 2, "={1;2}")
        .unwrap();
    model.set_user_input(0, 10, 1, "=SEQUENCE(2)").unwrap();
    model.set_user_input(0, 6, 1, "kept").unwrap();

    // Covered by a merged cell
    assert!(model.set_cell_text(0, 1, 2, "x").is_err());
    // Inside an array formula
    assert!(model.set_cell_number(0, 4, 1, 1.0).is_err());
    // Out of the sheet, or no such sheet
    assert!(model.set_cell_boolean(0, 0, 1, true).is_err());
    assert!(model.set_cell_text(0, 1, 0, "x").is_err());
    assert!(model.set_cell_text(5, 1, 1, "x").is_err());
    // Not a formula: the formula that was there stays, with its spill
    assert!(model.set_cell_formula(0, 10, 1, "1+1").is_err());
    assert_eq!(model.get_formatted_cell_value(0, 11, 1).unwrap(), "2");

    // A batch with one bad cell sets none of its cells
    let error = model
        .set_cells_batch(
            0,
            &[
                (6, 1, text("changed")),
                (7, 1, TypedCellValue::Number(7.0)),
                (4, 1, TypedCellValue::Number(1.0)),
                (8, 1, TypedCellValue::Number(8.0)),
            ],
        )
        .unwrap_err();
    assert_eq!(
        error,
        "Cell 2: Cannot write in a cell that is part of an array formula"
    );
    let error = model
        .set_cells_batch(0, &[(6, 1, text("changed")), (7, 1, formula("1"))])
        .unwrap_err();
    assert_eq!(error, "Cell 1: \"1\" is not a valid formula");
    let error = model
        .set_cells_batch(0, &[(0, 1, text("changed"))])
        .unwrap_err();
    assert_eq!(error, "Cell 0: Invalid row");
    assert_eq!(model.get_formatted_cell_value(0, 6, 1).unwrap(), "kept");
    assert_eq!(model.get_formatted_cell_value(0, 7, 1).unwrap(), "");
    assert_eq!(model.get_formatted_cell_value(0, 8, 1).unwrap(), "");
    assert_eq!(model.get_formatted_cell_value(0, 4, 1).unwrap(), "2");

    // None of these is an undo step: the last one is the input of "kept"
    model.undo().unwrap();
    assert_eq!(model.get_formatted_cell_value(0, 6, 1).unwrap(), "");
    assert_eq!(model.get_formatted_cell_value(0, 4, 1).unwrap(), "2");
}

#[test]
fn a_write_to_a_dynamic_array_anchor_clears_its_spill_until_undone() {
    let mut model = new_empty_user_model();
    model.set_user_input(0, 1, 1, "=SEQUENCE(3)").unwrap();
    model.set_user_input(0, 1, 3, "=SEQUENCE(3)").unwrap();
    assert_eq!(model.get_formatted_cell_value(0, 3, 3).unwrap(), "3");

    // A value over the formula removes its spill
    model.set_cell_text(0, 1, 3, "x").unwrap();
    assert_eq!(model.get_formatted_cell_value(0, 1, 3).unwrap(), "x");
    assert_eq!(model.get_formatted_cell_value(0, 2, 3).unwrap(), "");
    assert_eq!(model.get_formatted_cell_value(0, 3, 3).unwrap(), "");

    // A value in a cell the formula spills into blocks the spill
    model.set_cell_number(0, 2, 1, 7.0).unwrap();
    assert_eq!(model.get_formatted_cell_value(0, 1, 1).unwrap(), "#SPILL!");
    assert_eq!(model.get_formatted_cell_value(0, 2, 1).unwrap(), "7");

    model.undo().unwrap();
    assert_eq!(model.get_formatted_cell_value(0, 1, 1).unwrap(), "1");
    assert_eq!(model.get_formatted_cell_value(0, 2, 1).unwrap(), "2");
    assert_eq!(model.get_formatted_cell_value(0, 3, 1).unwrap(), "3");

    model.undo().unwrap();
    assert_eq!(model.get_cell_content(0, 1, 3).unwrap(), "=SEQUENCE(3)");
    assert_eq!(model.get_formatted_cell_value(0, 2, 3).unwrap(), "2");
    assert_eq!(model.get_formatted_cell_value(0, 3, 3).unwrap(), "3");

    model.redo().unwrap();
    assert_eq!(model.get_formatted_cell_value(0, 1, 3).unwrap(), "x");
    assert_eq!(model.get_formatted_cell_value(0, 2, 3).unwrap(), "");
    assert_eq!(model.get_formatted_cell_value(0, 3, 3).unwrap(), "");
}

#[test]
fn typed_diffs_reach_other_models() {
    let mut model1 = UserModel::new_empty("model", "de", "UTC", "de").unwrap();
    // The peer reads and writes in another language and locale
    let mut model2 = UserModel::new_empty("model", "fr", "UTC", "fr").unwrap();
    model1.set_cell_text(0, 1, 1, "001").unwrap();
    model1
        .set_cells_batch(
            0,
            &[
                (2, 1, TypedCellValue::Number(1.5)),
                (3, 1, TypedCellValue::Boolean(true)),
                (4, 1, formula("=SUM(A2,0.5)")),
            ],
        )
        .unwrap();
    model2
        .apply_external_diffs(&model1.flush_send_queue())
        .unwrap();
    assert_eq!(model2.get_cell_type(0, 1, 1).unwrap(), CellType::Text);
    assert_eq!(model2.get_formatted_cell_value(0, 1, 1).unwrap(), "001");
    assert_eq!(model2.get_cell_content(0, 2, 1).unwrap(), "1,5");
    assert_eq!(
        model2.get_cell_type(0, 3, 1).unwrap(),
        CellType::LogicalValue
    );
    assert_eq!(model2.get_cell_content(0, 4, 1).unwrap(), "=SOMME(A2;0,5)");
    assert_eq!(model2.get_formatted_cell_value(0, 4, 1).unwrap(), "2");

    // Undo and redo travel too
    model1.undo().unwrap();
    model2
        .apply_external_diffs(&model1.flush_send_queue())
        .unwrap();
    assert_eq!(model2.get_cell_content(0, 4, 1).unwrap(), "");
    assert_eq!(model2.get_formatted_cell_value(0, 1, 1).unwrap(), "001");
    model1.redo().unwrap();
    model2
        .apply_external_diffs(&model1.flush_send_queue())
        .unwrap();
    assert_eq!(model2.get_formatted_cell_value(0, 4, 1).unwrap(), "2");
}
