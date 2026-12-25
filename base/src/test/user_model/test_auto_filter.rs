#![allow(clippy::unwrap_used)]

use crate::autofilters::types::{AutoFilter, Filter, FilterColumn, FilterCondition, SortCondition};
use crate::expressions::types::Area;
use crate::test::util::new_empty_model;
use crate::UserModel;

/// A1:B6 with a header and five rows, and a SUBTOTAL that ignores hidden rows
///
/// | Name | Amount |
/// | c    |     30 |
/// | a    |     10 |
/// | e    |     50 |
/// | b    |     20 |
/// | d    |     40 |
fn sample_model<'a>() -> UserModel<'a> {
    let mut model = UserModel::from_model(new_empty_model());
    let rows = [
        ("Name", "Amount"),
        ("c", "30"),
        ("a", "10"),
        ("e", "50"),
        ("b", "20"),
        ("d", "40"),
    ];
    for (index, (name, amount)) in rows.iter().enumerate() {
        let row = index as i32 + 1;
        model.set_user_input(0, row, 1, name).unwrap();
        model.set_user_input(0, row, 2, amount).unwrap();
    }
    model
        .set_user_input(0, 1, 4, "=SUBTOTAL(109,B2:B6)")
        .unwrap();
    model
}

fn auto_filter(sort: bool, greater_than: Option<&str>) -> AutoFilter {
    AutoFilter {
        range: "A1:B6".to_string(),
        sort: sort.then_some(SortCondition {
            column: 0,
            descending: false,
        }),
        columns: greater_than
            .map(|value| FilterColumn {
                column: 1,
                filter: Filter::Custom {
                    and: false,
                    conditions: vec![FilterCondition::NumberGreaterThan(value.parse().unwrap())],
                },
            })
            .into_iter()
            .collect(),
    }
}

/// The names in A2:A6, in brackets if the row is hidden, and the subtotal
fn state(model: &UserModel) -> String {
    let worksheet = model.get_model().workbook.worksheet(0).unwrap();
    let names: Vec<String> = (2..=6)
        .map(|row| {
            let name = model.get_formatted_cell_value(0, row, 1).unwrap();
            if worksheet.is_row_hidden(row).unwrap() {
                format!("({name})")
            } else {
                name
            }
        })
        .collect();
    let subtotal = model.get_formatted_cell_value(0, 1, 4).unwrap();
    format!("{} = {subtotal}", names.join(" "))
}

const INITIAL: &str = "c a e b d = 150";

#[test]
fn set_undo_redo() {
    let mut model = sample_model();
    assert_eq!(model.get_auto_filter(0), Ok(None));

    // Setting the filter applies it, and the subtotal is evaluated
    model
        .set_auto_filter(0, auto_filter(false, Some("20")))
        .unwrap();
    assert_eq!(
        model.get_auto_filter(0),
        Ok(Some(auto_filter(false, Some("20"))))
    );
    assert_eq!(state(&model), "c (a) e (b) d = 120");

    // Replace it
    model.set_auto_filter(0, auto_filter(true, None)).unwrap();
    assert_eq!(model.get_auto_filter(0), Ok(Some(auto_filter(true, None))));
    assert_eq!(state(&model), "a b c d e = 150");

    // Setting and applying is a single action
    model.undo().unwrap();
    assert_eq!(
        model.get_auto_filter(0),
        Ok(Some(auto_filter(false, Some("20"))))
    );
    assert_eq!(state(&model), "c (a) e (b) d = 120");
    model.undo().unwrap();
    assert_eq!(model.get_auto_filter(0), Ok(None));
    assert_eq!(state(&model), INITIAL);
    model.redo().unwrap();
    assert_eq!(state(&model), "c (a) e (b) d = 120");
    model.redo().unwrap();
    assert_eq!(model.get_auto_filter(0), Ok(Some(auto_filter(true, None))));
    assert_eq!(state(&model), "a b c d e = 150");

    // An invalid filter is not set and leaves no history
    let mut invalid = auto_filter(true, None);
    invalid.range = "B6:A1".to_string();
    assert!(model.set_auto_filter(0, invalid).is_err());
    model.undo().unwrap();
    assert_eq!(
        model.get_auto_filter(0),
        Ok(Some(auto_filter(false, Some("20"))))
    );
}

#[test]
fn reapply_undo_redo() {
    let mut model = sample_model();
    model
        .set_auto_filter(0, auto_filter(false, Some("20")))
        .unwrap();
    assert_eq!(state(&model), "c (a) e (b) d = 120");

    // The filter is not live: the row of "a" stays hidden
    model.set_user_input(0, 3, 2, "100").unwrap();
    assert_eq!(state(&model), "c (a) e (b) d = 120");

    model.apply_auto_filter(0).unwrap();
    assert_eq!(state(&model), "c a e (b) d = 220");

    model.undo().unwrap();
    assert_eq!(state(&model), "c (a) e (b) d = 120");
    model.redo().unwrap();
    assert_eq!(state(&model), "c a e (b) d = 220");

    // Applying again changes nothing and leaves no history
    model.apply_auto_filter(0).unwrap();
    model.undo().unwrap();
    assert_eq!(state(&model), "c (a) e (b) d = 120");
}

#[test]
fn set_sort_and_filter_undo_redo() {
    let mut model = sample_model();
    // A row that is hidden by hand and satisfies the filter is shown
    model.set_rows_hidden(0, 6, 6, true).unwrap();
    model.evaluate();
    assert_eq!(state(&model), "c a e b (d) = 110");

    model
        .set_auto_filter(0, auto_filter(true, Some("20")))
        .unwrap();
    assert_eq!(state(&model), "(a) (b) c d e = 120");

    model.undo().unwrap();
    assert_eq!(state(&model), "c a e b (d) = 110");
    assert_eq!(model.get_auto_filter(0), Ok(None));
    model.redo().unwrap();
    assert_eq!(state(&model), "(a) (b) c d e = 120");

    // undo everything
    model.undo().unwrap();
    model.undo().unwrap();
    assert_eq!(state(&model), INITIAL);
    assert_eq!(model.get_auto_filter(0), Ok(None));
}

#[test]
fn rows_that_leave_the_range_are_shown() {
    let mut model = sample_model();
    model
        .set_auto_filter(0, auto_filter(false, Some("30")))
        .unwrap();
    assert_eq!(state(&model), "(c) (a) e (b) d = 90");

    // The range shrinks: "b" (row 5) is no longer in it
    let mut smaller = auto_filter(false, Some("30"));
    smaller.range = "A1:B4".to_string();
    model.set_auto_filter(0, smaller).unwrap();
    assert_eq!(state(&model), "(c) (a) e b d = 110");

    model.undo().unwrap();
    assert_eq!(state(&model), "(c) (a) e (b) d = 90");
    model.redo().unwrap();
    assert_eq!(state(&model), "(c) (a) e b d = 110");
}

#[test]
fn column_values() {
    let mut model = sample_model();
    assert!(model.get_auto_filter_column_values(0, 0).is_err());
    model
        .set_auto_filter(0, auto_filter(false, Some("20")))
        .unwrap();
    let hidden = |model: &UserModel, column: i32| -> Vec<String> {
        model
            .get_auto_filter_column_values(0, column)
            .unwrap()
            .into_iter()
            .filter(|v| v.hidden)
            .map(|v| v.value)
            .collect()
    };
    // The other column hides "a" and "b"
    assert_eq!(hidden(&model, 0), vec!["a", "b"]);
    // In the column of the filter nothing is hidden by others
    assert!(hidden(&model, 1).is_empty());
}

#[test]
fn delete_undo_redo() {
    let mut model = sample_model();
    // Without a filter there is nothing to delete, and no history
    model.delete_auto_filter(0).unwrap();

    model
        .set_auto_filter(0, auto_filter(true, Some("20")))
        .unwrap();
    assert_eq!(state(&model), "(a) (b) c d e = 120");

    // Deleting the filter shows the rows, they stay sorted
    model.delete_auto_filter(0).unwrap();
    assert_eq!(model.get_auto_filter(0), Ok(None));
    assert_eq!(state(&model), "a b c d e = 150");

    model.undo().unwrap();
    assert_eq!(
        model.get_auto_filter(0),
        Ok(Some(auto_filter(true, Some("20"))))
    );
    assert_eq!(state(&model), "(a) (b) c d e = 120");

    model.redo().unwrap();
    assert_eq!(model.get_auto_filter(0), Ok(None));
    assert_eq!(state(&model), "a b c d e = 150");

    // undo delete and set
    model.undo().unwrap();
    model.undo().unwrap();
    assert_eq!(state(&model), INITIAL);
    assert_eq!(model.get_auto_filter(0), Ok(None));
}

#[test]
fn failed_sort_changes_nothing() {
    let mut model = sample_model();
    model
        .set_auto_filter(0, auto_filter(false, Some("20")))
        .unwrap();
    // A merged cell that is half in the range
    model
        .merge_cells(&Area {
            sheet: 0,
            row: 3,
            column: 2,
            width: 2,
            height: 1,
        })
        .unwrap();
    assert!(model.set_auto_filter(0, auto_filter(true, None)).is_err());
    // The previous filter is still there
    assert_eq!(
        model.get_auto_filter(0),
        Ok(Some(auto_filter(false, Some("20"))))
    );
    assert_eq!(state(&model), "c (a) e (b) d = 120");
    // The last action is still merging the cells
    model.undo().unwrap();
    model.undo().unwrap();
    assert_eq!(model.get_auto_filter(0), Ok(None));
    assert_eq!(state(&model), INITIAL);
}

#[test]
fn sort_undo_redo_leaves_cells_outside_of_the_range() {
    let mut model = sample_model();
    // In the row of "a" (row 3), outside of the range
    model.set_user_input(0, 3, 6, "outside").unwrap();
    model.set_rows_height(0, 3, 3, 42.0).unwrap();
    let check = |model: &UserModel| {
        assert_eq!(
            model.get_formatted_cell_value(0, 3, 6),
            Ok("outside".to_string())
        );
        assert_eq!(model.get_row_height(0, 3), Ok(42.0));
        assert_ne!(model.get_row_height(0, 2), Ok(42.0));
    };

    model.set_auto_filter(0, auto_filter(true, None)).unwrap();
    assert_eq!(state(&model), "a b c d e = 150");
    check(&model);

    model.undo().unwrap();
    assert_eq!(state(&model), INITIAL);
    check(&model);

    model.redo().unwrap();
    assert_eq!(state(&model), "a b c d e = 150");
    check(&model);
}

#[test]
fn diffs_are_sent_to_other_clients() {
    let mut model1 = sample_model();
    let mut model2 = UserModel::from_model(new_empty_model());
    model2
        .apply_external_diffs(&model1.flush_send_queue())
        .unwrap();
    assert_eq!(state(&model2), INITIAL);

    model1
        .set_auto_filter(0, auto_filter(true, Some("20")))
        .unwrap();
    model2
        .apply_external_diffs(&model1.flush_send_queue())
        .unwrap();
    assert_eq!(
        model2.get_auto_filter(0),
        Ok(Some(auto_filter(true, Some("20"))))
    );
    assert_eq!(state(&model2), "(a) (b) c d e = 120");

    model1.undo().unwrap();
    model2
        .apply_external_diffs(&model1.flush_send_queue())
        .unwrap();
    assert_eq!(state(&model2), INITIAL);

    model1.redo().unwrap();
    model1.delete_auto_filter(0).unwrap();
    model2
        .apply_external_diffs(&model1.flush_send_queue())
        .unwrap();
    assert_eq!(model2.get_auto_filter(0), Ok(None));
    assert_eq!(state(&model2), "a b c d e = 150");
}

/// A dynamic formula that does not spill can be sorted, but it might spill in the
/// row it ends up in. That must not block undoing the sort.
#[test]
fn sort_undo_redo_formula_that_spills_after_the_sort() {
    let mut model = UserModel::from_model(new_empty_model());
    model.set_user_input(0, 1, 1, "Value").unwrap();
    model.set_user_input(0, 2, 1, "=SEQUENCE(B2)").unwrap();
    model.set_user_input(0, 3, 1, "0").unwrap();
    // Outside of the range: the sort does not move them
    model.set_user_input(0, 2, 2, "1").unwrap();
    model.set_user_input(0, 3, 2, "2").unwrap();
    let mut other = UserModel::from_bytes(&model.to_bytes(), "en").unwrap();
    model.flush_send_queue();

    // The content of A2 and A3 and the values in A2:A4
    let cells = |model: &UserModel| {
        let content = |row| model.get_cell_content(0, row, 1).unwrap();
        let value = |row| model.get_formatted_cell_value(0, row, 1).unwrap();
        (
            [content(2), content(3)],
            [value(2), value(3), value(4)].join(","),
        )
    };
    let unsorted = (
        ["=SEQUENCE(B2)".to_string(), "0".to_string()],
        "1,0,".to_string(),
    );
    // The formula is now in A3 and spills into A4
    let sorted = (
        ["0".to_string(), "=SEQUENCE(B3)".to_string()],
        "0,1,2".to_string(),
    );
    assert_eq!(cells(&model), unsorted);

    let filter = AutoFilter {
        range: "A1:A3".to_string(),
        sort: Some(SortCondition {
            column: 0,
            descending: false,
        }),
        columns: vec![],
    };
    model.set_auto_filter(0, filter.clone()).unwrap();
    assert_eq!(cells(&model), sorted);

    model.undo().unwrap();
    assert_eq!(cells(&model), unsorted);
    assert_eq!(model.get_auto_filter(0).unwrap(), None);

    model.redo().unwrap();
    assert_eq!(cells(&model), sorted);
    assert_eq!(model.get_auto_filter(0).unwrap(), Some(filter));

    model.undo().unwrap();
    assert_eq!(cells(&model), unsorted);

    // Other clients replay the sort, the undos and the redo
    other
        .apply_external_diffs(&model.flush_send_queue())
        .unwrap();
    assert_eq!(cells(&other), unsorted);
    assert_eq!(other.get_auto_filter(0).unwrap(), None);
}

// Insert, delete and move rows and columns

/// Runs the action in a model with a filter in A1:B6, sorted by the first
/// column and filtered by the second. Checks the filter after the action,
/// that undo restores the original and that redo and other clients get the
/// same result.
fn check_structural_change<F>(action: F, expected: Option<(&str, Option<i32>, Vec<i32>)>)
where
    F: Fn(&mut UserModel),
{
    let layout = |model: &UserModel| {
        model.get_auto_filter(0).unwrap().map(|f| {
            (
                f.range,
                f.sort.map(|s| s.column),
                f.columns.iter().map(|c| c.column).collect::<Vec<i32>>(),
            )
        })
    };
    let expected = expected.map(|(range, sort, columns)| (range.to_string(), sort, columns));
    let original = auto_filter(true, Some("20"));
    // The names in the first column. We do not look at the subtotal: a formula
    // that points to a deleted column is not restored by undo.
    let names = |model: &UserModel| state(model).split(" = ").next().map(str::to_string);

    let mut model = sample_model();
    model.set_auto_filter(0, original.clone()).unwrap();
    let initial_names = names(&model);
    let mut other = UserModel::from_model(new_empty_model());
    other
        .apply_external_diffs(&model.flush_send_queue())
        .unwrap();

    action(&mut model);
    assert_eq!(layout(&model), expected);

    other
        .apply_external_diffs(&model.flush_send_queue())
        .unwrap();
    assert_eq!(layout(&other), expected);

    model.undo().unwrap();
    assert_eq!(model.get_auto_filter(0), Ok(Some(original.clone())));
    assert_eq!(names(&model), initial_names);
    other
        .apply_external_diffs(&model.flush_send_queue())
        .unwrap();
    assert_eq!(other.get_auto_filter(0), Ok(Some(original)));
    assert_eq!(names(&other), initial_names);

    model.redo().unwrap();
    assert_eq!(layout(&model), expected);
    other
        .apply_external_diffs(&model.flush_send_queue())
        .unwrap();
    assert_eq!(layout(&other), expected);
}

#[test]
fn insert_rows_undo_redo() {
    check_structural_change(
        |m| m.insert_rows(0, 1, 2).unwrap(),
        Some(("A3:B8", Some(0), vec![1])),
    );
    check_structural_change(
        |m| m.insert_rows(0, 3, 1).unwrap(),
        Some(("A1:B7", Some(0), vec![1])),
    );
    check_structural_change(
        |m| m.insert_rows(0, 7, 1).unwrap(),
        Some(("A1:B6", Some(0), vec![1])),
    );
}

#[test]
fn delete_rows_undo_redo() {
    check_structural_change(
        |m| m.delete_rows(0, 3, 2).unwrap(),
        Some(("A1:B4", Some(0), vec![1])),
    );
    // the header
    check_structural_change(|m| m.delete_rows(0, 1, 1).unwrap(), None);
}

#[test]
fn insert_columns_undo_redo() {
    check_structural_change(
        |m| m.insert_columns(0, 1, 1).unwrap(),
        Some(("B1:C6", Some(0), vec![1])),
    );
    check_structural_change(
        |m| m.insert_columns(0, 2, 2).unwrap(),
        Some(("A1:D6", Some(0), vec![3])),
    );
}

#[test]
fn delete_columns_undo_redo() {
    // the sort column
    check_structural_change(
        |m| m.delete_columns(0, 1, 1).unwrap(),
        Some(("A1:A6", None, vec![0])),
    );
    // the filtered column
    check_structural_change(
        |m| m.delete_columns(0, 2, 1).unwrap(),
        Some(("A1:A6", Some(0), vec![])),
    );
    check_structural_change(|m| m.delete_columns(0, 1, 2).unwrap(), None);
}

#[test]
fn move_rows_and_columns_undo_redo() {
    // The whole filter moves down
    check_structural_change(
        |m| m.move_rows_action(0, 1, 6, 3).unwrap(),
        Some(("A4:B9", Some(0), vec![1])),
    );
    // The columns are swapped
    check_structural_change(
        |m| m.move_columns_action(0, 1, 1, 1).unwrap(),
        Some(("A1:B6", Some(1), vec![0])),
    );
    // The whole filter moves right
    check_structural_change(
        |m| m.move_columns_action(0, 1, 2, 2).unwrap(),
        Some(("C1:D6", Some(0), vec![1])),
    );
}

/// SUBTOTAL(9, ), SUBTOTAL(109, ) and SUBTOTAL(9, ) outside of the range of the filter
fn subtotals(model: &UserModel) -> [String; 3] {
    [4, 5, 6].map(|column| model.get_formatted_cell_value(0, 1, column).unwrap())
}

fn subtotals_model<'a>() -> UserModel<'a> {
    let mut model = sample_model();
    for row in 2..=6 {
        model.set_user_input(0, row, 8, "1").unwrap();
    }
    model.set_user_input(0, 1, 4, "=SUBTOTAL(9,B2:B6)").unwrap();
    model
        .set_user_input(0, 1, 5, "=SUBTOTAL(109,B2:B6)")
        .unwrap();
    model.set_user_input(0, 1, 6, "=SUBTOTAL(9,H2:H6)").unwrap();
    model
}

#[test]
fn subtotal_always_leaves_out_filtered_rows() {
    let mut model = subtotals_model();
    assert_eq!(subtotals(&model), ["150", "150", "5"]);
    model
        .set_auto_filter(0, auto_filter(false, Some("20")))
        .unwrap();
    assert_eq!(subtotals(&model), ["120", "120", "3"]);
    model.delete_auto_filter(0).unwrap();
    assert_eq!(subtotals(&model), ["150", "150", "5"]);
}

#[test]
fn subtotal_autofilter_without_criteria() {
    let mut model = subtotals_model();
    model.set_auto_filter(0, auto_filter(false, None)).unwrap();
    // Nothing is filtered: the row is hidden by hand
    model.set_rows_hidden(0, 3, 3, true).unwrap();
    assert_eq!(subtotals(&model), ["150", "140", "5"]);
}

#[test]
fn subtotal_hidden_rows_outside_of_the_autofilter() {
    let mut model = subtotals_model();
    model.set_user_input(0, 8, 2, "100").unwrap();
    model.set_user_input(0, 1, 4, "=SUBTOTAL(9,B2:B8)").unwrap();
    model
        .set_user_input(0, 1, 5, "=SUBTOTAL(109,B2:B8)")
        .unwrap();
    model
        .set_auto_filter(0, auto_filter(false, Some("20")))
        .unwrap();
    model.set_rows_hidden(0, 8, 8, true).unwrap();
    assert_eq!(subtotals(&model), ["220", "120", "3"]);
}

#[test]
fn subtotal_undo_redo_when_no_row_changes() {
    let mut model = subtotals_model();
    // The same rows that the filter hides
    model.set_rows_hidden(0, 3, 3, true).unwrap();
    model.set_rows_hidden(0, 5, 5, true).unwrap();
    assert_eq!(subtotals(&model), ["150", "120", "5"]);
    model
        .set_auto_filter(0, auto_filter(false, Some("20")))
        .unwrap();
    assert_eq!(subtotals(&model), ["120", "120", "3"]);
    model.undo().unwrap();
    assert_eq!(subtotals(&model), ["150", "120", "5"]);
    model.redo().unwrap();
    assert_eq!(subtotals(&model), ["120", "120", "3"]);
}

/// Copies A2:C6 of the sample with a formula in column C, filtered to
/// Amount > 25 (rows 3 and 5 hidden), and pastes it at the given cell.
fn copy_filtered_and_paste(is_cut: bool, row: i32, column: i32) -> (UserModel<'static>, String) {
    let mut model = sample_model();
    for row in 2..=6 {
        model
            .set_user_input(0, row, 3, &format!("=B{row}*2"))
            .unwrap();
    }
    model
        .set_auto_filter(0, auto_filter(false, Some("25")))
        .unwrap();
    model.set_selected_cell(2, 1).unwrap();
    model.set_selected_range(2, 1, 6, 3).unwrap();
    let clipboard = model.copy_to_clipboard().unwrap();
    model.set_selected_cell(row, column).unwrap();
    model
        .paste_from_clipboard(0, clipboard.range, &clipboard.data, is_cut)
        .unwrap();
    (model, clipboard.csv)
}

/// The formatted values of `rows` x `columns`, a row per line
fn block(
    model: &UserModel,
    rows: std::ops::RangeInclusive<i32>,
    columns: std::ops::RangeInclusive<i32>,
) -> String {
    rows.map(|row| {
        columns
            .clone()
            .map(|column| model.get_formatted_cell_value(0, row, column).unwrap())
            .collect::<Vec<String>>()
            .join(" ")
    })
    .collect::<Vec<String>>()
    .join("\n")
}

#[test]
fn copy_skips_filtered_rows() {
    let (model, csv) = copy_filtered_and_paste(false, 10, 5);
    assert_eq!(state(&model), "c (a) e (b) d = 120");
    // Like in Excel only the visible rows are copied, one under the other
    assert_eq!(csv, "c\t30\t60\ne\t50\t100\nd\t40\t80");
    assert_eq!(block(&model, 10..=14, 5..=6), "c 30\ne 50\nd 40\n \n ");
    // A relative reference moves with its own row
    assert_eq!(model.get_cell_content(0, 10, 7).unwrap(), "=F10*2");
    assert_eq!(model.get_cell_content(0, 11, 7).unwrap(), "=F11*2");
    assert_eq!(model.get_cell_content(0, 12, 7).unwrap(), "=F12*2");
    assert_eq!(block(&model, 10..=12, 7..=7), "60\n100\n80");
}

#[test]
fn copy_of_filtered_rows_keeps_the_cells_below_the_paste() {
    let mut model = sample_model();
    model.set_user_input(0, 13, 5, "keep").unwrap();
    model
        .set_auto_filter(0, auto_filter(false, Some("25")))
        .unwrap();
    model.set_selected_cell(2, 1).unwrap();
    model.set_selected_range(2, 1, 6, 2).unwrap();
    let clipboard = model.copy_to_clipboard().unwrap();
    model.set_selected_cell(10, 5).unwrap();
    model
        .paste_from_clipboard(0, clipboard.range, &clipboard.data, false)
        .unwrap();
    assert_eq!(block(&model, 10..=13, 5..=6), "c 30\ne 50\nd 40\nkeep ");
    model.undo().unwrap();
    assert_eq!(block(&model, 10..=13, 5..=6), " \n \n \nkeep ");
}

#[test]
fn cut_still_moves_filtered_rows() {
    // Like in Excel a cut moves the hidden rows too
    let (model, _) = copy_filtered_and_paste(true, 10, 5);
    assert_eq!(
        block(&model, 10..=14, 5..=6),
        "c 30\na 10\ne 50\nb 20\nd 40"
    );
}

#[test]
fn copy_keeps_rows_hidden_by_hand_without_a_filter() {
    let mut model = sample_model();
    model.set_rows_hidden(0, 3, 3, true).unwrap();
    model.set_selected_cell(2, 1).unwrap();
    model.set_selected_range(2, 1, 4, 2).unwrap();
    let clipboard = model.copy_to_clipboard().unwrap();
    assert_eq!(clipboard.csv, "c\t30\na\t10\ne\t50");
}

#[test]
fn copy_of_filtered_rows_moves_merges_with_their_rows() {
    let mut model = sample_model();
    // D4:E4 is on a visible row, D5:E6 loses the hidden row 5
    model
        .merge_cells(&Area {
            sheet: 0,
            row: 4,
            column: 4,
            width: 2,
            height: 1,
        })
        .unwrap();
    model
        .merge_cells(&Area {
            sheet: 0,
            row: 5,
            column: 4,
            width: 2,
            height: 2,
        })
        .unwrap();
    model
        .set_auto_filter(0, auto_filter(false, Some("25")))
        .unwrap();
    model.set_selected_cell(2, 1).unwrap();
    model.set_selected_range(2, 1, 6, 5).unwrap();
    let clipboard = model.copy_to_clipboard().unwrap();
    model.set_selected_cell(10, 1).unwrap();
    model
        .paste_from_clipboard(0, clipboard.range, &clipboard.data, false)
        .unwrap();
    let pasted: Vec<(i32, i32, i32, i32)> = model
        .get_merged_cells(0)
        .unwrap()
        .iter()
        .filter(|m| m.row >= 10)
        .map(|m| (m.row, m.column, m.width, m.height))
        .collect();
    assert_eq!(pasted, vec![(11, 4, 2, 1), (12, 4, 2, 1)]);
}

#[test]
fn copy_of_filtered_rows_moves_conditional_formats_with_their_rows() {
    use crate::cf_types::{CfRuleInput, Cfvo, ColorScaleThreshold};
    use crate::types::Color;
    let rule = || CfRuleInput::ColorScale {
        thresholds: vec![
            ColorScaleThreshold {
                cfvo: Cfvo::Min,
                color: Color::Rgb("#FF0000".to_string()),
            },
            ColorScaleThreshold {
                cfvo: Cfvo::Max,
                color: Color::Rgb("#00FF00".to_string()),
            },
        ],
    };
    let mut model = sample_model();
    // A3 is on a hidden row
    for range in ["A3", "A4", "A6", "A2:A6"] {
        model.add_conditional_formatting(0, range, rule()).unwrap();
    }
    model
        .set_auto_filter(0, auto_filter(false, Some("25")))
        .unwrap();
    model.set_selected_cell(2, 1).unwrap();
    model.set_selected_range(2, 1, 6, 2).unwrap();
    let clipboard = model.copy_to_clipboard().unwrap();
    model.set_selected_cell(10, 6).unwrap();
    model
        .paste_from_clipboard(0, clipboard.range, &clipboard.data, false)
        .unwrap();
    let mut pasted: Vec<String> = model
        .get_conditional_formatting_list(0)
        .unwrap()
        .into_iter()
        .map(|cf| cf.range)
        .filter(|range| range.starts_with('F'))
        .collect();
    pasted.sort();
    assert_eq!(pasted, vec!["F10:F12", "F11", "F12"]);
}
