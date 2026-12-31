#![allow(clippy::unwrap_used)]

use crate::{
    constants::{LAST_COLUMN, LAST_ROW},
    expressions::types::Area,
    test::user_model::util::new_empty_user_model,
    user_model::visible_cells::expand_runs,
};

#[test]
fn nothing_hidden() {
    let model = new_empty_user_model();
    assert_eq!(model.visible_rows(0, 3, 9).unwrap(), vec![(3, 9)]);
    assert_eq!(model.visible_columns(0, 3, 9).unwrap(), vec![(3, 9)]);
    assert_eq!(
        model.visible_rows(0, 1, LAST_ROW).unwrap(),
        vec![(1, LAST_ROW)]
    );
    assert_eq!(
        model.visible_columns(0, 1, LAST_COLUMN).unwrap(),
        vec![(1, LAST_COLUMN)]
    );
}

#[test]
fn hidden_in_the_middle() {
    let mut model = new_empty_user_model();
    model.set_rows_hidden(0, 5, 6, true).unwrap();
    model.set_rows_hidden(0, 8, 8, true).unwrap();
    model.set_columns_hidden(0, 4, 4, true).unwrap();
    assert_eq!(
        model.visible_rows(0, 3, 10).unwrap(),
        vec![(3, 4), (7, 7), (9, 10)]
    );
    assert_eq!(
        model.visible_columns(0, 2, 6).unwrap(),
        vec![(2, 3), (5, 6)]
    );
    assert_eq!(
        expand_runs(&model.visible_rows(0, 3, 10).unwrap()),
        vec![3, 4, 7, 9, 10]
    );
    // rows that were hidden and are shown again count as visible
    model.set_rows_hidden(0, 5, 6, false).unwrap();
    assert_eq!(model.visible_rows(0, 3, 10).unwrap(), vec![(3, 7), (9, 10)]);
}

#[test]
fn hidden_at_the_edges() {
    let mut model = new_empty_user_model();
    model.set_rows_hidden(0, 1, 3, true).unwrap();
    model.set_rows_hidden(0, 10, 12, true).unwrap();
    model.set_columns_hidden(0, 1, 2, true).unwrap();
    model.set_columns_hidden(0, 6, 9, true).unwrap();
    // the hidden rows and columns stick out of the range
    assert_eq!(model.visible_rows(0, 2, 11).unwrap(), vec![(4, 9)]);
    assert_eq!(model.visible_columns(0, 2, 7).unwrap(), vec![(3, 5)]);
    // or are exactly its ends
    assert_eq!(model.visible_rows(0, 3, 10).unwrap(), vec![(4, 9)]);
    assert_eq!(model.visible_columns(0, 2, 6).unwrap(), vec![(3, 5)]);
    // or are out of it
    assert_eq!(model.visible_rows(0, 4, 9).unwrap(), vec![(4, 9)]);
    assert_eq!(model.visible_columns(0, 3, 5).unwrap(), vec![(3, 5)]);
}

#[test]
fn everything_hidden() {
    let mut model = new_empty_user_model();
    model.set_rows_hidden(0, 4, 8, true).unwrap();
    model.set_columns_hidden(0, 4, 8, true).unwrap();
    assert!(model.visible_rows(0, 5, 7).unwrap().is_empty());
    assert!(model.visible_columns(0, 5, 7).unwrap().is_empty());
    assert!(model.visible_rows(0, 4, 8).unwrap().is_empty());
    assert!(model.visible_columns(0, 4, 8).unwrap().is_empty());
}

#[test]
fn full_rows_and_columns() {
    let mut model = new_empty_user_model();
    model.set_rows_hidden(0, 5, 5, true).unwrap();
    model.set_columns_hidden(0, 3, 3, true).unwrap();
    assert_eq!(
        model.visible_rows(0, 1, LAST_ROW).unwrap(),
        vec![(1, 4), (6, LAST_ROW)]
    );
    assert_eq!(
        model.visible_columns(0, 1, LAST_COLUMN).unwrap(),
        vec![(1, 2), (4, LAST_COLUMN)]
    );
}

#[test]
fn areas() {
    let mut model = new_empty_user_model();
    let area = Area {
        sheet: 0,
        row: 2,
        column: 2,
        width: 4,
        height: 5,
    };
    let as_tuples = |areas: Vec<Area>| -> Vec<(i32, i32, i32, i32)> {
        areas
            .iter()
            .map(|a| (a.row, a.column, a.width, a.height))
            .collect()
    };
    // B2:E6 as it is
    assert_eq!(
        as_tuples(model.visible_areas(&area).unwrap()),
        vec![(2, 2, 4, 5)]
    );
    // row 4 and column C are hidden
    model.set_rows_hidden(0, 4, 4, true).unwrap();
    model.set_columns_hidden(0, 3, 3, true).unwrap();
    assert_eq!(
        as_tuples(model.visible_areas(&area).unwrap()),
        vec![(2, 2, 1, 2), (2, 4, 2, 2), (5, 2, 1, 2), (5, 4, 2, 2)]
    );
    // nothing to see
    model.set_columns_hidden(0, 2, 5, true).unwrap();
    assert!(model.visible_areas(&area).unwrap().is_empty());
}

#[test]
fn undo_redo() {
    let mut model = new_empty_user_model();
    model.set_rows_hidden(0, 3, 3, true).unwrap();
    model.undo().unwrap();
    assert_eq!(model.visible_rows(0, 1, 5).unwrap(), vec![(1, 5)]);
    model.redo().unwrap();
    assert_eq!(model.visible_rows(0, 1, 5).unwrap(), vec![(1, 2), (4, 5)]);
}
