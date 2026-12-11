#![allow(clippy::unwrap_used)]

use crate::expressions::token::Error;
use crate::test::user_model::util::new_empty_user_model;
use crate::types::FormulaValue;
use crate::UserModel;

#[test]
fn evaluate_formula_in_the_context_of_a_cell() {
    let mut model = new_empty_user_model();
    for (index, value) in ["4", "7", "7", "9"].iter().enumerate() {
        model.set_user_input(0, index as i32 + 1, 2, value).unwrap();
    }

    assert_eq!(
        model
            .evaluate_formula(0, 2, 2, "=AND(B2>0,COUNTIF($B$1:$B$4,B2)=1)")
            .unwrap(),
        FormulaValue::Boolean(false)
    );
    // Without the "="
    assert_eq!(
        model
            .evaluate_formula(0, 4, 2, "AND(B4>0,COUNTIF($B$1:$B$4,B4)=1)")
            .unwrap(),
        FormulaValue::Boolean(true)
    );
    // The formula is evaluated in the cell
    assert_eq!(
        model
            .evaluate_formula(0, 4, 3, "=ROW()*10+COLUMN()")
            .unwrap(),
        FormulaValue::Number(43.0)
    );
    // An array or a range gives its top-left value
    assert_eq!(
        model.evaluate_formula(0, 1, 1, "=B2:B4*10").unwrap(),
        FormulaValue::Number(70.0)
    );
    assert_eq!(
        model.evaluate_formula(0, 1, 1, "=B3:B4").unwrap(),
        FormulaValue::Number(7.0)
    );
    let value = model.evaluate_formula(0, 1, 1, "=1/0").unwrap();
    assert!(matches!(value, FormulaValue::Error { ei: Error::DIV, .. }));

    // Errors
    assert!(model.evaluate_formula(0, 1, 1, "=SUM(1,").is_err());
    assert!(model.evaluate_formula(0, 0, 1, "=1").is_err());
    assert!(model.evaluate_formula(9, 1, 1, "=1").is_err());

    // Nothing was stored
    assert_eq!(model.get_cell_content(0, 1, 1).unwrap(), "");
    assert_eq!(model.get_cell_content(0, 2, 2).unwrap(), "7");
    assert_eq!(model.get_cell_content(0, 4, 3).unwrap(), "");
    assert!(model.can_undo());
    model.undo().unwrap();
    model.undo().unwrap();
    model.undo().unwrap();
    model.undo().unwrap();
    assert!(!model.can_undo());
}

#[test]
fn evaluate_formula_is_english_whatever_the_locale() {
    let mut model = UserModel::new_empty("model", "fr", "UTC", "fr").unwrap();
    model.set_user_input(0, 1, 1, "1,5").unwrap();
    let value = model.evaluate_formula(0, 1, 2, "=A1*2+SUM(1,0.5)").unwrap();
    assert_eq!(value, FormulaValue::Number(4.5));
    // The model's own language and locale do not parse
    assert!(model.evaluate_formula(0, 1, 2, "=SOMME(A1;0,5)").is_err());
    assert_eq!(model.get_cell_content(0, 1, 1).unwrap(), "1,5");
    assert_eq!(model.get_cell_content(0, 1, 2).unwrap(), "");
}

#[test]
fn evaluate_formula_never_changes_the_workbook() {
    let mut model = new_empty_user_model();
    model.pause_evaluation();
    model.set_user_input(0, 1, 1, "=1+1").unwrap();
    model.set_user_input(0, 2, 1, "=A1*10").unwrap();
    let before = model.to_bytes();
    assert_eq!(
        model.evaluate_formula(0, 5, 5, "=A2+1").unwrap(),
        FormulaValue::Number(21.0)
    );
    assert_eq!(model.to_bytes(), before);
}

#[test]
fn evaluate_formula_gives_a_union_the_value_a_cell_shows() {
    let mut model = new_empty_user_model();
    model.set_user_input(0, 1, 1, "1").unwrap();
    model.set_user_input(0, 1, 2, "2").unwrap();
    model.set_user_input(0, 3, 3, "=(A1,B1)").unwrap();
    let value = model.evaluate_formula(0, 3, 4, "=(A1,B1)").unwrap();
    assert_eq!(model.get_formatted_cell_value(0, 3, 3).unwrap(), "#VALUE!");
    assert!(matches!(
        value,
        FormulaValue::Error {
            ei: Error::VALUE,
            ..
        }
    ));
    // A function that takes references reads the union
    assert_eq!(
        model.evaluate_formula(0, 3, 4, "=SUM((A1,B1))").unwrap(),
        FormulaValue::Number(3.0)
    );
}
