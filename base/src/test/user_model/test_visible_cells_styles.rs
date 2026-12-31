#![allow(clippy::unwrap_used)]

//! Styling and clearing a range only touches its visible cells

use crate::{
    autofilters::types::{AutoFilter, Filter, FilterColumn, FilterCondition},
    constants::{LAST_COLUMN, LAST_ROW},
    expressions::types::Area,
    test::user_model::util::new_empty_user_model,
    UserModel,
};

/// B2:E6
pub(crate) const RANGE: Area = Area {
    sheet: 0,
    row: 2,
    column: 2,
    width: 4,
    height: 5,
};

/// A model with a value in every cell of A1:F7, row 4 and column C hidden
pub(crate) fn sample_model<'a>() -> UserModel<'a> {
    let mut model = new_empty_user_model();
    for row in 1..=7 {
        for column in 1..=6 {
            model
                .set_user_input(0, row, column, &format!("{row}-{column}"))
                .unwrap();
        }
    }
    model.set_rows_hidden(0, 4, 4, true).unwrap();
    model.set_columns_hidden(0, 3, 3, true).unwrap();
    model
}

/// A1:F7, a string per row with a `#` in the cells that satisfy the condition
pub(crate) fn picture(
    model: &UserModel,
    condition: fn(&UserModel, i32, i32) -> bool,
) -> Vec<String> {
    (1..=7)
        .map(|row| {
            (1..=6)
                .map(|column| {
                    if condition(model, row, column) {
                        '#'
                    } else {
                        '.'
                    }
                })
                .collect()
        })
        .collect()
}

pub(crate) fn is_bold(model: &UserModel, row: i32, column: i32) -> bool {
    model.get_cell_style(0, row, column).unwrap().font.b
}

fn is_italic(model: &UserModel, row: i32, column: i32) -> bool {
    model.get_cell_style(0, row, column).unwrap().font.i
}

pub(crate) fn has_content(model: &UserModel, row: i32, column: i32) -> bool {
    !model.get_cell_content(0, row, column).unwrap().is_empty()
}

/// Sends the pending changes of `model` to `other`
pub(crate) fn sync(model: &mut UserModel, other: &mut UserModel) {
    let queue = model.flush_send_queue();
    other.apply_external_diffs(&queue).unwrap();
}

/// A copy of the sample model that follows it, but shows all its rows and columns.
/// Whatever reaches it should change the same cells as in the original.
pub(crate) fn follower<'a>(model: &mut UserModel) -> UserModel<'a> {
    let mut other = new_empty_user_model();
    sync(model, &mut other);
    other.set_rows_hidden(0, 1, 10, false).unwrap();
    other.set_columns_hidden(0, 1, 10, false).unwrap();
    other
}

const VISIBLE: [&str; 7] = [
    "......", ".#.##.", ".#.##.", "......", ".#.##.", ".#.##.", "......",
];
const NOTHING: [&str; 7] = ["......"; 7];
const EVERYTHING: [&str; 7] = ["######"; 7];
// everything but the visible cells of the range
const NOT_VISIBLE: [&str; 7] = [
    "######", "#.#..#", "#.#..#", "######", "#.#..#", "#.#..#", "######",
];

fn column_area(column: i32, width: i32) -> Area {
    Area {
        sheet: 0,
        row: 1,
        column,
        width,
        height: LAST_ROW,
    }
}

fn row_area(row: i32, height: i32) -> Area {
    Area {
        sheet: 0,
        row,
        column: 1,
        width: LAST_COLUMN,
        height,
    }
}

#[test]
fn style_range() {
    let mut model = sample_model();
    let mut other = follower(&mut model);

    model.update_range_style(&RANGE, "font.b", "true").unwrap();
    assert_eq!(picture(&model, is_bold), VISIBLE);

    model.undo().unwrap();
    assert_eq!(picture(&model, is_bold), NOTHING);
    model.redo().unwrap();
    assert_eq!(picture(&model, is_bold), VISIBLE);

    // showing the cells does not change them
    model.set_rows_hidden(0, 4, 4, false).unwrap();
    model.set_columns_hidden(0, 3, 3, false).unwrap();
    assert_eq!(picture(&model, is_bold), VISIBLE);

    sync(&mut model, &mut other);
    assert_eq!(picture(&other, is_bold), VISIBLE);
}

#[test]
fn style_range_without_hidden_cells() {
    let mut model = sample_model();
    model.set_rows_hidden(0, 4, 4, false).unwrap();
    model.set_columns_hidden(0, 3, 3, false).unwrap();
    model.update_range_style(&RANGE, "font.b", "true").unwrap();
    assert_eq!(
        picture(&model, is_bold),
        ["......", ".####.", ".####.", ".####.", ".####.", ".####.", "......"]
    );
}

#[test]
fn style_range_all_hidden() {
    let mut model = sample_model();
    let area = Area {
        sheet: 0,
        row: 4,
        column: 1,
        width: 6,
        height: 1,
    };
    model.update_range_style(&area, "font.b", "true").unwrap();
    assert_eq!(picture(&model, is_bold), NOTHING);
}

#[test]
fn style_full_columns() {
    let mut model = sample_model();
    // The hidden row has a style of its own
    model.set_rows_hidden(0, 4, 4, false).unwrap();
    model
        .update_range_style(&row_area(4, 1), "font.i", "true")
        .unwrap();
    model.set_rows_hidden(0, 4, 4, true).unwrap();
    // an empty hidden row
    model.set_rows_hidden(0, 20, 20, true).unwrap();
    let mut other = follower(&mut model);

    // Columns B:E
    model
        .update_range_style(&column_area(2, 4), "font.b", "true")
        .unwrap();
    let expected = [
        ".#.##.", ".#.##.", ".#.##.", "......", ".#.##.", ".#.##.", ".#.##.",
    ];
    assert_eq!(picture(&model, is_bold), expected);
    // empty cells, in visible and hidden rows and columns
    assert!(is_bold(&model, 100, 2));
    assert!(!is_bold(&model, 20, 2));
    assert!(!is_bold(&model, 100, 3));
    // The hidden row keeps its style
    assert!(is_italic(&model, 4, 2));
    assert!(is_italic(&model, 4, 30));
    assert!(!is_italic(&model, 5, 2));

    model.undo().unwrap();
    assert_eq!(picture(&model, is_bold), NOTHING);
    assert!(!is_bold(&model, 100, 2));
    assert!(is_italic(&model, 4, 2));
    // the cell that kept the style of the hidden row is gone
    assert_eq!(model.get_model().get_cell_style_or_none(0, 20, 2), Ok(None));

    model.redo().unwrap();
    assert_eq!(picture(&model, is_bold), expected);
    assert!(is_bold(&model, 100, 2));
    assert!(!is_bold(&model, 20, 2));

    sync(&mut model, &mut other);
    assert_eq!(picture(&other, is_bold), expected);
    assert!(is_bold(&other, 100, 2));
    assert!(!is_bold(&other, 20, 2));
    assert!(!is_bold(&other, 100, 3));
}

#[test]
fn style_full_rows() {
    let mut model = sample_model();
    // The hidden column has a style of its own
    model.set_columns_hidden(0, 3, 3, false).unwrap();
    model
        .update_range_style(&column_area(3, 1), "font.i", "true")
        .unwrap();
    model.set_columns_hidden(0, 3, 3, true).unwrap();
    // an empty hidden column
    model.set_columns_hidden(0, 20, 21, true).unwrap();
    let mut other = follower(&mut model);

    // Rows 2:6
    model
        .update_range_style(&row_area(2, 5), "font.b", "true")
        .unwrap();
    let expected = [
        "......", "##.###", "##.###", "......", "##.###", "##.###", "......",
    ];
    assert_eq!(picture(&model, is_bold), expected);
    assert!(is_bold(&model, 2, 100));
    assert!(!is_bold(&model, 2, 20));
    assert!(!is_bold(&model, 2, 21));
    assert!(!is_bold(&model, 4, 100));
    // The hidden column keeps its style
    assert!(is_italic(&model, 2, 3));
    assert!(is_italic(&model, 300, 3));

    model.undo().unwrap();
    assert_eq!(picture(&model, is_bold), NOTHING);
    assert!(!is_bold(&model, 2, 100));
    assert_eq!(model.get_model().get_cell_style_or_none(0, 2, 20), Ok(None));

    model.redo().unwrap();
    assert_eq!(picture(&model, is_bold), expected);

    sync(&mut model, &mut other);
    assert_eq!(picture(&other, is_bold), expected);
    assert!(is_bold(&other, 2, 100));
    assert!(!is_bold(&other, 2, 20));
}

// A model like the sample where all the cells are bold
fn bold_model<'a>(by_columns: bool, by_rows: bool) -> UserModel<'a> {
    let mut model = sample_model();
    model.set_rows_hidden(0, 4, 4, false).unwrap();
    model.set_columns_hidden(0, 3, 3, false).unwrap();
    let area = if by_columns {
        column_area(1, 6)
    } else if by_rows {
        row_area(1, 7)
    } else {
        Area {
            sheet: 0,
            row: 1,
            column: 1,
            width: 6,
            height: 7,
        }
    };
    model.update_range_style(&area, "font.b", "true").unwrap();
    model.set_rows_hidden(0, 4, 4, true).unwrap();
    model.set_columns_hidden(0, 3, 3, true).unwrap();
    model
}

#[test]
fn clear_formatting_range() {
    let mut model = bold_model(false, false);
    let mut other = follower(&mut model);
    assert_eq!(picture(&model, is_bold), EVERYTHING);

    model.range_clear_formatting(&RANGE).unwrap();
    assert_eq!(picture(&model, is_bold), NOT_VISIBLE);
    model.undo().unwrap();
    assert_eq!(picture(&model, is_bold), EVERYTHING);
    model.redo().unwrap();
    assert_eq!(picture(&model, is_bold), NOT_VISIBLE);

    sync(&mut model, &mut other);
    assert_eq!(picture(&other, is_bold), NOT_VISIBLE);
}

#[test]
fn clear_formatting_full_columns() {
    let mut model = bold_model(true, false);
    model.set_rows_hidden(0, 20, 20, true).unwrap();
    let mut other = follower(&mut model);

    // Columns B:E
    model.range_clear_formatting(&column_area(2, 4)).unwrap();
    let expected = [
        "#.#..#", "#.#..#", "#.#..#", "######", "#.#..#", "#.#..#", "#.#..#",
    ];
    assert_eq!(picture(&model, is_bold), expected);
    assert!(!is_bold(&model, 100, 2));
    // empty cells in a hidden row and a hidden column
    assert!(is_bold(&model, 20, 2));
    assert!(is_bold(&model, 100, 3));

    model.undo().unwrap();
    assert_eq!(picture(&model, is_bold), EVERYTHING);
    assert!(is_bold(&model, 100, 2));
    assert_eq!(model.get_model().get_cell_style_or_none(0, 20, 2), Ok(None));
    model.redo().unwrap();
    assert_eq!(picture(&model, is_bold), expected);
    assert!(is_bold(&model, 20, 2));

    sync(&mut model, &mut other);
    assert_eq!(picture(&other, is_bold), expected);
    assert!(is_bold(&other, 20, 2));
    assert!(!is_bold(&other, 100, 2));
}

#[test]
fn clear_formatting_full_rows() {
    let mut model = bold_model(false, true);
    model.set_columns_hidden(0, 20, 20, true).unwrap();
    let mut other = follower(&mut model);

    // Rows 2:6
    model.range_clear_formatting(&row_area(2, 5)).unwrap();
    let expected = [
        "######", "..#...", "..#...", "######", "..#...", "..#...", "######",
    ];
    assert_eq!(picture(&model, is_bold), expected);
    assert!(!is_bold(&model, 2, 100));
    // empty cells in a hidden column and a hidden row
    assert!(is_bold(&model, 2, 20));
    assert!(is_bold(&model, 4, 100));

    model.undo().unwrap();
    assert_eq!(picture(&model, is_bold), EVERYTHING);
    assert!(is_bold(&model, 2, 100));
    assert_eq!(model.get_model().get_cell_style_or_none(0, 2, 20), Ok(None));
    model.redo().unwrap();
    assert_eq!(picture(&model, is_bold), expected);

    sync(&mut model, &mut other);
    assert_eq!(picture(&other, is_bold), expected);
    assert!(is_bold(&other, 2, 20));
    assert!(!is_bold(&other, 2, 100));
}

#[test]
fn clear_contents() {
    let mut model = sample_model();
    let mut other = follower(&mut model);

    model.range_clear_contents(&RANGE).unwrap();
    assert_eq!(picture(&model, has_content), NOT_VISIBLE);
    assert_eq!(model.get_cell_content(0, 4, 3), Ok("4-3".to_string()));
    model.undo().unwrap();
    assert_eq!(picture(&model, has_content), EVERYTHING);
    assert_eq!(model.get_cell_content(0, 5, 4), Ok("5-4".to_string()));
    model.redo().unwrap();
    assert_eq!(picture(&model, has_content), NOT_VISIBLE);

    sync(&mut model, &mut other);
    assert_eq!(picture(&other, has_content), NOT_VISIBLE);
}

#[test]
fn clear_all() {
    let mut model = bold_model(false, false);
    let mut other = follower(&mut model);

    model.range_clear_all(&RANGE).unwrap();
    assert_eq!(picture(&model, has_content), NOT_VISIBLE);
    assert_eq!(picture(&model, is_bold), NOT_VISIBLE);
    model.undo().unwrap();
    assert_eq!(picture(&model, has_content), EVERYTHING);
    assert_eq!(picture(&model, is_bold), EVERYTHING);
    model.redo().unwrap();
    assert_eq!(picture(&model, has_content), NOT_VISIBLE);
    assert_eq!(picture(&model, is_bold), NOT_VISIBLE);

    sync(&mut model, &mut other);
    assert_eq!(picture(&other, has_content), NOT_VISIBLE);
    assert_eq!(picture(&other, is_bold), NOT_VISIBLE);
}

#[test]
fn clear_keeps_links_in_hidden_cells() {
    let mut model = sample_model();
    for (row, column) in [(4, 2), (2, 3), (5, 5)] {
        model.set_rows_hidden(0, 4, 4, false).unwrap();
        model.set_columns_hidden(0, 3, 3, false).unwrap();
        model
            .set_user_input(0, row, column, "https://example.com")
            .unwrap();
    }
    model.set_rows_hidden(0, 4, 4, true).unwrap();
    model.set_columns_hidden(0, 3, 3, true).unwrap();
    let links = |model: &UserModel| -> Vec<bool> {
        [(4, 2), (2, 3), (5, 5)]
            .iter()
            .map(|&(row, column)| {
                model
                    .get_model()
                    .get_cell_link(0, row, column)
                    .unwrap()
                    .is_some()
            })
            .collect()
    };
    assert_eq!(links(&model), [true, true, true]);
    model.range_clear_contents(&RANGE).unwrap();
    assert_eq!(links(&model), [true, true, false]);
    model.undo().unwrap();
    assert_eq!(links(&model), [true, true, true]);
    model.redo().unwrap();
    assert_eq!(links(&model), [true, true, false]);
}

#[test]
fn clear_is_all_or_nothing() {
    let mut model = sample_model();
    // An array formula in D5:D7 sticks out of the range, below the hidden row
    model
        .range_clear_contents(&Area {
            sheet: 0,
            row: 5,
            column: 4,
            width: 1,
            height: 3,
        })
        .unwrap();
    model
        .set_user_array_formula(0, 5, 4, 1, 3, "=A1:A3")
        .unwrap();
    let before = picture(&model, has_content);

    assert!(model.range_clear_contents(&RANGE).is_err());
    assert_eq!(picture(&model, has_content), before);
    assert!(model.range_clear_all(&RANGE).is_err());
    assert_eq!(picture(&model, has_content), before);
}

#[test]
fn rows_hidden_by_a_filter() {
    let mut model = sample_model();
    model.set_rows_hidden(0, 4, 4, false).unwrap();
    model.set_columns_hidden(0, 3, 3, false).unwrap();
    // A is 1, 2,... 7 and the filter leaves out rows 5 and 6
    for row in 2..=7 {
        model.set_user_input(0, row, 1, &row.to_string()).unwrap();
    }
    model
        .set_auto_filter(
            0,
            AutoFilter {
                range: "A1:F7".to_string(),
                sort: None,
                columns: vec![FilterColumn {
                    column: 0,
                    filter: Filter::Custom {
                        and: true,
                        conditions: vec![
                            FilterCondition::NumberNotEquals(5.0),
                            FilterCondition::NumberNotEquals(6.0),
                        ],
                    },
                }],
            },
        )
        .unwrap();
    // and row 3 is hidden by hand
    model.set_rows_hidden(0, 3, 3, true).unwrap();

    let expected = [
        "......", ".####.", "......", ".####.", "......", "......", "......",
    ];
    model.update_range_style(&RANGE, "font.b", "true").unwrap();
    assert_eq!(picture(&model, is_bold), expected);
    model.undo().unwrap();
    assert_eq!(picture(&model, is_bold), NOTHING);
    model.redo().unwrap();
    assert_eq!(picture(&model, is_bold), expected);

    model.range_clear_contents(&RANGE).unwrap();
    assert_eq!(
        picture(&model, has_content),
        ["######", "#....#", "######", "#....#", "######", "######", "######"]
    );
}
