#![allow(clippy::unwrap_used)]

use crate::model::{DefinedNameEntry, NamedFunctionEntry};
use crate::test::util::new_empty_model;
use crate::types::NamedFunctionParameter;
use crate::Model;

pub fn new_german_empty_model<'a>() -> Model<'a> {
    Model::new_empty("model", "en", "UTC", "de").unwrap()
}

// Non-ASCII identifiers (e.g. =ä, =ы) must produce #NAME?, not #ERROR!.
// Excel treats any unrecognised name — including ones with non-ASCII letters — as a
// name error, never as a parse error.
#[test]
fn issue_751() {
    let mut model = new_german_empty_model();
    // Single non-ASCII letter (German umlaut)
    model._set("A1", "=ä");
    // Multi-character non-ASCII name (Cyrillic)
    model._set("A2", "=привет");
    // Mixed ASCII/non-ASCII
    model._set("A3", "=fórmula");

    model._set("B1", "1");
    model._set("B2", "2");
    model._set("B3", "3");
    model._set("B4", "4");
    model._set("B5", "5");
    model._set("B6", "=ZÄHLENWENN(B1:B5,\">2\")");

    model.evaluate();
    assert_eq!(model._get_text("A1"), "#NAME?");
    assert_eq!(model._get_text("A2"), "#NAME?");
    assert_eq!(model._get_text("A3"), "#NAME?");
    assert_eq!(model._get_text("B6"), *"3");
}

#[test]
fn defined_names() {
    let mut model = new_empty_model();
    model.new_sheet();
    model._set("A1", "5");
    model._set("Sheet2!A1", "7");
    model
        .new_defined_name(DefinedNameEntry::new("ñu", "Sheet1!$A$1"))
        .unwrap();
    model
        .new_defined_name(DefinedNameEntry::new("цена", "Sheet2!$A$1").scope(1))
        .unwrap();
    model._set("B1", "=ñu*2");
    // Names do not depend on the case
    model._set("B2", "=ÑU*2");
    // A name that is local to another sheet
    model._set("B3", "=Sheet2!цена");
    model._set("B4", "=цена");
    model.evaluate();
    assert_eq!(model._get_text("B1"), "10");
    assert_eq!(model._get_text("B2"), "10");
    assert_eq!(model._get_text("B3"), "7");
    assert_eq!(model._get_text("B4"), "#NAME?");
    assert_eq!(model._get_formula("B1"), "=ñu*2");
    assert_eq!(model._get_formula("B3"), "=Sheet2!цена");
}

#[test]
fn sheet_names() {
    let mut model = new_empty_model();
    model.new_sheet();
    model._set("Sheet2!A1", "5");
    model.rename_sheet("Sheet2", "Übersicht").unwrap();
    model._set("B1", "=Übersicht!A1+1");
    model.evaluate();
    assert_eq!(model._get_text("B1"), "6");
}

#[test]
fn let_and_lambda() {
    let mut model = new_empty_model();
    model._set("A1", "=LET(ñu, 2, ñu*3)");
    model._set("A2", "=LAMBDA(ä, ä+1)(2)");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "6");
    assert_eq!(model._get_text("A2"), "3");
}

#[test]
fn named_functions() {
    let mut model = new_empty_model();
    model
        .new_named_function(
            NamedFunctionEntry::new("ÁREA", "=ñ*2")
                .parameters(vec![NamedFunctionParameter::new("ñ")]),
        )
        .unwrap();
    model._set("A1", "=ÁREA(4)");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "8");
}
