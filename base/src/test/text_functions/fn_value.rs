#![allow(clippy::unwrap_used)]

use crate::test::util::new_empty_model;

#[test]
fn value_accounting_parentheses() {
    let mut model = new_empty_model();
    model._set("A1", r#"=VALUE("(5)")"#);
    model._set("A2", r#"=VALUE("($1,000)")"#);
    model._set("A3", r#"=VALUE("($1,000.50)")"#);
    model._set("A4", r#"=VALUE("(5.5)")"#);
    model._set("A5", r#"=VALUE("( 5 )")"#);
    model._set("A6", r#"=VALUE("$(5)")"#);
    model._set("A7", r#"=VALUE("(5%)")"#);
    model._set("A8", r#"=VALUE("(5)%")"#);
    model._set("A9", r#"=VALUE("(1.5E-2)")"#);
    model._set("A10", r#"=VALUE("(-5)")"#);
    model._set("A11", r#"=VALUE("(+5)")"#);
    model._set("A12", r#"=VALUE("((5))")"#);
    model._set("A13", r#"=VALUE("(5")"#);
    model._set("A14", r#"=VALUE("5)")"#);
    model._set("A15", r#"=VALUE("()")"#);
    model._set("A16", r#"=VALUE("-(5)")"#);
    model._set("A17", r#"=VALUE("($5%)")"#);
    model.evaluate();

    assert_eq!(model._get_text("A1"), "-5");
    assert_eq!(model._get_text("A2"), "-1000");
    assert_eq!(model._get_text("A3"), "-1000.5");
    assert_eq!(model._get_text("A4"), "-5.5");
    assert_eq!(model._get_text("A5"), "-5");
    assert_eq!(model._get_text("A6"), "-5");
    assert_eq!(model._get_text("A7"), "-0.05");
    assert_eq!(model._get_text("A8"), "-0.05");
    assert_eq!(model._get_text("A9"), "-0.015");
    assert_eq!(model._get_text("A10"), *"#VALUE!");
    assert_eq!(model._get_text("A11"), *"#VALUE!");
    assert_eq!(model._get_text("A12"), *"#VALUE!");
    assert_eq!(model._get_text("A13"), *"#VALUE!");
    assert_eq!(model._get_text("A14"), *"#VALUE!");
    assert_eq!(model._get_text("A15"), *"#VALUE!");
    assert_eq!(model._get_text("A16"), *"#VALUE!");
    assert_eq!(model._get_text("A17"), *"#VALUE!");
}

#[test]
fn arithmetic_coerces_accounting_parentheses() {
    let mut model = new_empty_model();
    model._set("A1", r#"="(5)"+1"#);
    model._set("A2", r#"="($1,000)"+1"#);
    model._set("A3", r#"="(5%)"*2"#);
    model._set("B1", r#"="(5)""#);
    model._set("B2", "=B1+1");
    model._set("C1", r#"="(-5)"+1"#);
    model._set("C2", r#"="()" + 1"#);
    model.evaluate();

    assert_eq!(model._get_text("A1"), "-4");
    assert_eq!(model._get_text("A2"), "-999");
    assert_eq!(model._get_text("A3"), "-0.1");
    assert_eq!(model._get_text("B1"), "(5)");
    assert_eq!(model._get_text("B2"), "-4");
    assert_eq!(model._get_text("C1"), *"#VALUE!");
    assert_eq!(model._get_text("C2"), *"#VALUE!");
}

/// Desktop Excel en-US, 2026-12-12.
#[test]
fn value_excel_verified_accounting_edges() {
    let mut model = new_empty_model();
    model._set("A1", r#"=VALUE("$ (5)")"#);
    model._set("A2", r#"=VALUE("(5) %")"#);
    model._set("A3", r#"=VALUE("$(5)%")"#);
    model._set("A4", r#"=VALUE("(5$)")"#);
    model._set("A5", r#"=VALUE("%(5)")"#);
    model._set("A6", r#"=VALUE("(%5)")"#);
    model._set("A7", r#"=VALUE("(1/2/2024)")"#);
    model._set("A8", r#"=VALUE("(5%)%")"#);
    model._set("A9", r#"=VALUE("%(5)%")"#);
    model.evaluate();

    assert_eq!(model._get_text("A1"), "-5");
    assert_eq!(model._get_text("A2"), "-0.05");
    assert_eq!(model._get_text("A3"), *"#VALUE!");
    assert_eq!(model._get_text("A4"), *"#VALUE!");
    assert_eq!(model._get_text("A5"), "-0.05");
    assert_eq!(model._get_text("A6"), "-0.05");
    assert_eq!(model._get_text("A7"), *"#VALUE!");
    assert_eq!(model._get_text("A8"), *"#VALUE!");
    assert_eq!(model._get_text("A9"), *"#VALUE!");
}
