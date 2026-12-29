#![allow(clippy::unwrap_used)]

// Pasting a clipboard copied in another workbook: the source sheet index
// belongs to that workbook, so the paste must not read or change it here.

use crate::cf_types::{CfRuleInput, Cfvo, ColorScaleThreshold};
use crate::expressions::types::Area;
use crate::test::user_model::util::new_empty_user_model;
use crate::types::{Color, MergedCell};
use crate::user_model::ClipboardData;
use crate::UserModel;

// Copies A1:A3 of the second sheet of a fresh workbook
fn copy_from_second_sheet() -> ((i32, i32, i32, i32), ClipboardData) {
    let mut source = new_empty_user_model();
    source.new_sheet().unwrap();
    source.set_user_input(1, 1, 1, "1").unwrap();
    source.set_user_input(1, 2, 1, "2").unwrap();
    source.set_user_input(1, 3, 1, "=A1+A2").unwrap();
    source.set_selected_sheet(1).unwrap();
    source.set_selected_range(1, 1, 3, 1).unwrap();
    let clipboard = source.copy_to_clipboard().unwrap();
    (clipboard.range, clipboard.data)
}

fn value(model: &UserModel, sheet: u32, row: i32, column: i32) -> String {
    model.get_formatted_cell_value(sheet, row, column).unwrap()
}

#[test]
fn paste_into_workbook_without_the_source_sheet() {
    let (range, data) = copy_from_second_sheet();
    let mut target = new_empty_user_model();
    target.set_selected_cell(1, 3).unwrap();
    target.paste_from_other_workbook(range, &data).unwrap();

    assert_eq!(value(&target, 0, 1, 3), "1");
    assert_eq!(value(&target, 0, 2, 3), "2");
    assert_eq!(target.get_cell_content(0, 3, 3).unwrap(), "=C1+C2");
    assert_eq!(value(&target, 0, 3, 3), "3");

    target.undo().unwrap();
    assert_eq!(value(&target, 0, 1, 3), "");
    assert_eq!(value(&target, 0, 3, 3), "");
}

#[test]
fn paste_ignores_merges_of_the_sheet_with_the_source_index() {
    let (range, data) = copy_from_second_sheet();
    let mut target = new_empty_user_model();
    target.new_sheet().unwrap();
    // The target's own second sheet has a merge where the source range was
    target
        .merge_cells(&Area {
            sheet: 1,
            row: 1,
            column: 1,
            width: 1,
            height: 2,
        })
        .unwrap();

    target.set_selected_sheet(0).unwrap();
    target.set_selected_cell(1, 3).unwrap();
    target.paste_from_other_workbook(range, &data).unwrap();

    assert_eq!(value(&target, 0, 1, 3), "1");
    assert_eq!(value(&target, 0, 2, 3), "2");
    assert!(target.get_merged_cells(0).unwrap().is_empty());
    assert_eq!(
        target.get_merged_cells(1).unwrap(),
        vec![MergedCell {
            row: 1,
            column: 1,
            width: 1,
            height: 2,
        }]
    );
}

#[test]
fn paste_ignores_conditional_formatting_of_the_sheet_with_the_source_index() {
    let (range, data) = copy_from_second_sheet();
    let mut target = new_empty_user_model();
    target.new_sheet().unwrap();
    // The target's own second sheet has a rule where the source range was
    target
        .add_conditional_formatting(
            1,
            "A1:A3",
            CfRuleInput::ColorScale {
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
            },
        )
        .unwrap();

    target.set_selected_sheet(0).unwrap();
    target.set_selected_cell(1, 3).unwrap();
    target.paste_from_other_workbook(range, &data).unwrap();

    assert!(target
        .get_conditional_formatting_list(0)
        .unwrap()
        .is_empty());
}
