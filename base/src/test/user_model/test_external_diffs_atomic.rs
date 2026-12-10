#![allow(clippy::unwrap_used)]

use crate::{test::util::new_empty_model, UserModel};

// Builds a model with two formulas, replaces A2 and undoes it, and drops the
// diffs that created the formulas, so that the queue carries a cell that points at formula 1.
fn queue_with_dangling_formula() -> Vec<u8> {
    let mut source = UserModel::from_model(new_empty_model());
    source.set_user_input(0, 1, 1, "=1+1").unwrap();
    source.set_user_input(0, 2, 1, "=2+2").unwrap();
    source.flush_send_queue();
    source.set_user_input(0, 2, 1, "5").unwrap();
    source.undo().unwrap();
    source.flush_send_queue()
}

#[test]
fn external_diffs_with_unknown_formula_are_rejected_and_model_is_unchanged() {
    let queue = queue_with_dangling_formula();

    let mut target = UserModel::from_model(new_empty_model());
    target.set_user_input(0, 1, 1, "=1+1").unwrap();
    target.set_user_input(0, 2, 1, "7").unwrap();
    let before = target.model.workbook.clone();

    let result = target.apply_external_diffs(&queue);

    assert!(result.unwrap_err().contains("formula index 1"));
    assert_eq!(target.model.workbook, before);
    // The model is still usable and evaluates without panicking.
    target.set_user_input(0, 3, 1, "=A1+A2").unwrap();
    assert_eq!(
        target.get_formatted_cell_value(0, 3, 1),
        Ok("9".to_string())
    );
}

#[test]
fn external_diffs_with_unknown_shared_string_are_rejected() {
    let mut source = UserModel::from_model(new_empty_model());
    source.set_user_input(0, 1, 1, "one").unwrap();
    source.set_user_input(0, 2, 1, "two").unwrap();
    source.flush_send_queue();
    source.set_user_input(0, 2, 1, "5").unwrap();
    source.undo().unwrap();
    let queue = source.flush_send_queue();

    let mut target = UserModel::from_model(new_empty_model());
    target.set_user_input(0, 2, 1, "7").unwrap();
    let before = target.model.workbook.clone();

    assert!(target.apply_external_diffs(&queue).is_err());
    assert_eq!(target.model.workbook, before);
}

#[test]
fn external_diffs_with_unknown_sheet_are_rejected() {
    let mut source = UserModel::from_model(new_empty_model());
    source.new_sheet().unwrap();
    source.flush_send_queue();
    source.set_user_input(1, 1, 1, "3").unwrap();
    let queue = source.flush_send_queue();

    let mut target = UserModel::from_model(new_empty_model());
    target.set_user_input(0, 1, 1, "7").unwrap();
    let before = target.model.workbook.clone();

    assert!(target.apply_external_diffs(&queue).is_err());
    assert_eq!(target.model.workbook, before);
}
