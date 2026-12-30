#![allow(clippy::panic)]

use crate::expressions::parser::Node;
use crate::expressions::token::{OpCompare, OpSum};
use crate::expressions::types::CellReferenceRC;
use std::collections::HashMap;

use crate::expressions::parser::tests::utils::{new_parser, to_english_localized_string};

#[test]
fn precedence_ast() {
    // Verify the AST structure: (A1:A3="Finance") + (B1:B3="HR") should parse as
    // OpSumKind(CompareKind(A1:A3, "Finance"), CompareKind(B1:B3, "HR"))
    let formula = r#"(A1:A3="Finance") + (B1:B3="HR")"#;
    let cell_reference = CellReferenceRC {
        sheet: "Sheet1".to_string(),
        row: 3,
        column: 3,
    };
    let worksheets = vec!["Sheet1".to_string()];
    let mut parser = new_parser(worksheets, vec![], HashMap::new());

    let parsed = parser.parse(formula, &cell_reference);

    match &parsed {
        Node::OpSumKind { kind, left, right } => {
            assert!(
                matches!(kind, OpSum::Add),
                "root should be Add, got {:?}",
                kind
            );
            assert!(
                matches!(
                    left.as_ref(),
                    Node::CompareKind {
                        kind: OpCompare::Equal,
                        ..
                    }
                ),
                "left of + should be CompareKind(=), got {:?}",
                left
            );
            assert!(
                matches!(
                    right.as_ref(),
                    Node::CompareKind {
                        kind: OpCompare::Equal,
                        ..
                    }
                ),
                "right of + should be CompareKind(=), got {:?}",
                right
            );
        }
        other => panic!("Expected OpSumKind at root, got {:?}", other),
    }
}

#[test]
fn precedence() {
    let formula = r#"(A1:A3="Finance") + (B1:B3="HR")"#;
    let expected = r#"(A1:A3="Finance")+(B1:B3="HR")"#;
    let cell_reference = CellReferenceRC {
        sheet: "Sheet1".to_string(),
        row: 3,
        column: 3,
    };

    let worksheets = vec!["Sheet1".to_string()];
    let mut parser = new_parser(worksheets, vec![], HashMap::new());

    let parsed = parser.parse(formula, &cell_reference);
    let result = to_english_localized_string(&parsed, &cell_reference);
    assert_eq!(result, expected, "Failed for formula '{}'", formula);
}

fn assert_formula_round_trip(formula: &str, expected: &str) {
    let cell = CellReferenceRC {
        sheet: "Sheet1".to_string(),
        row: 1,
        column: 4,
    };
    let mut parser = new_parser(vec![cell.sheet.clone()], vec![], HashMap::new());
    let parsed = parser.parse(formula, &cell);
    let written = to_english_localized_string(&parsed, &cell);
    assert_eq!(written, expected);
    assert_eq!(parser.parse(&written, &cell), parsed);
}

#[test]
fn preserves_concatenation_under_addition_and_subtraction() {
    assert_formula_round_trip("(A1&A2)+A3", "(A1&A2)+A3");
    assert_formula_round_trip("A1-(A2&A3)", "A1-(A2&A3)");
    assert_formula_round_trip("A1+A2&A3", "A1+A2&A3");
}

#[test]
fn preserves_concatenation_under_multiplication_and_division() {
    assert_formula_round_trip("(A1&A2)*A3", "(A1&A2)*A3");
    assert_formula_round_trip("A1*(A2&A3)", "A1*(A2&A3)");
    assert_formula_round_trip("A1/(A2&A3)", "A1/(A2&A3)");
    assert_formula_round_trip("A1&A2*A3", "A1&A2*A3");
}

#[test]
fn preserves_comparisons_grouped_on_the_right() {
    assert_formula_round_trip("A1<(A2<A3)", "A1<(A2<A3)");
    assert_formula_round_trip("(A1<A2)<A3", "A1<A2<A3");
}

#[test]
fn preserves_sums_grouped_on_the_right() {
    assert_formula_round_trip("0.1+(0.2+0.3)", "0.1+(0.2+0.3)");
    assert_formula_round_trip("A1+(A2-A3)", "A1+(A2-A3)");
    assert_formula_round_trip("(A1+A2)+A3", "A1+A2+A3");
}

#[test]
fn preserves_comparisons_under_concatenation() {
    assert_formula_round_trip("(A1=A2)&A3", "(A1=A2)&A3");
    assert_formula_round_trip("A1&(A2=A3)", "A1&(A2=A3)");
    assert_formula_round_trip("(A1<A2)&(A2<>A3)", "(A1<A2)&(A2<>A3)");
    assert_formula_round_trip("A1&A2=A3", "A1&A2=A3");
    assert_formula_round_trip("A1&(A2&A3)", "A1&(A2&A3)");
    assert_formula_round_trip("(A1&A2)&A3", "A1&A2&A3");
    assert_formula_round_trip("(A1+A2)&A3", "A1+A2&A3");
}

#[test]
fn powers_have_only_the_parentheses_they_need() {
    assert_formula_round_trip("A1^A2^A3", "A1^A2^A3");
    assert_formula_round_trip("(A1^A2)^A3", "A1^A2^A3");
    assert_formula_round_trip("A1^(A2^A3)", "A1^(A2^A3)");
    assert_formula_round_trip("SUM(A1:A3)^2", "SUM(A1:A3)^2");
    assert_formula_round_trip("2^ABS(A1)", "2^ABS(A1)");
    assert_formula_round_trip("(A1+A2)^2", "(A1+A2)^2");
}

#[test]
fn preserves_products_under_a_minus() {
    // The base of a power is written without parentheses: `-A1*B1^2` is another formula
    assert_formula_round_trip("(-(A1*B1))^2", "-(A1*B1)^2");
    assert_formula_round_trip("((-(A1*B1))^2)^2", "-(A1*B1)^2^2");
    assert_formula_round_trip("C1/(-(A1*B1))", "C1/-(A1*B1)");
    assert_formula_round_trip("-(A1/B1)", "-(A1/B1)");
    assert_formula_round_trip("-A1*B1", "-A1*B1");
}
