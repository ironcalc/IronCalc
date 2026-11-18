#![allow(clippy::unwrap_used)]

use crate::filter_types::{
    AutoFilter, Filter, FilterColumn, FilterCondition, FilterOperator, SortCondition,
};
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
                    conditions: vec![FilterCondition {
                        operator: FilterOperator::GreaterThan,
                        value: value.to_string(),
                    }],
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

    model
        .set_auto_filter(0, auto_filter(false, Some("20")))
        .unwrap();
    assert_eq!(
        model.get_auto_filter(0),
        Ok(Some(auto_filter(false, Some("20"))))
    );
    // Nothing is hidden until it is applied
    assert_eq!(state(&model), INITIAL);

    // Replace it
    model.set_auto_filter(0, auto_filter(true, None)).unwrap();
    assert_eq!(model.get_auto_filter(0), Ok(Some(auto_filter(true, None))));

    model.undo().unwrap();
    assert_eq!(
        model.get_auto_filter(0),
        Ok(Some(auto_filter(false, Some("20"))))
    );
    model.undo().unwrap();
    assert_eq!(model.get_auto_filter(0), Ok(None));
    model.redo().unwrap();
    model.redo().unwrap();
    assert_eq!(model.get_auto_filter(0), Ok(Some(auto_filter(true, None))));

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
fn apply_filter_undo_redo() {
    let mut model = sample_model();
    model
        .set_auto_filter(0, auto_filter(false, Some("20")))
        .unwrap();
    model.apply_auto_filter(0).unwrap();
    // The subtotal is evaluated
    assert_eq!(state(&model), "c (a) e (b) d = 120");

    model.undo().unwrap();
    assert_eq!(state(&model), INITIAL);
    assert_eq!(
        model.get_auto_filter(0),
        Ok(Some(auto_filter(false, Some("20"))))
    );

    model.redo().unwrap();
    assert_eq!(state(&model), "c (a) e (b) d = 120");

    // Applying again changes nothing and leaves no history
    model.apply_auto_filter(0).unwrap();
    model.undo().unwrap();
    assert_eq!(state(&model), INITIAL);
}

#[test]
fn apply_sort_and_filter_undo_redo() {
    let mut model = sample_model();
    // A row that is hidden by hand and satisfies the filter is shown
    model.set_rows_hidden(0, 6, 6, true).unwrap();
    model.evaluate();
    assert_eq!(state(&model), "c a e b (d) = 110");

    model
        .set_auto_filter(0, auto_filter(true, Some("20")))
        .unwrap();
    model.apply_auto_filter(0).unwrap();
    assert_eq!(state(&model), "(a) (b) c d e = 120");

    model.undo().unwrap();
    assert_eq!(state(&model), "c a e b (d) = 110");
    model.redo().unwrap();
    assert_eq!(state(&model), "(a) (b) c d e = 120");

    // undo everything
    model.undo().unwrap();
    model.undo().unwrap();
    model.undo().unwrap();
    assert_eq!(state(&model), INITIAL);
    assert_eq!(model.get_auto_filter(0), Ok(None));
}

#[test]
fn delete_undo_redo() {
    let mut model = sample_model();
    // Without a filter there is nothing to delete, and no history
    model.delete_auto_filter(0).unwrap();

    model
        .set_auto_filter(0, auto_filter(true, Some("20")))
        .unwrap();
    model.apply_auto_filter(0).unwrap();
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

    // undo delete, apply and set
    model.undo().unwrap();
    model.undo().unwrap();
    model.undo().unwrap();
    assert_eq!(state(&model), INITIAL);
    assert_eq!(model.get_auto_filter(0), Ok(None));
}

#[test]
fn failed_sort_leaves_no_history() {
    let mut model = sample_model();
    model
        .set_user_array_formula(0, 3, 6, 1, 2, "=B3:B4")
        .unwrap();
    model
        .set_auto_filter(0, auto_filter(true, Some("20")))
        .unwrap();
    assert!(model.apply_auto_filter(0).is_err());
    assert_eq!(state(&model), INITIAL);
    // The last action is still setting the filter
    model.undo().unwrap();
    assert_eq!(model.get_auto_filter(0), Ok(None));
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
    model1.apply_auto_filter(0).unwrap();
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
