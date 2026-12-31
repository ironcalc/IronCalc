#![allow(clippy::unwrap_used)]

//! The fill handle and the format painter only read and write visible cells

use crate::{
    expressions::types::Area,
    test::user_model::{
        test_visible_cells_styles::{follower, is_bold, picture, sample_model, sync},
        util::new_empty_user_model,
    },
    UserModel,
};

/// The content of the cells in the row, empty cells are a `.`
fn row_contents(model: &UserModel, row: i32, columns: (i32, i32)) -> String {
    (columns.0..=columns.1)
        .map(|column| {
            let content = model.get_cell_content(0, row, column).unwrap();
            if content.is_empty() {
                ".".to_string()
            } else {
                content
            }
        })
        .collect::<Vec<String>>()
        .join(" ")
}

/// The content of the cells in the column, empty cells are a `.`
fn column_contents(model: &UserModel, column: i32, rows: (i32, i32)) -> String {
    (rows.0..=rows.1)
        .map(|row| {
            let content = model.get_cell_content(0, row, column).unwrap();
            if content.is_empty() {
                ".".to_string()
            } else {
                content
            }
        })
        .collect::<Vec<String>>()
        .join(" ")
}

fn area(row: i32, column: i32, width: i32, height: i32) -> Area {
    Area {
        sheet: 0,
        row,
        column,
        width,
        height,
    }
}

#[test]
fn fill_down_skips_hidden_rows() {
    let mut model = new_empty_user_model();
    model.set_user_input(0, 1, 1, "1").unwrap();
    model.set_user_input(0, 2, 1, "2").unwrap();
    model.set_user_input(0, 4, 1, "x").unwrap();
    model.set_rows_hidden(0, 4, 4, true).unwrap();
    let mut other = new_empty_user_model();
    sync(&mut model, &mut other);
    other.set_rows_hidden(0, 4, 4, false).unwrap();

    // A1:A2 to A6
    model.auto_fill_rows(&area(1, 1, 1, 2), 6).unwrap();
    assert_eq!(column_contents(&model, 1, (1, 7)), "1 2 3 x 4 5 .");
    model.undo().unwrap();
    assert_eq!(column_contents(&model, 1, (1, 7)), "1 2 . x . . .");
    model.redo().unwrap();
    assert_eq!(column_contents(&model, 1, (1, 7)), "1 2 3 x 4 5 .");

    sync(&mut model, &mut other);
    assert_eq!(column_contents(&other, 1, (1, 7)), "1 2 3 x 4 5 .");
}

#[test]
fn fill_up_skips_hidden_rows() {
    let mut model = new_empty_user_model();
    model.set_user_input(0, 6, 1, "10").unwrap();
    model.set_user_input(0, 7, 1, "11").unwrap();
    model.set_user_input(0, 4, 1, "x").unwrap();
    model.set_rows_hidden(0, 4, 4, true).unwrap();

    // A6:A7 up to A2
    model.auto_fill_rows(&area(6, 1, 1, 2), 2).unwrap();
    assert_eq!(column_contents(&model, 1, (1, 7)), ". 7 8 x 9 10 11");
    model.undo().unwrap();
    assert_eq!(column_contents(&model, 1, (1, 7)), ". . . x . 10 11");
    model.redo().unwrap();
    assert_eq!(column_contents(&model, 1, (1, 7)), ". 7 8 x 9 10 11");
}

#[test]
fn hidden_rows_are_not_part_of_the_source() {
    let mut model = new_empty_user_model();
    model.set_user_input(0, 1, 1, "1").unwrap();
    model.set_user_input(0, 2, 1, "100").unwrap();
    model.set_user_input(0, 3, 1, "2").unwrap();
    model.set_rows_hidden(0, 2, 2, true).unwrap();

    // A1:A3 to A6: the series is 1, 2
    model.auto_fill_rows(&area(1, 1, 1, 3), 6).unwrap();
    assert_eq!(column_contents(&model, 1, (1, 6)), "1 100 2 3 4 5");

    // Text repeats, without the hidden one
    let mut model = new_empty_user_model();
    model.set_user_input(0, 1, 1, "a").unwrap();
    model.set_user_input(0, 2, 1, "hidden").unwrap();
    model.set_user_input(0, 3, 1, "b").unwrap();
    model.set_rows_hidden(0, 2, 2, true).unwrap();
    model.auto_fill_rows(&area(1, 1, 1, 3), 7).unwrap();
    assert_eq!(column_contents(&model, 1, (1, 7)), "a hidden b a b a b");
    // and upwards from A6:A7 (a, b) with nothing hidden in the way
    model.set_rows_hidden(0, 5, 5, true).unwrap();
    model.auto_fill_rows(&area(6, 1, 1, 2), 3).unwrap();
    assert_eq!(column_contents(&model, 1, (1, 7)), "a hidden a b b a b");
}

#[test]
fn formulas_shift_by_the_offset_of_each_cell() {
    let mut model = new_empty_user_model();
    model.set_user_input(0, 1, 2, "=A1*2").unwrap();
    model.set_rows_hidden(0, 3, 3, true).unwrap();
    // B1 to B5
    model.auto_fill_rows(&area(1, 2, 1, 1), 5).unwrap();
    assert_eq!(
        column_contents(&model, 2, (1, 5)),
        "=A1*2 =A2*2 . =A4*2 =A5*2"
    );

    let mut model = new_empty_user_model();
    model.set_user_input(0, 2, 1, "=A1*2").unwrap();
    model.set_columns_hidden(0, 3, 3, true).unwrap();
    // A2 to E2
    model.auto_fill_columns(&area(2, 1, 1, 1), 5).unwrap();
    assert_eq!(row_contents(&model, 2, (1, 5)), "=A1*2 =B1*2 . =D1*2 =E1*2");
}

#[test]
fn fill_rows_skips_hidden_columns() {
    let mut model = new_empty_user_model();
    for column in 1..=3 {
        model.set_user_input(0, 1, column, "a").unwrap();
    }
    model.set_user_input(0, 2, 2, "x").unwrap();
    model.set_columns_hidden(0, 2, 2, true).unwrap();
    // A1:C1 to row 3
    model.auto_fill_rows(&area(1, 1, 3, 1), 3).unwrap();
    assert_eq!(row_contents(&model, 2, (1, 4)), "a x a .");
    assert_eq!(row_contents(&model, 3, (1, 4)), "a . a .");
    model.undo().unwrap();
    assert_eq!(row_contents(&model, 2, (1, 4)), ". x . .");
    assert_eq!(row_contents(&model, 3, (1, 4)), ". . . .");
    model.redo().unwrap();
    assert_eq!(row_contents(&model, 2, (1, 4)), "a x a .");
}

#[test]
fn fill_right_skips_hidden_columns() {
    let mut model = new_empty_user_model();
    model.set_user_input(0, 1, 1, "1").unwrap();
    model.set_user_input(0, 1, 2, "2").unwrap();
    model.set_user_input(0, 1, 4, "x").unwrap();
    model.set_columns_hidden(0, 4, 4, true).unwrap();
    let mut other = new_empty_user_model();
    sync(&mut model, &mut other);
    other.set_columns_hidden(0, 4, 4, false).unwrap();

    // A1:B1 to F1
    model.auto_fill_columns(&area(1, 1, 2, 1), 6).unwrap();
    assert_eq!(row_contents(&model, 1, (1, 7)), "1 2 3 x 4 5 .");
    model.undo().unwrap();
    assert_eq!(row_contents(&model, 1, (1, 7)), "1 2 . x . . .");
    model.redo().unwrap();
    assert_eq!(row_contents(&model, 1, (1, 7)), "1 2 3 x 4 5 .");

    sync(&mut model, &mut other);
    assert_eq!(row_contents(&other, 1, (1, 7)), "1 2 3 x 4 5 .");
}

#[test]
fn fill_left_skips_hidden_columns_and_rows() {
    let mut model = new_empty_user_model();
    for row in 1..=3 {
        model.set_user_input(0, row, 6, "10").unwrap();
        model.set_user_input(0, row, 7, "11").unwrap();
    }
    model.set_user_input(0, 1, 4, "x").unwrap();
    model.set_columns_hidden(0, 4, 4, true).unwrap();
    model.set_rows_hidden(0, 2, 2, true).unwrap();

    // F1:G3 left to B
    model.auto_fill_columns(&area(1, 6, 2, 3), 2).unwrap();
    assert_eq!(row_contents(&model, 1, (1, 7)), ". 7 8 x 9 10 11");
    assert_eq!(row_contents(&model, 2, (1, 7)), ". . . . . 10 11");
    assert_eq!(row_contents(&model, 3, (1, 7)), ". 7 8 . 9 10 11");
}

#[test]
fn all_hidden_is_a_no_op() {
    let mut model = new_empty_user_model();
    model.set_user_input(0, 1, 1, "1").unwrap();
    model.set_rows_hidden(0, 2, 3, true).unwrap();
    // the target is hidden
    model.auto_fill_rows(&area(1, 1, 1, 1), 3).unwrap();
    assert_eq!(column_contents(&model, 1, (1, 4)), "1 . . .");
    // the source is hidden
    model.set_user_input(0, 2, 2, "1").unwrap();
    model.auto_fill_rows(&area(2, 2, 1, 2), 6).unwrap();
    assert_eq!(column_contents(&model, 2, (1, 6)), ". 1 . . . .");
}

#[test]
fn merged_cells_and_hidden_cells() {
    let mut model = new_empty_user_model();
    model.set_user_input(0, 1, 1, "a").unwrap();
    model.merge_cells(&area(1, 1, 2, 1)).unwrap();
    model.set_rows_hidden(0, 3, 3, true).unwrap();
    // A1:B1 to row 5
    assert_eq!(
        model.auto_fill_rows(&area(1, 1, 2, 1), 5),
        Err(
            "Cannot auto-fill: there are merged cells and hidden cells in the fill area"
                .to_string()
        )
    );
    assert_eq!(column_contents(&model, 1, (1, 5)), "a . . . .");
    assert_eq!(model.get_merged_cells(0).unwrap().len(), 1);
    // without hidden cells the merged cell is tiled
    model.set_rows_hidden(0, 3, 3, false).unwrap();
    model.auto_fill_rows(&area(1, 1, 2, 1), 5).unwrap();
    assert_eq!(model.get_merged_cells(0).unwrap().len(), 5);

    // A merged cell in the target
    let mut model = new_empty_user_model();
    model.set_user_input(0, 1, 1, "a").unwrap();
    model.merge_cells(&area(1, 3, 2, 1)).unwrap();
    model.set_columns_hidden(0, 2, 2, true).unwrap();
    // A1 to E1
    assert!(model.auto_fill_columns(&area(1, 1, 1, 1), 5).is_err());
    assert_eq!(row_contents(&model, 1, (1, 5)), "a . . . .");
}

#[test]
fn array_formulas_with_hidden_cells() {
    let mut model = new_empty_user_model();
    model.set_user_input(0, 1, 1, "a").unwrap();
    // An array formula in A3:A5 with a hidden row
    model
        .set_user_array_formula(0, 3, 1, 1, 3, "=C1:C3")
        .unwrap();
    model.set_rows_hidden(0, 4, 4, true).unwrap();
    let before = column_contents(&model, 1, (1, 6));
    // A1 to A6
    assert!(model.auto_fill_rows(&area(1, 1, 1, 1), 6).is_err());
    assert_eq!(column_contents(&model, 1, (1, 6)), before);
    // if all of it is visible it is replaced
    model.set_rows_hidden(0, 4, 4, false).unwrap();
    model.set_rows_hidden(0, 2, 2, true).unwrap();
    model.auto_fill_rows(&area(1, 1, 1, 1), 6).unwrap();
    assert_eq!(column_contents(&model, 1, (1, 6)), "a . a a a a");
    model.undo().unwrap();
    assert_eq!(column_contents(&model, 1, (1, 6)), before);
}

#[test]
fn paint_format() {
    let mut model = sample_model();
    // The formats we copy, away from the sample: H20 and H30:I30 are bold,
    // H21, I20 and H31:I31 are not, H32:I32 are bold again
    for bold in [area(20, 8, 1, 1), area(30, 8, 2, 1), area(32, 8, 2, 1)] {
        model.update_range_style(&bold, "font.b", "true").unwrap();
    }
    let mut other = follower(&mut model);

    // B2:E6, one format for all the cells
    model.set_selected_cell(2, 2).unwrap();
    model.set_selected_range(2, 2, 6, 5).unwrap();
    model.paint_format(&area(20, 8, 1, 1)).unwrap();
    let expected = [
        "......", ".#.##.", ".#.##.", "......", ".#.##.", ".#.##.", "......",
    ];
    assert_eq!(picture(&model, is_bold), expected);
    model.undo().unwrap();
    assert_eq!(picture(&model, is_bold), ["......"; 7]);
    model.redo().unwrap();
    assert_eq!(picture(&model, is_bold), expected);
    sync(&mut model, &mut other);
    assert_eq!(picture(&other, is_bold), expected);
    model.undo().unwrap();

    // The formats repeat over the visible cells: bold, normal by rows
    model.paint_format(&area(20, 8, 1, 2)).unwrap();
    assert_eq!(
        picture(&model, is_bold),
        ["......", ".#.##.", "......", "......", ".#.##.", "......", "......"]
    );
    model.undo().unwrap();

    // and by columns
    model.paint_format(&area(20, 8, 2, 1)).unwrap();
    assert_eq!(
        picture(&model, is_bold),
        ["......", ".#..#.", ".#..#.", "......", ".#..#.", ".#..#.", "......"]
    );
    model.undo().unwrap();

    // More formats than cells selected: they go to the next visible cells
    model.set_selected_cell(3, 2).unwrap();
    model.paint_format(&area(30, 8, 2, 3)).unwrap();
    assert_eq!(
        picture(&model, is_bold),
        ["......", "......", ".#.#..", "......", "......", ".#.#..", "......"]
    );
    assert_eq!(model.get_selected_view().range, [3, 2, 6, 4]);
}

#[test]
fn paint_format_skips_hidden_source_cells() {
    let mut model = sample_model();
    // H30:I30 and H32:I32 are bold, H31:I31 is not
    for bold in [area(30, 8, 2, 1), area(32, 8, 2, 1)] {
        model.update_range_style(&bold, "font.b", "true").unwrap();
    }
    let source = area(30, 8, 2, 3);

    // The row that is not bold is hidden: it is not copied
    model.set_rows_hidden(0, 31, 31, true).unwrap();
    model.set_selected_cell(2, 2).unwrap();
    model.set_selected_range(2, 2, 6, 5).unwrap();
    model.paint_format(&source).unwrap();
    assert_eq!(
        picture(&model, is_bold),
        ["......", ".#.##.", ".#.##.", "......", ".#.##.", ".#.##.", "......"]
    );
    assert_eq!(model.get_selected_view().range, [2, 2, 6, 5]);
    model.undo().unwrap();

    // If all the source is hidden there is nothing to paint
    model.set_rows_hidden(0, 30, 32, true).unwrap();
    model.paint_format(&source).unwrap();
    assert_eq!(picture(&model, is_bold), ["......"; 7]);
}
