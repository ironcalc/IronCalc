#![allow(clippy::unwrap_used)]

//! A conditional formatting rule only references its format (dxf) by index
//! into the workbook's dxf table. A model replaying the diff queue
//! (`flush_send_queue` / `apply_external_diffs`) must end up with the same
//! rules AND the same dxfs, also through undo and redo.

use crate::{
    cf_types::{CfRuleInput, ValueOperator},
    test::user_model::util::new_empty_user_model,
    test::util::new_empty_model,
    types::{Color, Dxf, DxfFont, Fill, NumFmt},
    UserModel,
};

fn dxf(fill: &str, font: &str, bold: bool, format_code: &str) -> Dxf {
    Dxf {
        font: Some(DxfFont {
            b: Some(bold),
            color: Color::Rgb(font.to_string()),
            ..Default::default()
        }),
        fill: Some(Fill {
            color: Color::Rgb(fill.to_string()),
        }),
        num_fmt: Some(NumFmt {
            num_fmt_id: 164,
            format_code: format_code.to_string(),
        }),
        ..Default::default()
    }
}

fn greater_than(value: &str, format: Dxf) -> CfRuleInput {
    CfRuleInput::CellIs {
        operator: ValueOperator::GreaterThan,
        formula: value.to_string(),
        formula2: None,
        format,
        stop_if_true: false,
    }
}

fn receiver<'a>() -> UserModel<'a> {
    UserModel::from_model(new_empty_model())
}

/// Same rules (storage order, ranges, rules, priorities, dxf ids), same dxf
/// table, and the same rendered cells.
fn assert_in_sync(a: &UserModel, b: &UserModel) {
    let (ma, mb) = (a.get_model(), b.get_model());
    assert_eq!(
        ma.workbook.worksheet(0).unwrap().conditional_formatting,
        mb.workbook.worksheet(0).unwrap().conditional_formatting
    );
    assert_eq!(ma.workbook.styles.dxfs, mb.workbook.styles.dxfs);
    for row in 1..=3 {
        assert_eq!(
            a.get_extended_cell_style(0, row, 1).unwrap().style,
            b.get_extended_cell_style(0, row, 1).unwrap().style
        );
        assert_eq!(
            a.get_formatted_cell_value(0, row, 1).unwrap(),
            b.get_formatted_cell_value(0, row, 1).unwrap()
        );
    }
}

fn three_values<'a>() -> UserModel<'a> {
    let mut model = new_empty_user_model();
    model.set_user_input(0, 1, 1, "5").unwrap();
    model.set_user_input(0, 2, 1, "15").unwrap();
    model.set_user_input(0, 3, 1, "25").unwrap();
    model
}

#[test]
fn add_rule_with_dxf_replays_format() {
    let mut model1 = three_values();
    let format = dxf("#FFEB9C", "#9C5700", true, "0.00");
    model1
        .add_conditional_formatting(0, "A1:A3", greater_than("10", format.clone()))
        .unwrap();
    let queue = model1.flush_send_queue();

    let mut model2 = receiver();
    model2.apply_external_diffs(&queue).unwrap();

    assert_eq!(
        model2.get_dxf_for_conditional_formatting(0, 0).unwrap(),
        Some(format)
    );
    let style = model2.get_extended_cell_style(0, 2, 1).unwrap().style;
    assert_eq!(style.fill.color, Color::Rgb("#FFEB9C".to_string()));
    assert_eq!(style.font.color, Color::Rgb("#9C5700".to_string()));
    assert!(style.font.b);
    assert_eq!(style.num_fmt, "0.00");
    // A1 (5) does not match: no overlay
    let style = model2.get_extended_cell_style(0, 1, 1).unwrap().style;
    assert!(!style.font.b);
    assert_in_sync(&model1, &model2);
}

#[test]
fn update_dxf_undo_redo_replayed_step_by_step() {
    let mut model1 = three_values();
    let mut model2 = receiver();
    model2
        .apply_external_diffs(&model1.flush_send_queue())
        .unwrap();

    let first = dxf("#FFEB9C", "#9C5700", true, "0.00");
    let second = dxf("#C6EFCE", "#006100", false, "0.0%");
    model1
        .add_conditional_formatting(0, "A1:A3", greater_than("10", first.clone()))
        .unwrap();
    model2
        .apply_external_diffs(&model1.flush_send_queue())
        .unwrap();
    assert_in_sync(&model1, &model2);

    model1
        .update_conditional_formatting(0, 0, "A1:A3", greater_than("20", second.clone()))
        .unwrap();
    model2
        .apply_external_diffs(&model1.flush_send_queue())
        .unwrap();
    assert_in_sync(&model1, &model2);
    assert_eq!(
        model2.get_dxf_for_conditional_formatting(0, 0).unwrap(),
        Some(second.clone())
    );

    model1.undo().unwrap();
    model2
        .apply_external_diffs(&model1.flush_send_queue())
        .unwrap();
    assert_in_sync(&model1, &model2);
    assert_eq!(
        model2.get_dxf_for_conditional_formatting(0, 0).unwrap(),
        Some(first.clone())
    );

    model1.undo().unwrap();
    model2
        .apply_external_diffs(&model1.flush_send_queue())
        .unwrap();
    assert_in_sync(&model1, &model2);
    assert!(model2
        .get_conditional_formatting_list(0)
        .unwrap()
        .is_empty());

    model1.redo().unwrap();
    model1.redo().unwrap();
    model2
        .apply_external_diffs(&model1.flush_send_queue())
        .unwrap();
    assert_in_sync(&model1, &model2);
    assert_eq!(
        model2.get_dxf_for_conditional_formatting(0, 0).unwrap(),
        Some(second)
    );
}

#[test]
fn whole_session_replayed_in_one_queue() {
    let mut model1 = three_values();
    model1
        .add_conditional_formatting(
            0,
            "A1:A3",
            greater_than("10", dxf("#FFEB9C", "#9C5700", true, "0.00")),
        )
        .unwrap();
    model1
        .add_conditional_formatting(
            0,
            "A1:A3",
            greater_than("20", dxf("#FFC7CE", "#9C0006", true, "#,##0")),
        )
        .unwrap();
    model1
        .update_conditional_formatting(
            0,
            0,
            "A1:A2",
            greater_than("1", dxf("#C6EFCE", "#006100", false, "0.0%")),
        )
        .unwrap();
    model1.raise_conditional_formatting_priority(0, 0).unwrap();
    model1.undo().unwrap();
    model1.undo().unwrap();
    model1.redo().unwrap();
    model1.lower_conditional_formatting_priority(0, 1).unwrap();
    model1.delete_conditional_formatting(0, 0).unwrap();
    model1.undo().unwrap();

    let mut model2 = receiver();
    model2
        .apply_external_diffs(&model1.flush_send_queue())
        .unwrap();
    assert_in_sync(&model1, &model2);
    assert_eq!(model2.get_conditional_formatting_list(0).unwrap().len(), 2);
}

#[test]
fn receiver_with_shorter_dxf_table_gets_same_index() {
    // A receiver whose dxf table lags behind still lands the dxf on the index
    // the rule references.
    let mut model1 = three_values();
    model1
        .add_conditional_formatting(
            0,
            "A1",
            greater_than("100", dxf("#000000", "#FFFFFF", false, "0")),
        )
        .unwrap();
    let mut model2 = receiver();
    model2
        .apply_external_diffs(&model1.flush_send_queue())
        .unwrap();
    model2.model.workbook.styles.dxfs.clear();

    let format = dxf("#FFEB9C", "#9C5700", true, "0.00");
    model1
        .add_conditional_formatting(0, "A1:A3", greater_than("10", format.clone()))
        .unwrap();
    model2
        .apply_external_diffs(&model1.flush_send_queue())
        .unwrap();
    assert_eq!(model2.get_model().workbook.styles.dxfs.len(), 2);
    assert_eq!(
        model2.get_dxf_for_conditional_formatting(0, 1).unwrap(),
        Some(format)
    );
}

#[test]
fn add_dxf_far_past_the_table_is_refused() {
    // The index comes from a queue: it must never drive an unbounded
    // allocation. Up to MAX_DXF_GAP missing entries are padded, beyond that
    // the diff is refused and the table is left alone.
    use crate::user_model::history::{Diff, DiffType, QueueDiffs, MAX_DXF_GAP};
    let queue = |index: u32| {
        bitcode::encode(&vec![QueueDiffs {
            r#type: DiffType::Redo,
            list: vec![Diff::AddDxf {
                index,
                dxf: Box::new(dxf("#FFEB9C", "#9C5700", true, "0.00")),
            }],
        }])
    };
    let mut model = receiver();
    let len = model.get_model().workbook.styles.dxfs.len();
    assert!(model.apply_external_diffs(&queue(u32::MAX)).is_err());
    assert!(model
        .apply_external_diffs(&queue((len + MAX_DXF_GAP + 1) as u32))
        .is_err());
    assert_eq!(model.get_model().workbook.styles.dxfs.len(), len);
    model
        .apply_external_diffs(&queue((len + MAX_DXF_GAP) as u32))
        .unwrap();
    assert_eq!(
        model.get_model().workbook.styles.dxfs.len(),
        len + MAX_DXF_GAP + 1
    );
}
