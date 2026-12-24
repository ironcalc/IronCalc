#![allow(clippy::unwrap_used)]

use crate::test::util::new_empty_model;
use crate::types::Row;
use crate::UserModel;

// Rows are kept in order and looked up by binary search, and so are column ranges: changing many at once no longer
// costs the square of their number.

#[test]
fn rows_set_in_any_order_are_found() {
    let mut model = UserModel::from_model(new_empty_model());
    for row in [50, 3, 1000, 7, 51, 2] {
        model.set_rows_height(0, row, row, row as f64).unwrap();
    }
    model.set_rows_hidden(0, 7, 7, true).unwrap();
    for row in [50, 3, 1000, 51, 2] {
        assert_eq!(model.get_row_height(0, row), Ok(row as f64));
    }
    assert_eq!(model.get_row_height(0, 7), Ok(0.0));
    assert_eq!(
        model.get_row_height(0, 4),
        Ok(crate::constants::DEFAULT_ROW_HEIGHT)
    );
    let rows: Vec<i32> = model
        .get_model()
        .workbook
        .worksheet(0)
        .unwrap()
        .rows
        .iter()
        .map(|r| r.r)
        .collect();
    assert_eq!(rows, vec![2, 3, 7, 50, 51, 1000]);
}

#[test]
fn many_rows_at_once() {
    let mut model = UserModel::from_model(new_empty_model());
    model.set_rows_height(0, 1, 1_048_576, 30.0).unwrap();
    model.set_rows_hidden(0, 2, 500_000, true).unwrap();
    assert_eq!(model.get_row_height(0, 1_048_576), Ok(30.0));
    assert_eq!(model.get_row_height(0, 400_000), Ok(0.0));
    let mut other = UserModel::from_model(new_empty_model());
    other
        .apply_external_diffs(&model.flush_send_queue())
        .unwrap();
    assert_eq!(other.get_row_height(0, 1), Ok(30.0));
    assert_eq!(other.get_row_height(0, 2), Ok(0.0));
    model.undo().unwrap();
    assert_eq!(model.get_row_height(0, 400_000), Ok(30.0));
}

#[test]
fn rows_from_a_file_in_any_order_keep_the_first_of_a_row() {
    let mut model = new_empty_model();
    let row = |r: i32, height: f64| Row {
        r,
        height,
        custom_format: false,
        custom_height: true,
        s: 0,
        hidden: false,
    };
    model.workbook.worksheets[0].rows =
        vec![row(9, 40.0), row(2, 20.0), row(9, 99.0), row(5, 30.0)];
    let model = crate::Model::from_workbook(model.workbook, "en").unwrap();
    let heights: Vec<(i32, f64)> = model
        .workbook
        .worksheet(0)
        .unwrap()
        .rows
        .iter()
        .map(|r| (r.r, r.height))
        .collect();
    assert_eq!(heights, vec![(2, 20.0), (5, 30.0), (9, 40.0)]);
}

#[test]
fn every_column_styled_and_sized_one_by_one() {
    let mut model = UserModel::from_model(new_empty_model());
    model.set_user_input(0, 3, 4, "x").unwrap();
    for column in (1..=16_384).rev().step_by(3) {
        model.set_columns_width(0, column, column, 20.0).unwrap();
    }
    let all = crate::expressions::types::Area {
        sheet: 0,
        row: 1,
        column: 1,
        width: 16_384,
        height: 1_048_576,
    };
    model.update_range_style(&all, "font.b", "true").unwrap();
    assert!(model.get_cell_style(0, 3, 4).unwrap().font.b);
    assert!(model.get_cell_style(0, 900, 16_000).unwrap().font.b);
    assert_eq!(model.get_column_width(0, 16_384), Ok(20.0));
    assert_eq!(
        model.get_column_width(0, 16_383),
        Ok(crate::constants::DEFAULT_COLUMN_WIDTH)
    );
    let cols = &model.get_model().workbook.worksheet(0).unwrap().cols;
    assert!(
        cols.windows(2).all(|w| w[0].max < w[1].min),
        "column ranges stay in order"
    );
}

#[test]
fn clearing_whole_columns_and_the_whole_sheet_takes_every_format() {
    let mut model = UserModel::from_model(new_empty_model());
    for row in 1..=30 {
        model.set_user_input(0, row, (row % 5) + 1, "x").unwrap();
    }
    let area = |row, column, width, height| crate::expressions::types::Area {
        sheet: 0,
        row,
        column,
        width,
        height,
    };
    model
        .update_range_style(&area(1, 1, 6, 30), "font.b", "true")
        .unwrap();
    model
        .update_range_style(&area(7, 1, 16_384, 1), "font.i", "true")
        .unwrap();
    model
        .update_range_style(&area(1, 3, 1, 1_048_576), "fill.color", "#FF0000")
        .unwrap();
    model
        .range_clear_formatting(&area(1, 1, 16_384, 1_048_576))
        .unwrap();
    for (row, column) in [(1, 1), (2, 3), (7, 9), (7, 3), (500, 3), (30, 6)] {
        let st = model.get_cell_style(0, row, column).unwrap();
        assert!(
            !st.font.b && !st.font.i && st.fill == crate::types::Fill::default(),
            "({row}, {column}) still formatted"
        );
    }
    model.undo().unwrap();
    assert!(model.get_cell_style(0, 2, 3).unwrap().font.b);
    assert!(model.get_cell_style(0, 7, 9).unwrap().font.i);
    assert!(model.get_cell_style(0, 500, 3).unwrap().fill != crate::types::Fill::default());
}
