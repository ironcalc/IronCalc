#![allow(clippy::unwrap_used)]

use crate::{
    cell::CellValue, constants::LAST_ROW, expressions::types::Area,
    test::user_model::util::new_empty_user_model, UserModel,
};

fn area(row: i32, column: i32, width: i32, height: i32) -> Area {
    Area {
        sheet: 0,
        row,
        column,
        width,
        height,
    }
}

fn set_num_fmt(model: &mut UserModel, range: &Area, num_fmt: &str) {
    model.update_range_style(range, "num_fmt", num_fmt).unwrap();
}

fn assert_text(model: &UserModel, row: i32, column: i32, text: &str) {
    assert_eq!(
        model.get_model().get_cell_value_by_index(0, row, column),
        Ok(CellValue::String(text.to_string()))
    );
    assert_eq!(
        model.get_formatted_cell_value(0, row, column),
        Ok(text.to_string())
    );
    assert_eq!(model.get_cell_style(0, row, column).unwrap().num_fmt, "@");
}

#[test]
fn input_is_kept_as_text() {
    let inputs = [
        "07034",
        "1/2/2026",
        "2026-12-24",
        "10%",
        "$100",
        "1e5",
        "TRUE",
        "#N/A",
        "=1+1",
        "hello",
    ];
    let mut model = new_empty_user_model();
    set_num_fmt(&mut model, &area(1, 1, 1, inputs.len() as i32), "@");
    for (row, input) in (1..).zip(inputs) {
        model.set_user_input(0, row, 1, input).unwrap();
        assert_text(&model, row, 1, input);
    }
}

#[test]
fn editing_again_keeps_the_text() {
    let mut model = new_empty_user_model();
    set_num_fmt(&mut model, &area(1, 1, 1, 1), "@");
    model.set_user_input(0, 1, 1, "07034").unwrap();

    // what the editor shows is what it sends back
    let content = model.get_cell_content(0, 1, 1).unwrap();
    model.set_user_input(0, 1, 1, &content).unwrap();
    assert_text(&model, 1, 1, "07034");

    model.set_user_input(0, 1, 1, "07035").unwrap();
    assert_text(&model, 1, 1, "07035");

    model.set_user_input(0, 1, 1, "").unwrap();
    assert_eq!(model.get_cell_content(0, 1, 1).unwrap(), "");
}

#[test]
fn only_input_that_would_be_converted_gets_a_quote_prefix() {
    let mut model = new_empty_user_model();
    set_num_fmt(&mut model, &area(1, 1, 1, 3), "@");
    model.set_user_input(0, 1, 1, "hello").unwrap();
    model.set_user_input(0, 2, 1, "07034").unwrap();
    model.set_user_input(0, 3, 1, "'07034").unwrap();
    assert_eq!(model.get_cell_content(0, 1, 1).unwrap(), "hello");
    assert_eq!(model.get_cell_content(0, 2, 1).unwrap(), "'07034");
    assert_eq!(model.get_cell_content(0, 3, 1).unwrap(), "'07034");
}

#[test]
fn the_format_can_come_from_the_column() {
    let mut model = new_empty_user_model();
    set_num_fmt(&mut model, &area(1, 2, 1, LAST_ROW), "@");
    model.set_user_input(0, 5, 2, "07034").unwrap();
    assert_text(&model, 5, 2, "07034");
}

#[test]
fn undo_and_redo() {
    let mut model = new_empty_user_model();
    set_num_fmt(&mut model, &area(1, 1, 1, 1), "@");
    model.set_user_input(0, 1, 1, "07034").unwrap();
    model.undo().unwrap();
    assert_eq!(model.get_cell_content(0, 1, 1).unwrap(), "");
    model.redo().unwrap();
    assert_text(&model, 1, 1, "07034");
}

#[test]
fn changes_are_sent_to_other_models() {
    let mut model = new_empty_user_model();
    set_num_fmt(&mut model, &area(1, 1, 1, 1), "@");
    model.set_user_input(0, 1, 1, "07034").unwrap();

    let mut other = new_empty_user_model();
    other
        .apply_external_diffs(&model.flush_send_queue())
        .unwrap();
    assert_text(&other, 1, 1, "07034");
}

#[test]
fn plain_text_paste() {
    let mut model = new_empty_user_model();
    set_num_fmt(&mut model, &area(1, 1, 1, 2), "@");
    model
        .paste_csv_string(&area(1, 1, 1, 1), "07034\t07034\n=1+1\t=1+1")
        .unwrap();
    assert_text(&model, 1, 1, "07034");
    assert_text(&model, 2, 1, "=1+1");
    // column B has no format
    assert_eq!(model.get_formatted_cell_value(0, 1, 2).unwrap(), "7034");
    assert_eq!(model.get_formatted_cell_value(0, 2, 2).unwrap(), "2");

    model.undo().unwrap();
    model.redo().unwrap();
    assert_text(&model, 1, 1, "07034");
    assert_text(&model, 2, 1, "=1+1");
}

#[test]
fn setting_the_format_does_not_change_existing_values() {
    let mut model = new_empty_user_model();
    model.set_user_input(0, 1, 1, "7034").unwrap();
    model.set_user_input(0, 2, 1, "=A1*2").unwrap();
    set_num_fmt(&mut model, &area(1, 1, 1, 2), "@");
    assert_eq!(
        model.get_model().get_cell_value_by_index(0, 1, 1),
        Ok(CellValue::Number(7034.0))
    );

    // the formula is still a formula when the row moves
    model.insert_rows(0, 1, 1).unwrap();
    assert_eq!(model.get_cell_content(0, 3, 1).unwrap(), "=A2*2");
    model.move_rows_action(0, 3, 1, 1).unwrap();
    assert_eq!(model.get_cell_content(0, 4, 1).unwrap(), "=A2*2");
}

#[test]
fn copied_formula_replaces_the_text_format() {
    let mut model = new_empty_user_model();
    model.set_user_input(0, 1, 1, "=1+1").unwrap();
    set_num_fmt(&mut model, &area(1, 2, 1, 1), "@");

    model.set_selected_cell(1, 1).unwrap();
    let copy = model.copy_to_clipboard().unwrap();
    model.set_selected_cell(1, 2).unwrap();
    model
        .paste_from_clipboard(0, copy.range, &copy.data, false)
        .unwrap();
    assert_eq!(model.get_cell_content(0, 1, 2).unwrap(), "=1+1");
    assert_eq!(model.get_formatted_cell_value(0, 1, 2).unwrap(), "2");
}

#[test]
fn copied_text_cell_stays_text() {
    let mut model = new_empty_user_model();
    set_num_fmt(&mut model, &area(1, 1, 1, 1), "@");
    model.set_user_input(0, 1, 1, "07034").unwrap();

    model.set_selected_cell(1, 1).unwrap();
    let copy = model.copy_to_clipboard().unwrap();
    model.set_selected_cell(1, 3).unwrap();
    model
        .paste_from_clipboard(0, copy.range, &copy.data, false)
        .unwrap();
    assert_text(&model, 1, 3, "07034");
}

#[test]
fn a_cleared_cell_has_no_quote_left() {
    let mut model = new_empty_user_model();
    model.set_user_input(0, 1, 1, "'07034").unwrap();
    assert_eq!(model.get_cell_content(0, 1, 1).unwrap(), "'07034");

    model.set_user_input(0, 1, 1, "").unwrap();
    assert_eq!(model.get_cell_content(0, 1, 1).unwrap(), "");

    // text typed after that is not quoted either
    model.set_user_input(0, 1, 1, "hello").unwrap();
    assert_eq!(model.get_cell_content(0, 1, 1).unwrap(), "hello");
}
