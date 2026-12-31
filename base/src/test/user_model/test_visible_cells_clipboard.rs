#![allow(clippy::unwrap_used)]

//! Copy and paste only read and write visible cells.
//! A cut moves the whole range, hidden cells included.

use crate::{
    autofilters::types::{AutoFilter, Filter, FilterColumn, FilterCondition},
    constants::LAST_ROW,
    expressions::types::Area,
    test::user_model::{
        test_visible_cells_styles::{follower, has_content, picture, sample_model, sync},
        util::new_empty_user_model,
    },
    types::{Link, MergedCell},
    UserModel,
};

/// The content of the cells, by rows. Empty cells are a `.`
fn contents(model: &UserModel, rows: (i32, i32), columns: (i32, i32)) -> Vec<String> {
    (rows.0..=rows.1)
        .map(|row| {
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
        })
        .collect()
}

// Selects the range
fn select(model: &mut UserModel, row1: i32, column1: i32, row2: i32, column2: i32) {
    model.set_selected_cell(row1, column1).unwrap();
    model
        .set_selected_range(row1, column1, row2, column2)
        .unwrap();
}

// Copies (or cuts) the range and pastes it with the top left corner in the cell
fn copy_paste(
    model: &mut UserModel,
    range: (i32, i32, i32, i32),
    cell: (i32, i32),
    is_cut: bool,
) -> Result<(), String> {
    let (row1, column1, row2, column2) = range;
    select(model, row1, column1, row2, column2);
    let clipboard = model.copy_to_clipboard().unwrap();
    model.set_selected_cell(cell.0, cell.1).unwrap();
    model.paste_from_clipboard(0, clipboard.range, &clipboard.data, is_cut)
}

const EVERYTHING: [&str; 7] = ["######"; 7];

#[test]
fn copy() {
    let mut model = sample_model();
    // B2:E6
    select(&mut model, 2, 2, 6, 5);
    let clipboard = model.copy_to_clipboard().unwrap();
    assert_eq!(
        clipboard.csv,
        "2-2\t2-4\t2-5\n3-2\t3-4\t3-5\n5-2\t5-4\t5-5\n6-2\t6-4\t6-5"
    );
    let mut rows: Vec<i32> = clipboard.data.keys().copied().collect();
    rows.sort_unstable();
    assert_eq!(rows, [2, 3, 5, 6]);
    for data_row in clipboard.data.values() {
        let mut columns: Vec<i32> = data_row.keys().copied().collect();
        columns.sort_unstable();
        assert_eq!(columns, [2, 4, 5]);
    }
    assert_eq!(clipboard.range, (2, 2, 6, 5));

    // C2:E4, the range is the selection, also if it starts or ends in hidden cells
    select(&mut model, 2, 3, 4, 5);
    let clipboard = model.copy_to_clipboard().unwrap();
    assert_eq!(clipboard.csv, "2-4\t2-5\n3-4\t3-5");
    assert_eq!(clipboard.range, (2, 3, 4, 5));

    // C4:C4, nothing to copy
    select(&mut model, 4, 3, 4, 3);
    let clipboard = model.copy_to_clipboard().unwrap();
    assert_eq!(clipboard.csv, "");
    assert!(clipboard.data.is_empty());
    // and nothing to paste
    model.set_selected_cell(1, 1).unwrap();
    model
        .paste_from_clipboard(0, clipboard.range, &clipboard.data, false)
        .unwrap();
    assert_eq!(model.get_cell_content(0, 1, 1), Ok("1-1".to_string()));
}

#[test]
fn copy_rows_hidden_by_a_filter() {
    let mut model = sample_model();
    model.set_rows_hidden(0, 4, 4, false).unwrap();
    model.set_columns_hidden(0, 3, 3, false).unwrap();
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
                        and: false,
                        conditions: vec![FilterCondition::NumberGreaterThan(4.0)],
                    },
                }],
            },
        )
        .unwrap();
    // A1:B7
    select(&mut model, 1, 1, 7, 2);
    let clipboard = model.copy_to_clipboard().unwrap();
    assert_eq!(clipboard.csv, "1-1\t1-2\n5\t5-2\n6\t6-2\n7\t7-2");
}

#[test]
fn paste_copied_visible_cells() {
    let mut model = sample_model();
    let mut other = follower(&mut model);

    // B2:E6 to H10
    copy_paste(&mut model, (2, 2, 6, 5), (10, 8), false).unwrap();
    let expected = [
        "2-2 2-4 2-5 .",
        "3-2 3-4 3-5 .",
        "5-2 5-4 5-5 .",
        "6-2 6-4 6-5 .",
        ". . . .",
    ];
    assert_eq!(contents(&model, (10, 14), (8, 11)), expected);
    // the pasted area is selected
    assert_eq!(model.get_selected_view().range, [10, 8, 13, 10]);
    // and the source is as it was
    assert_eq!(picture(&model, has_content), EVERYTHING);

    model.undo().unwrap();
    assert_eq!(contents(&model, (10, 14), (8, 11)), [". . . ."; 5]);
    model.redo().unwrap();
    assert_eq!(contents(&model, (10, 14), (8, 11)), expected);

    sync(&mut model, &mut other);
    assert_eq!(contents(&other, (10, 14), (8, 11)), expected);
}

#[test]
fn paste_skips_hidden_cells() {
    let mut model = sample_model();
    let mut other = follower(&mut model);
    let before = contents(&model, (1, 7), (1, 6));

    // A1:B3 to B3: it lands in rows 3, 5 and 6 and columns B and D
    copy_paste(&mut model, (1, 1, 3, 2), (3, 2), false).unwrap();
    let expected = [
        "1-1 1-2 1-3 1-4 1-5 1-6",
        "2-1 2-2 2-3 2-4 2-5 2-6",
        "3-1 1-1 3-3 1-2 3-5 3-6",
        "4-1 4-2 4-3 4-4 4-5 4-6",
        "5-1 2-1 5-3 2-2 5-5 5-6",
        "6-1 3-1 6-3 3-2 6-5 6-6",
        "7-1 7-2 7-3 7-4 7-5 7-6",
    ];
    assert_eq!(contents(&model, (1, 7), (1, 6)), expected);
    assert_eq!(model.get_selected_view().range, [3, 2, 6, 4]);

    model.undo().unwrap();
    assert_eq!(contents(&model, (1, 7), (1, 6)), before);
    model.redo().unwrap();
    assert_eq!(contents(&model, (1, 7), (1, 6)), expected);

    // The other model has all the cells visible, but gets the same cells changed
    sync(&mut model, &mut other);
    assert_eq!(contents(&other, (1, 7), (1, 6)), expected);
}

#[test]
fn paste_styles_and_links() {
    let mut model = sample_model();
    model
        .update_range_style(
            &Area {
                sheet: 0,
                row: 1,
                column: 1,
                width: 1,
                height: 3,
            },
            "font.b",
            "true",
        )
        .unwrap();
    model
        .set_cell_link(
            0,
            3,
            1,
            Link::External {
                target: "https://example.com".to_string(),
                tooltip: None,
            },
            None,
        )
        .unwrap();
    // A1:A3 to B3
    copy_paste(&mut model, (1, 1, 3, 1), (3, 2), false).unwrap();
    let bold = |model: &UserModel| -> Vec<bool> {
        (3..=6)
            .map(|row| model.get_cell_style(0, row, 2).unwrap().font.b)
            .collect()
    };
    let links = |model: &UserModel| -> Vec<bool> {
        (3..=6)
            .map(|row| model.get_cell_link(0, row, 2).unwrap().is_some())
            .collect()
    };
    assert_eq!(bold(&model), [true, false, true, true]);
    assert_eq!(links(&model), [false, false, false, true]);
    model.undo().unwrap();
    assert_eq!(bold(&model), [false; 4]);
    assert_eq!(links(&model), [false; 4]);
    model.redo().unwrap();
    assert_eq!(bold(&model), [true, false, true, true]);
    assert_eq!(links(&model), [false, false, false, true]);
}

#[test]
fn formulas_shift_by_the_offset_of_each_cell() {
    let mut model = new_empty_user_model();
    for row in 1..=3 {
        model
            .set_user_input(0, row, 7, &format!("=A{row}+$B$1"))
            .unwrap();
    }
    model.set_rows_hidden(0, 9, 9, true).unwrap();
    // G1:G3 to G8, that is rows 8, 10 and 11
    copy_paste(&mut model, (1, 7, 3, 7), (8, 7), false).unwrap();
    assert_eq!(
        contents(&model, (8, 11), (7, 7)),
        ["=A8+$B$1", ".", "=A10+$B$1", "=A11+$B$1"]
    );
}

#[test]
fn cut_moves_hidden_cells() {
    let mut model = sample_model();
    // formulas in the cells that move, one of them to a hidden cell
    model.set_user_input(0, 3, 2, "=B2").unwrap();
    model.set_user_input(0, 2, 2, "=E6").unwrap();
    model.set_user_input(0, 5, 4, "=C4").unwrap();
    // and formulas out of them
    model.set_user_input(0, 10, 1, "=B2").unwrap();
    model.set_user_input(0, 11, 1, "=E6").unwrap();
    model.set_user_input(0, 12, 1, "=B4").unwrap();
    model.set_user_input(0, 13, 1, "=C2").unwrap();
    model.set_user_input(0, 14, 1, "=SUM(D5:E6)").unwrap();
    model.set_user_input(0, 15, 1, "=SUM(B2:E6)").unwrap();
    let mut other = follower(&mut model);
    let source_before = contents(&model, (1, 7), (1, 6));
    let formulas_before = contents(&model, (10, 15), (1, 1));

    // B2:E6 to H10: the hidden row 4 and column C move too
    copy_paste(&mut model, (2, 2, 6, 5), (10, 8), true).unwrap();
    let source = [
        "1-1 1-2 1-3 1-4 1-5 1-6",
        "2-1 . . . . 2-6",
        "3-1 . . . . 3-6",
        "4-1 . . . . 4-6",
        "5-1 . . . . 5-6",
        "6-1 . . . . 6-6",
        "7-1 7-2 7-3 7-4 7-5 7-6",
    ];
    let target = [
        "=K14 2-3 2-4 2-5",
        "=H10 3-3 3-4 3-5",
        "4-2 4-3 4-4 4-5",
        "5-2 5-3 =I12 5-5",
        "6-2 6-3 6-4 6-5",
    ];
    let formulas = [
        "=H10",
        "=K14",
        "=H12",
        "=I10",
        "=SUM(J13:K14)",
        "=SUM(H10:K14)",
    ];
    assert_eq!(contents(&model, (1, 7), (1, 6)), source);
    assert_eq!(contents(&model, (10, 14), (8, 11)), target);
    assert_eq!(contents(&model, (10, 15), (1, 1)), formulas);

    model.undo().unwrap();
    assert_eq!(contents(&model, (1, 7), (1, 6)), source_before);
    assert_eq!(contents(&model, (10, 14), (8, 11)), [". . . ."; 5]);
    assert_eq!(contents(&model, (10, 15), (1, 1)), formulas_before);

    model.redo().unwrap();
    assert_eq!(contents(&model, (1, 7), (1, 6)), source);
    assert_eq!(contents(&model, (10, 14), (8, 11)), target);
    assert_eq!(contents(&model, (10, 15), (1, 1)), formulas);

    sync(&mut model, &mut other);
    assert_eq!(contents(&other, (1, 7), (1, 6)), source);
    assert_eq!(contents(&other, (10, 14), (8, 11)), target);
    assert_eq!(contents(&other, (10, 15), (1, 1)), formulas);
}

#[test]
fn cut_a_range_that_starts_and_ends_in_hidden_cells() {
    let mut model = sample_model();
    model.set_rows_hidden(0, 2, 2, true).unwrap();
    model.set_rows_hidden(0, 6, 6, true).unwrap();
    // B2:B6 to H10, only rows 3 and 5 are visible
    copy_paste(&mut model, (2, 2, 6, 2), (10, 8), true).unwrap();
    assert_eq!(
        contents(&model, (1, 7), (2, 2)),
        ["1-2", ".", ".", ".", ".", ".", "7-2"]
    );
    assert_eq!(
        contents(&model, (10, 14), (8, 8)),
        ["2-2", "3-2", "4-2", "5-2", "6-2"]
    );

    // All the cells are hidden: A4 to H20
    copy_paste(&mut model, (4, 1, 4, 1), (20, 8), true).unwrap();
    assert_eq!(model.get_cell_content(0, 4, 1), Ok("".to_string()));
    assert_eq!(model.get_cell_content(0, 20, 8), Ok("4-1".to_string()));
}

#[test]
fn cut_moves_the_format_of_hidden_cells() {
    let mut model = sample_model();
    // B4, in the hidden row, is bold and has a link
    model.set_rows_hidden(0, 4, 4, false).unwrap();
    let b4 = Area {
        sheet: 0,
        row: 4,
        column: 2,
        width: 1,
        height: 1,
    };
    model.update_range_style(&b4, "font.b", "true").unwrap();
    let link = Link::External {
        target: "https://example.com".to_string(),
        tooltip: None,
    };
    model.set_cell_link(0, 4, 2, link.clone(), None).unwrap();
    model.set_rows_hidden(0, 4, 4, true).unwrap();

    // B3:B5 to H10
    copy_paste(&mut model, (3, 2, 5, 2), (10, 8), true).unwrap();
    assert!(model.get_cell_style(0, 11, 8).unwrap().font.b);
    assert!(!model.get_cell_style(0, 4, 2).unwrap().font.b);
    assert_eq!(model.get_cell_link(0, 11, 8), Ok(Some(link.clone())));
    assert_eq!(model.get_cell_link(0, 4, 2), Ok(None));

    model.undo().unwrap();
    assert!(!model.get_cell_style(0, 11, 8).unwrap().font.b);
    assert!(model.get_cell_style(0, 4, 2).unwrap().font.b);
    assert_eq!(model.get_cell_link(0, 11, 8), Ok(None));
    assert_eq!(model.get_cell_link(0, 4, 2), Ok(Some(link)));
}

#[test]
fn cut_into_hidden_cells() {
    let mut model = sample_model();
    model.set_user_input(0, 10, 1, "=H12").unwrap();
    // H10:H12 are 1, 2, 3 and go to B3:B5, also to the hidden row 4
    for row in 10..=12 {
        model
            .set_user_input(0, row, 8, &(row - 9).to_string())
            .unwrap();
    }
    copy_paste(&mut model, (10, 8, 12, 8), (3, 2), true).unwrap();
    assert_eq!(contents(&model, (3, 6), (2, 2)), ["1", "2", "3", "6-2"]);
    assert_eq!(contents(&model, (10, 12), (8, 8)), [".", ".", "."]);
    assert_eq!(model.get_cell_content(0, 10, 1), Ok("=B5".to_string()));
    model.undo().unwrap();
    assert_eq!(
        contents(&model, (3, 6), (2, 2)),
        ["3-2", "4-2", "5-2", "6-2"]
    );
    assert_eq!(contents(&model, (10, 12), (8, 8)), ["1", "2", "3"]);
    assert_eq!(model.get_cell_content(0, 10, 1), Ok("=H12".to_string()));
}

#[test]
fn overlapping_its_source_with_hidden_cells() {
    // A cut of B2:E6 to B3 moves everything a row down
    let mut model = sample_model();
    let before = contents(&model, (1, 9), (1, 6));
    copy_paste(&mut model, (2, 2, 6, 5), (3, 2), true).unwrap();
    assert_eq!(
        contents(&model, (2, 7), (2, 5)),
        [
            ". . . .",
            "2-2 2-3 2-4 2-5",
            "3-2 3-3 3-4 3-5",
            "4-2 4-3 4-4 4-5",
            "5-2 5-3 5-4 5-5",
            "6-2 6-3 6-4 6-5"
        ]
    );
    model.undo().unwrap();
    assert_eq!(contents(&model, (1, 9), (1, 6)), before);

    // A copy pastes the visible cells in the visible cells
    copy_paste(&mut model, (2, 2, 6, 5), (3, 2), false).unwrap();
    assert_eq!(
        contents(&model, (3, 7), (2, 5)),
        [
            "2-2 3-3 2-4 2-5",
            "4-2 4-3 4-4 4-5",
            "3-2 5-3 3-4 3-5",
            "5-2 6-3 5-4 5-5",
            "6-2 7-3 6-4 6-5"
        ]
    );
}

#[test]
fn hiding_after_copying() {
    let mut model = new_empty_user_model();
    for row in 1..=3 {
        model.set_user_input(0, row, 1, &row.to_string()).unwrap();
    }
    select(&mut model, 1, 1, 3, 1);
    let clipboard = model.copy_to_clipboard().unwrap();
    // What was copied is pasted, even if it is hidden now
    model.set_rows_hidden(0, 2, 2, true).unwrap();
    model.set_selected_cell(1, 3).unwrap();
    model
        .paste_from_clipboard(0, clipboard.range, &clipboard.data, false)
        .unwrap();
    // in the visible rows: 1, 3 and 4
    assert_eq!(contents(&model, (1, 4), (3, 3)), ["1", ".", "2", "3"]);
}

fn merge(model: &mut UserModel, row: i32, column: i32, width: i32, height: i32) {
    // merging needs the cells to be visible in these tests
    model.set_rows_hidden(0, 4, 4, false).unwrap();
    model.set_columns_hidden(0, 3, 3, false).unwrap();
    let area = Area {
        sheet: 0,
        row,
        column,
        width,
        height,
    };
    // only the first cell keeps its content
    for r in row..row + height {
        for c in column..column + width {
            if (r, c) != (row, column) {
                model.set_user_input(0, r, c, "").unwrap();
            }
        }
    }
    model.merge_cells(&area).unwrap();
    model.set_rows_hidden(0, 4, 4, true).unwrap();
    model.set_columns_hidden(0, 3, 3, true).unwrap();
}

#[test]
fn merged_cells_travel_in_a_block() {
    let mut model = sample_model();
    // D2:E3
    merge(&mut model, 2, 4, 2, 2);
    // B2:E6 to H10
    copy_paste(&mut model, (2, 2, 6, 5), (10, 8), false).unwrap();
    let merged = |model: &UserModel| -> Vec<MergedCell> {
        let mut merged = model.get_merged_cells(0).unwrap();
        merged.sort_by_key(|m| (m.row, m.column));
        merged
    };
    let source = MergedCell {
        row: 2,
        column: 4,
        width: 2,
        height: 2,
    };
    let target = MergedCell {
        row: 10,
        column: 9,
        width: 2,
        height: 2,
    };
    assert_eq!(merged(&model), [source, target]);
    model.undo().unwrap();
    assert_eq!(merged(&model), [source]);
    model.redo().unwrap();
    assert_eq!(merged(&model), [source, target]);
}

#[test]
fn merged_cells_with_hidden_cells_reject_the_paste() {
    // In the source: B3:B5 has the hidden row
    let mut model = sample_model();
    merge(&mut model, 3, 2, 1, 3);
    let before = contents(&model, (1, 14), (1, 11));
    assert!(copy_paste(&mut model, (2, 2, 6, 5), (10, 8), false).is_err());
    assert_eq!(contents(&model, (1, 14), (1, 11)), before);
    assert_eq!(model.get_merged_cells(0).unwrap().len(), 1);
    // a cut moves the merged cell with its hidden row, to H11:H13
    copy_paste(&mut model, (2, 2, 6, 5), (10, 8), true).unwrap();
    assert_eq!(
        model.get_merged_cells(0).unwrap(),
        [MergedCell {
            row: 11,
            column: 8,
            width: 1,
            height: 3,
        }]
    );

    // In the target: it would land on B3:B5, with the hidden row
    let mut model = sample_model();
    merge(&mut model, 3, 2, 1, 3);
    model.set_user_input(0, 10, 8, "a").unwrap();
    model.set_user_input(0, 11, 8, "b").unwrap();
    let before = contents(&model, (1, 14), (1, 11));
    assert!(copy_paste(&mut model, (10, 8, 11, 8), (3, 2), false).is_err());
    assert_eq!(contents(&model, (1, 14), (1, 11)), before);
    assert_eq!(model.get_merged_cells(0).unwrap().len(), 1);

    // A merge that would land across a hidden row: A1:A2 to B3
    let mut model = sample_model();
    merge(&mut model, 1, 1, 1, 2);
    let before = contents(&model, (1, 14), (1, 11));
    assert!(copy_paste(&mut model, (1, 1, 2, 1), (3, 2), false).is_err());
    assert_eq!(contents(&model, (1, 14), (1, 11)), before);
    assert_eq!(model.get_merged_cells(0).unwrap().len(), 1);
}

#[test]
fn array_formulas_in_the_target() {
    let mut model = sample_model();
    // An array formula in B6:B8, the paste would write in B6 only
    model
        .range_clear_contents(&Area {
            sheet: 0,
            row: 6,
            column: 2,
            width: 1,
            height: 3,
        })
        .unwrap();
    model
        .set_user_array_formula(0, 6, 2, 1, 3, "=A1:A3")
        .unwrap();
    let before = contents(&model, (1, 9), (1, 6));
    // A1:A3 to B3: rows 3, 5 and 6
    assert!(copy_paste(&mut model, (1, 1, 3, 1), (3, 2), false).is_err());
    assert_eq!(contents(&model, (1, 9), (1, 6)), before);
    let csv_area = Area {
        sheet: 0,
        row: 3,
        column: 2,
        width: 1,
        height: 1,
    };
    assert!(model.paste_csv_string(&csv_area, "a\nb\nc").is_err());
    assert_eq!(contents(&model, (1, 9), (1, 6)), before);
}

#[test]
fn paste_csv() {
    let mut model = sample_model();
    let mut other = follower(&mut model);
    let before = contents(&model, (1, 7), (1, 6));
    // in B3
    let area = Area {
        sheet: 0,
        row: 3,
        column: 2,
        width: 1,
        height: 1,
    };
    model.set_selected_cell(3, 2).unwrap();
    model.paste_csv_string(&area, "a\tb\nc\td\ne\tf").unwrap();
    let expected = [
        "1-1 1-2 1-3 1-4 1-5 1-6",
        "2-1 2-2 2-3 2-4 2-5 2-6",
        "3-1 a 3-3 b 3-5 3-6",
        "4-1 4-2 4-3 4-4 4-5 4-6",
        "5-1 c 5-3 d 5-5 5-6",
        "6-1 e 6-3 f 6-5 6-6",
        "7-1 7-2 7-3 7-4 7-5 7-6",
    ];
    assert_eq!(contents(&model, (1, 7), (1, 6)), expected);
    assert_eq!(model.get_selected_view().range, [3, 2, 6, 4]);

    model.undo().unwrap();
    assert_eq!(contents(&model, (1, 7), (1, 6)), before);
    model.redo().unwrap();
    assert_eq!(contents(&model, (1, 7), (1, 6)), expected);

    sync(&mut model, &mut other);
    assert_eq!(contents(&other, (1, 7), (1, 6)), expected);
}

#[test]
fn not_enough_visible_rows() {
    let mut model = sample_model();
    model
        .set_rows_hidden(0, LAST_ROW - 1, LAST_ROW, true)
        .unwrap();
    // A1:A2 in the last visible row
    let result = copy_paste(&mut model, (1, 1, 2, 1), (LAST_ROW - 2, 1), false);
    assert_eq!(
        result,
        Err("Cannot paste: There are not enough visible rows".to_string())
    );
    assert_eq!(
        model.get_cell_content(0, LAST_ROW - 2, 1),
        Ok("".to_string())
    );
    let area = Area {
        sheet: 0,
        row: LAST_ROW - 2,
        column: 1,
        width: 1,
        height: 1,
    };
    assert!(model.paste_csv_string(&area, "a\nb").is_err());
    assert_eq!(
        model.get_cell_content(0, LAST_ROW - 2, 1),
        Ok("".to_string())
    );
}
