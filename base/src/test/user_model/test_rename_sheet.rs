#![allow(clippy::unwrap_used)]

use crate::cf_types::{CfRule, CfRuleInput};
use crate::model::DefinedNameEntry;
use crate::test::user_model::util::new_empty_user_model;
use crate::types::{Color, Dxf, Fill};

#[test]
fn basic_rename() {
    let mut model = new_empty_user_model();
    model.rename_sheet(0, "NewSheet").unwrap();
    assert_eq!(model.get_worksheets_properties()[0].name, "NewSheet");
}

#[test]
fn rename_with_same_name() {
    let mut model = new_empty_user_model();
    model.rename_sheet(0, "Sheet1").unwrap();
    assert_eq!(model.get_worksheets_properties()[0].name, "Sheet1");
}

#[test]
fn undo_redo() {
    let mut model = new_empty_user_model();
    model.rename_sheet(0, "NewSheet").unwrap();
    model.undo().unwrap();
    assert_eq!(model.get_worksheets_properties()[0].name, "Sheet1");
    model.redo().unwrap();
    assert_eq!(model.get_worksheets_properties()[0].name, "NewSheet");

    let send_queue = model.flush_send_queue();

    let mut model2 = new_empty_user_model();
    model2.apply_external_diffs(&send_queue).unwrap();
    assert_eq!(model.get_worksheets_properties()[0].name, "NewSheet");
}

#[test]
fn errors() {
    let mut model = new_empty_user_model();
    assert_eq!(
        model.rename_sheet(0, ""),
        Err("Invalid name for a sheet: ''.".to_string())
    );
    assert_eq!(
        model.rename_sheet(1, "Hello"),
        Err("Invalid sheet index".to_string())
    );
}

fn red_fill() -> Dxf {
    Dxf {
        fill: Some(Fill {
            color: Color::Rgb("#FF0000".to_string()),
        }),
        font: None,
        border: None,
        num_fmt: None,
        alignment: None,
    }
}

#[test]
fn rename_updates_conditional_formatting() {
    let mut model = new_empty_user_model();
    model.new_sheet().unwrap();
    model
        .add_conditional_formatting(
            0,
            "A1:A5",
            CfRuleInput::Formula {
                formula: "=$A1>Sheet2!$A$1".to_string(),
                format: red_fill(),
                stop_if_true: false,
            },
        )
        .unwrap();
    model.rename_sheet(1, "Limits").unwrap();
    let rule = &model.model.workbook.worksheets[0].conditional_formatting[0].cf_rule;
    assert!(
        matches!(rule, CfRule::Formula { formula, .. } if formula == "=$A1>Limits!$A$1"),
        "unexpected rule: {rule:?}"
    );
}

#[test]
fn rename_in_spanish_keeps_names_and_cf_in_english() {
    let mut model = new_empty_user_model();
    model.new_sheet().unwrap();
    model.set_language("es").unwrap();
    model
        .new_defined_name(DefinedNameEntry::new("Umbral", "=SI(Sheet2!$A$1>0,1,2)"))
        .unwrap();
    model
        .add_conditional_formatting(
            0,
            "A1:A5",
            CfRuleInput::Formula {
                formula: "=SI($A1>Sheet2!$A$1,VERDADERO,FALSO)".to_string(),
                format: red_fill(),
                stop_if_true: false,
            },
        )
        .unwrap();
    model.rename_sheet(1, "Limits").unwrap();

    assert_eq!(
        model.model.workbook.defined_names[0].formula,
        "=IF(Limits!$A$1>0,1,2)"
    );
    let rule = &model.model.workbook.worksheets[0].conditional_formatting[0].cf_rule;
    assert!(
        matches!(rule, CfRule::Formula { formula, .. } if formula == "=IF($A1>Limits!$A$1,TRUE,FALSE)"),
        "unexpected rule: {rule:?}"
    );
    // Still displayed in the active language
    assert_eq!(
        model.get_defined_name_list()[0].formula,
        "=SI(Limits!$A$1>0,1,2)"
    );
}
