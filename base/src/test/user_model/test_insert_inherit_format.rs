#![allow(clippy::unwrap_used)]

//! Inserted rows and columns take the formatting of the row above / the
//! column to the left, like Excel's default "Format Same As Above" /
//! "Format Same As Left" (`xlFormatFromLeftOrAbove`).

use crate::{
    constants::{DEFAULT_COLUMN_WIDTH, DEFAULT_ROW_HEIGHT, LAST_COLUMN, LAST_ROW},
    expressions::types::Area,
    test::user_model::util::new_empty_user_model,
    types::Color,
    UserModel,
};

fn full_row(row: i32) -> Area {
    Area {
        sheet: 0,
        row,
        column: 1,
        width: LAST_COLUMN,
        height: 1,
    }
}

fn full_column(column: i32) -> Area {
    Area {
        sheet: 0,
        row: 1,
        column,
        width: 1,
        height: LAST_ROW,
    }
}

fn cell(row: i32, column: i32) -> Area {
    Area {
        sheet: 0,
        row,
        column,
        width: 1,
        height: 1,
    }
}

/// Row 3: bold + yellow fill on the whole row, C3 holds 1234.5 with a number
/// format, height doubled. Row 4 holds a value so the shift is visible.
fn model_with_formatted_row<'a>() -> UserModel<'a> {
    let mut model = new_empty_user_model();
    model
        .update_range_style(&full_row(3), "font.b", "true")
        .unwrap();
    model
        .update_range_style(&full_row(3), "fill.color", "#FFFF00")
        .unwrap();
    model.set_user_input(0, 3, 3, "1234.5").unwrap();
    model
        .update_range_style(&cell(3, 3), "num_fmt", "#,##0.00")
        .unwrap();
    model
        .set_rows_height(0, 3, 3, DEFAULT_ROW_HEIGHT * 2.0)
        .unwrap();
    model.set_user_input(0, 4, 1, "below").unwrap();
    model
}

/// Column C: italic + width tripled, C2 holds 7 with a percent format.
fn model_with_formatted_column<'a>() -> UserModel<'a> {
    let mut model = new_empty_user_model();
    model
        .update_range_style(&full_column(3), "font.i", "true")
        .unwrap();
    model
        .set_columns_width(0, 3, 3, DEFAULT_COLUMN_WIDTH * 3.0)
        .unwrap();
    model.set_user_input(0, 2, 3, "0.07").unwrap();
    model
        .update_range_style(&cell(2, 3), "num_fmt", "0.0%")
        .unwrap();
    model.set_user_input(0, 1, 4, "right").unwrap();
    model
}

fn assert_row_inherited(model: &UserModel, row: i32) {
    for column in [1, 2, 3, 50] {
        let style = model.get_cell_style(0, row, column).unwrap();
        assert!(style.font.b, "row {row} column {column} not bold");
        assert_eq!(style.fill.color, Color::Rgb("#FFFF00".to_string()));
    }
    assert_eq!(model.get_cell_style(0, row, 3).unwrap().num_fmt, "#,##0.00");
    assert_eq!(
        model.get_row_height(0, row).unwrap(),
        DEFAULT_ROW_HEIGHT * 2.0
    );
}

/// A freshly inserted row: the source row's format, never its values.
fn assert_new_row(model: &UserModel, row: i32) {
    assert_row_inherited(model, row);
    assert_eq!(model.get_cell_content(0, row, 3).unwrap(), "");
}

fn assert_row_blank(model: &UserModel, row: i32) {
    for column in [1, 3, 50] {
        let style = model.get_cell_style(0, row, column).unwrap();
        assert!(!style.font.b);
        assert_eq!(style.fill.color, Color::None);
        assert_eq!(style.num_fmt, "general");
    }
    assert_eq!(model.get_row_height(0, row).unwrap(), DEFAULT_ROW_HEIGHT);
}

fn assert_column_inherited(model: &UserModel, column: i32) {
    for row in [1, 2, 100] {
        assert!(model.get_cell_style(0, row, column).unwrap().font.i);
    }
    assert_eq!(model.get_cell_style(0, 2, column).unwrap().num_fmt, "0.0%");
    assert_eq!(
        model.get_column_width(0, column).unwrap(),
        DEFAULT_COLUMN_WIDTH * 3.0
    );
}

/// A freshly inserted column: the source column's format, never its values.
fn assert_new_column(model: &UserModel, column: i32) {
    assert_column_inherited(model, column);
    assert_eq!(model.get_cell_content(0, 2, column).unwrap(), "");
}

fn assert_column_blank(model: &UserModel, column: i32) {
    for row in [1, 2, 100] {
        let style = model.get_cell_style(0, row, column).unwrap();
        assert!(!style.font.i);
        assert_eq!(style.num_fmt, "general");
    }
    assert_eq!(
        model.get_column_width(0, column).unwrap(),
        DEFAULT_COLUMN_WIDTH
    );
}

#[test]
fn inserted_row_takes_format_from_row_above() {
    let mut model = model_with_formatted_row();
    model.insert_rows(0, 4, 1).unwrap();

    assert_new_row(&model, 4);
    // The source row is untouched and the old row 4 moved down unformatted.
    assert_row_inherited(&model, 3);
    assert_eq!(model.get_cell_content(0, 3, 3).unwrap(), "1234.5");
    assert_eq!(model.get_cell_content(0, 5, 1).unwrap(), "below");
    assert_row_blank(&model, 5);
}

#[test]
fn inserting_several_rows_formats_all_of_them() {
    let mut model = model_with_formatted_row();
    model.insert_rows(0, 4, 3).unwrap();

    for row in 4..=6 {
        assert_new_row(&model, row);
    }
    assert_eq!(model.get_cell_content(0, 7, 1).unwrap(), "below");
    assert_row_blank(&model, 7);
}

#[test]
fn inserting_above_a_formatted_row_takes_the_unformatted_row_above() {
    // Inserting at row 3 pushes the formatted row down; the new row 3 copies
    // row 2, which has no format.
    let mut model = model_with_formatted_row();
    model.insert_rows(0, 3, 1).unwrap();
    assert_row_blank(&model, 3);
    assert_row_inherited(&model, 4);
    assert_eq!(model.get_cell_content(0, 4, 3).unwrap(), "1234.5");
}

#[test]
fn inserting_at_row_1_has_nothing_to_inherit() {
    let mut model = new_empty_user_model();
    model
        .update_range_style(&full_row(1), "font.b", "true")
        .unwrap();
    model
        .set_rows_height(0, 1, 1, DEFAULT_ROW_HEIGHT * 2.0)
        .unwrap();
    model.insert_rows(0, 1, 2).unwrap();

    assert_row_blank(&model, 1);
    assert_row_blank(&model, 2);
    assert!(model.get_cell_style(0, 3, 1).unwrap().font.b);
    assert_eq!(
        model.get_row_height(0, 3).unwrap(),
        DEFAULT_ROW_HEIGHT * 2.0
    );
}

#[test]
fn inserted_column_takes_format_from_column_to_the_left() {
    let mut model = model_with_formatted_column();
    model.insert_columns(0, 4, 1).unwrap();

    assert_new_column(&model, 4);
    assert_column_inherited(&model, 3);
    assert_eq!(model.get_cell_content(0, 2, 3).unwrap(), "0.07");
    assert_eq!(model.get_cell_content(0, 1, 5).unwrap(), "right");
    assert_column_blank(&model, 5);
}

#[test]
fn inserting_several_columns_formats_all_of_them() {
    let mut model = model_with_formatted_column();
    model.insert_columns(0, 4, 3).unwrap();
    for column in 4..=6 {
        assert_new_column(&model, column);
    }
    assert_eq!(model.get_cell_content(0, 1, 7).unwrap(), "right");
    assert_column_blank(&model, 7);
}

#[test]
fn inserting_at_column_a_has_nothing_to_inherit() {
    let mut model = new_empty_user_model();
    model
        .update_range_style(&full_column(1), "font.i", "true")
        .unwrap();
    model
        .set_columns_width(0, 1, 1, DEFAULT_COLUMN_WIDTH * 3.0)
        .unwrap();
    model.insert_columns(0, 1, 2).unwrap();

    assert_column_blank(&model, 1);
    assert_column_blank(&model, 2);
    assert!(model.get_cell_style(0, 5, 3).unwrap().font.i);
    assert_eq!(
        model.get_column_width(0, 3).unwrap(),
        DEFAULT_COLUMN_WIDTH * 3.0
    );
}

#[test]
fn row_insert_is_one_undo_step() {
    let mut model = model_with_formatted_row();
    let before = model.to_bytes();
    model.insert_rows(0, 4, 2).unwrap();
    let after = model.to_bytes();

    model.undo().unwrap();
    assert_eq!(model.get_cell_content(0, 4, 1).unwrap(), "below");
    assert_row_blank(&model, 4);
    assert_row_inherited(&model, 3);
    assert_eq!(model.to_bytes(), before);

    model.redo().unwrap();
    assert_new_row(&model, 4);
    assert_new_row(&model, 5);
    assert_eq!(model.get_cell_content(0, 6, 1).unwrap(), "below");
    assert_eq!(model.to_bytes(), after);
}

#[test]
fn column_insert_is_one_undo_step() {
    let mut model = model_with_formatted_column();
    let before = model.to_bytes();
    model.insert_columns(0, 4, 2).unwrap();
    let after = model.to_bytes();

    model.undo().unwrap();
    assert_eq!(model.get_cell_content(0, 1, 4).unwrap(), "right");
    assert_column_blank(&model, 4);
    assert_column_inherited(&model, 3);
    assert_eq!(model.to_bytes(), before);

    model.redo().unwrap();
    assert_new_column(&model, 4);
    assert_new_column(&model, 5);
    assert_eq!(model.to_bytes(), after);
}

/// The receiving model replays the browser's queue (insert, undo, redo) and
/// must end up byte-identical to the sender at every step.
fn assert_replay_identical(mut sender: UserModel, insert: impl Fn(&mut UserModel)) {
    let mut receiver = UserModel::from_bytes(&sender.to_bytes(), "en").unwrap();
    sender.flush_send_queue();

    insert(&mut sender);
    receiver
        .apply_external_diffs(&sender.flush_send_queue())
        .unwrap();
    assert_eq!(receiver.to_bytes(), sender.to_bytes());

    sender.undo().unwrap();
    receiver
        .apply_external_diffs(&sender.flush_send_queue())
        .unwrap();
    assert_eq!(receiver.to_bytes(), sender.to_bytes());

    sender.redo().unwrap();
    receiver
        .apply_external_diffs(&sender.flush_send_queue())
        .unwrap();
    assert_eq!(receiver.to_bytes(), sender.to_bytes());
}

#[test]
fn row_insert_replays_identically_via_diff_queue() {
    assert_replay_identical(model_with_formatted_row(), |m| {
        m.insert_rows(0, 4, 2).unwrap();
    });
}

#[test]
fn column_insert_replays_identically_via_diff_queue() {
    assert_replay_identical(model_with_formatted_column(), |m| {
        m.insert_columns(0, 4, 2).unwrap();
    });
}

#[test]
fn replayed_row_insert_carries_the_format() {
    let mut sender = model_with_formatted_row();
    let mut receiver = UserModel::from_bytes(&sender.to_bytes(), "en").unwrap();
    sender.flush_send_queue();
    sender.insert_rows(0, 4, 1).unwrap();
    receiver
        .apply_external_diffs(&sender.flush_send_queue())
        .unwrap();
    assert_new_row(&receiver, 4);
}

#[test]
fn delete_rows_undo_is_unaffected() {
    // Undoing a row deletion re-inserts rows through `Model::insert_rows` and
    // restores their own data; it must not pick up the row above's format.
    let mut model = model_with_formatted_row();
    let before = model.to_bytes();
    model.delete_rows(0, 4, 1).unwrap();
    model.undo().unwrap();
    assert_row_blank(&model, 4);
    assert_eq!(model.get_cell_content(0, 4, 1).unwrap(), "below");
    assert_eq!(model.to_bytes(), before);
}
