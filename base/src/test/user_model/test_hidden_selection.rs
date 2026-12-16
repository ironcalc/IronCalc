#![allow(clippy::unwrap_used)]

use crate::autofilters::types::{
    AutoFilter, Filter, FilterColumn, FilterCondition, FilterOperator,
};
use crate::constants::{LAST_COLUMN, LAST_ROW};
use crate::expressions::types::Area;
use crate::test::user_model::util::new_empty_user_model;
use crate::UserModel;

// A1:A6 with a header and 1..5. Rows with values up to `value` get hidden.
fn greater_than(value: i32) -> AutoFilter {
    AutoFilter {
        range: "A1:A6".to_string(),
        sort: None,
        columns: vec![FilterColumn {
            column: 0,
            filter: Filter::Custom {
                and: false,
                conditions: vec![FilterCondition {
                    operator: FilterOperator::GreaterThan,
                    value: value.to_string(),
                }],
            },
        }],
    }
}

fn model_with_data<'a>() -> UserModel<'a> {
    let mut model = new_empty_user_model();
    model.set_user_input(0, 1, 1, "Value").unwrap();
    for row in 2..=6 {
        let value = (row - 1).to_string();
        model.set_user_input(0, row, 1, &value).unwrap();
    }
    model
}

// The selected cell and range
fn selection(model: &UserModel) -> (i32, i32, [i32; 4]) {
    let view = model.get_selected_view();
    (view.row, view.column, view.range)
}

#[test]
fn filter_hides_selected_cell() {
    let mut model = model_with_data();
    model.set_selected_cell(3, 2).unwrap();
    // hides rows 2 and 3
    model.set_auto_filter(0, greater_than(2)).unwrap();
    assert_eq!(selection(&model), (4, 2, [4, 2, 4, 2]));

    // It stays there if we undo, and moves again if we redo
    model.undo().unwrap();
    assert_eq!(selection(&model), (4, 2, [4, 2, 4, 2]));
    model.set_selected_cell(2, 1).unwrap();
    model.redo().unwrap();
    assert_eq!(selection(&model), (4, 1, [4, 1, 4, 1]));
}

#[test]
fn filter_does_not_hide_selected_cell() {
    let mut model = model_with_data();
    model.set_selected_cell(5, 1).unwrap();
    model.set_selected_range(2, 1, 5, 2).unwrap();
    model.set_auto_filter(0, greater_than(2)).unwrap();
    assert_eq!(selection(&model), (5, 1, [2, 1, 5, 2]));
}

#[test]
fn filter_hides_part_of_the_range() {
    let mut model = model_with_data();
    model.set_selected_cell(2, 1).unwrap();
    model.set_selected_range(2, 1, 5, 2).unwrap();
    model.set_auto_filter(0, greater_than(2)).unwrap();
    assert_eq!(selection(&model), (4, 1, [2, 1, 5, 2]));
}

#[test]
fn filter_hides_the_whole_range() {
    let mut model = model_with_data();
    model.set_selected_cell(2, 1).unwrap();
    model.set_selected_range(2, 1, 3, 2).unwrap();
    model.set_auto_filter(0, greater_than(2)).unwrap();
    assert_eq!(selection(&model), (4, 1, [4, 1, 4, 1]));
}

#[test]
fn external_filter() {
    let mut model = model_with_data();
    let mut other = model_with_data();
    model.flush_send_queue();
    other.set_selected_cell(3, 2).unwrap();
    model.set_auto_filter(0, greater_than(2)).unwrap();
    other
        .apply_external_diffs(&model.flush_send_queue())
        .unwrap();
    assert_eq!(selection(&other), (4, 2, [4, 2, 4, 2]));
}

#[test]
fn merged_cell() {
    let mut model = model_with_data();
    // B3:B4
    model
        .merge_cells(&Area {
            sheet: 0,
            row: 3,
            column: 2,
            width: 1,
            height: 2,
        })
        .unwrap();
    model.set_selected_cell(3, 2).unwrap();
    // Row 4 is still visible
    model.set_auto_filter(0, greater_than(2)).unwrap();
    assert_eq!(selection(&model), (3, 2, [3, 2, 4, 2]));
    // The whole merged cell is hidden
    model.set_auto_filter(0, greater_than(3)).unwrap();
    assert_eq!(selection(&model), (5, 2, [5, 2, 5, 2]));
}

#[test]
fn hide_rows_and_columns() {
    let mut model = new_empty_user_model();
    model.set_rows_hidden(0, 1, 2, true).unwrap();
    assert_eq!(selection(&model), (3, 1, [3, 1, 3, LAST_COLUMN]));
    // The selected cell is not in the hidden rows
    model.set_columns_hidden(0, 1, 1, true).unwrap();
    assert_eq!(selection(&model), (3, 2, [1, 2, LAST_ROW, 2]));
    model.set_rows_hidden(0, 3, 3, true).unwrap();
    assert_eq!(selection(&model), (4, 2, [4, 1, 4, LAST_COLUMN]));
}

#[test]
fn hide_up_to_the_last() {
    let mut model = new_empty_user_model();
    model.set_columns_hidden(0, 5, LAST_COLUMN, true).unwrap();
    assert_eq!(selection(&model), (1, 4, [1, 4, LAST_ROW, 4]));
    model
        .set_rows_hidden(0, LAST_ROW - 1, LAST_ROW, true)
        .unwrap();
    let row = LAST_ROW - 2;
    assert_eq!(selection(&model), (row, 1, [row, 1, row, LAST_COLUMN]));
    // They can be undone
    model.undo().unwrap();
    model.undo().unwrap();
    assert!(!model.get_model().is_column_hidden(0, 5).unwrap());
    assert!(!model.get_model().is_row_hidden(0, LAST_ROW).unwrap());
}

#[test]
fn hide_all_columns() {
    let mut model = new_empty_user_model();
    model.set_columns_hidden(0, 1, LAST_COLUMN, true).unwrap();
    assert_eq!(selection(&model), (1, 1, [1, 1, LAST_ROW, 1]));
}

#[test]
fn next_row_is_merged_with_a_previous_one() {
    let mut model = new_empty_user_model();
    // A1:A3
    model
        .merge_cells(&Area {
            sheet: 0,
            row: 1,
            column: 1,
            width: 1,
            height: 3,
        })
        .unwrap();
    model.set_rows_hidden(0, 2, 2, true).unwrap();
    assert_eq!(selection(&model), (1, 1, [1, 1, 3, 1]));
    model.undo().unwrap();
    assert!(!model.get_model().is_row_hidden(0, 2).unwrap());
}
