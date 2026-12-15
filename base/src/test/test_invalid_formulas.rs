#![allow(clippy::unwrap_used)]

// A formula that cannot be parsed is kept as it was typed and evaluates to
// #ERROR!. The other formulas of a sheet are stored in R1C1 and in English; an
// invalid one is stored in A1 with the locale and the language it was typed in.
// All of them are parsed again when the workbook is loaded or its sheets or
// names change.

use crate::expressions::parser::Node;
use crate::model::DefinedNameEntry;
use crate::test::util::new_empty_model;
use crate::types::{InvalidFormula, StoredFormula};
use crate::Model;

/// Not valid in A1, but valid in R1C1
const FORMULAS: [&str; 4] = ["=R1C2", "=R[-1]C[2]+0", "=SUM(R1C2:R2C2)", "=1+R[1]C[1]"];

fn model_with_invalid_formulas<'a>() -> Model<'a> {
    let mut model = new_empty_model();
    model._set("B1", "42");
    for (index, formula) in FORMULAS.iter().enumerate() {
        model._set(&format!("D{}", index + 4), formula);
    }
    model.evaluate();
    model
}

#[track_caller]
fn assert_still_invalid(model: &Model, sheet: &str) {
    for (index, formula) in FORMULAS.iter().enumerate() {
        let cell = format!("{sheet}!D{}", index + 4);
        assert_eq!(model._get_text(&cell), "#ERROR!", "{cell}: {formula}");
        assert_eq!(model._get_formula(&cell), *formula, "{cell}");
    }
}

#[test]
fn invalid_when_typed() {
    assert_still_invalid(&model_with_invalid_formulas(), "Sheet1");
}

#[test]
fn still_invalid_after_reload() {
    let mut model = model_with_invalid_formulas();
    let stored = model.workbook.worksheets[0].shared_formulas.clone();
    // more than once: what is stored must not change either
    for _ in 0..3 {
        let bytes = model.to_bytes();
        model = Model::from_bytes(&bytes, "en").unwrap();
        model.evaluate();
        assert_still_invalid(&model, "Sheet1");
        assert_eq!(model.workbook.worksheets[0].shared_formulas, stored);
    }
}

#[test]
fn still_invalid_after_sheet_changes() {
    let mut model = model_with_invalid_formulas();
    model.new_sheet();
    assert_still_invalid(&model, "Sheet1");

    model.rename_sheet("Sheet1", "Data").unwrap();
    assert_still_invalid(&model, "Data");

    let (copy, _) = model.duplicate_sheet(0).unwrap();
    model.rename_sheet(&copy, "Copy").unwrap();
    assert_still_invalid(&model, "Data");
    assert_still_invalid(&model, "Copy");
}

#[test]
fn still_invalid_after_renaming_a_name() {
    let mut model = model_with_invalid_formulas();
    model
        .new_defined_name(DefinedNameEntry::new("MyName", "Sheet1!$B$1"))
        .unwrap();
    model
        .update_defined_name(
            "MyName",
            None,
            DefinedNameEntry::new("Other", "Sheet1!$B$1"),
        )
        .unwrap();
    assert_still_invalid(&model, "Sheet1");
}

#[test]
fn the_error_message_survives_the_reload() {
    let mut model = new_empty_model();
    model._set("A1", "=SUM(1,2))");
    let expected = model.parsed_formulas[0][0].0.clone();
    let model = Model::from_bytes(&model.to_bytes(), "en").unwrap();
    assert_eq!(model.parsed_formulas[0][0].0, expected);
}

// In German the decimal separator is the comma: `1.5` is not a number
#[test]
fn invalid_in_the_locale_of_the_workbook() {
    let mut model = Model::new_empty("model", "de", "UTC", "de").unwrap();
    model._set("A1", "=1.5+1");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "#ERROR!");

    let mut model = Model::from_bytes(&model.to_bytes(), "de").unwrap();
    model.evaluate();
    assert_eq!(model._get_text("A1"), "#ERROR!");
    assert_eq!(model._get_formula("A1"), "=1.5+1");
}

// The stored formulas are in English, whatever the locale of the workbook is
#[test]
fn valid_formulas_follow_renames_in_any_locale() {
    let mut model = Model::new_empty("model", "de", "UTC", "de").unwrap();
    let name = model.workbook.worksheets[0].get_name();
    model
        .new_defined_name(DefinedNameEntry::new("MyName", &format!("{name}!$B$1")))
        .unwrap();
    model._set("B1", "40");
    model._set("A1", &format!("=SUMME({name}!B1;1,5;MyName)"));
    model.evaluate();
    assert_eq!(model._get_text("A1"), "81,5");

    model.rename_sheet(&name, "Renamed").unwrap();
    assert_eq!(model._get_text("Renamed!A1"), "81,5");
    assert_eq!(
        model._get_formula("Renamed!A1"),
        "=SUMME(Renamed!B1;1,5;MyName)"
    );

    model
        .update_defined_name(
            "MyName",
            None,
            DefinedNameEntry::new("Other", "Renamed!$B$1"),
        )
        .unwrap();
    assert_eq!(model._get_text("Renamed!A1"), "81,5");
    assert_eq!(
        model._get_formula("Renamed!A1"),
        "=SUMME(Renamed!B1;1,5;Other)"
    );

    let (copy, _) = model.duplicate_sheet(0).unwrap();
    assert_eq!(model._get_text(&format!("{copy}!A1")), "81,5");
    assert_eq!(
        model._get_formula(&format!("{copy}!A1")),
        format!("=SUMME('{copy}'!B1;1,5;Other)")
    );
}

fn invalid(formula: &str, locale: &str, language: &str) -> StoredFormula {
    StoredFormula::Invalid(Box::new(InvalidFormula {
        formula: formula.to_string(),
        locale: locale.to_string(),
        language: language.to_string(),
    }))
}

#[test]
fn stored_with_its_locale_and_language() {
    let mut model = Model::new_empty("model", "de", "UTC", "es").unwrap();
    model._set("A1", "=1.5+1");
    model._set("A2", "=1,5+1");
    // the same invalid text is kept once...
    model._set("A3", "=1.5+1");
    // ...unless it is typed in another locale or language
    model.set_language("en").unwrap();
    model._set("A4", "=1.5+1");
    let stored = [
        invalid("1.5+1", "de", "es"),
        StoredFormula::Valid("1.5+1".to_string()),
        invalid("1.5+1", "de", "en"),
    ];
    assert_eq!(model.workbook.worksheets[0].shared_formulas, stored);

    // It does not matter in which language the workbook is opened, or if its
    // locale changes
    let mut model = Model::from_bytes(&model.to_bytes(), "fr").unwrap();
    model.set_locale("en").unwrap();
    model.rename_sheet("Hoja1", "Data").ok();
    model.new_sheet();
    assert_eq!(model.workbook.worksheets[0].shared_formulas, stored);
    for index in [0, 2] {
        assert!(matches!(
            *model.parsed_formulas[0][index].0,
            Node::ParseErrorKind(_)
        ));
    }
}

// An invalid formula is an error until it is typed again
#[test]
fn it_does_not_become_valid_by_itself() {
    let mut model = new_empty_model();
    model._set("A1", "=Sheet2!MyName");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "#ERROR!");
    model.new_sheet();
    model
        .new_defined_name(DefinedNameEntry::new("MyName", "Sheet1!$B$1").scope(1))
        .unwrap();
    model._set("B1", "42");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "#ERROR!");
    assert_eq!(model._get_formula("A1"), "=Sheet2!MyName");

    model._set("A1", "=Sheet2!MyName");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "42");
}
