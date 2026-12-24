#![allow(clippy::panic)]

use std::collections::HashMap;

use crate::expressions::lexer::LexerMode;
use crate::expressions::parser::move_formula::{move_formula, MoveContext};
use crate::expressions::parser::stringify::{to_localized_string, to_rc_format};
use crate::expressions::parser::tests::utils::{new_parser, to_english_localized_string};
use crate::expressions::parser::{Node, Parser};
use crate::expressions::types::{Area, CellReferenceRC};
use crate::language::{get_default_language, get_language};
use crate::locale::{get_default_locale, get_locale};

fn cell_a1() -> CellReferenceRC {
    CellReferenceRC {
        sheet: "Sheet1".to_string(),
        row: 1,
        column: 1,
    }
}

fn sheets() -> Vec<String> {
    vec!["Sheet1".to_string(), "Sheet2".to_string()]
}

fn is_reference(node: &Node) -> bool {
    matches!(node, Node::ReferenceKind { .. } | Node::RangeKind { .. })
}

#[test]
fn intersection_is_a_node() {
    let mut parser = new_parser(sheets(), vec![], HashMap::new());
    let t = parser.parse("A1:C5 B2:D8", &cell_a1());
    let Node::OpIntersectKind { left, right } = t else {
        panic!("Expected an intersection, got {t:?}");
    };
    assert!(is_reference(&left));
    assert!(is_reference(&right));
}

#[test]
fn intersection_takes_what_is_on_its_left_first() {
    let mut parser = new_parser(sheets(), vec![], HashMap::new());
    // (A1:C5 B:B) 2:3
    let t = parser.parse("A1:C5 B:B 2:3", &cell_a1());
    let Node::OpIntersectKind { left, right } = t else {
        panic!("Expected an intersection, got {t:?}");
    };
    assert!(matches!(*left, Node::OpIntersectKind { .. }));
    assert!(is_reference(&right));
}

#[test]
fn union_is_a_node() {
    let mut parser = new_parser(sheets(), vec![], HashMap::new());
    let t = parser.parse("(A1,B1:B2,Sheet2!C3)", &cell_a1());
    let Node::OpUnionKind(areas) = t else {
        panic!("Expected a union, got {t:?}");
    };
    assert_eq!(areas.len(), 3);
    assert!(areas.iter().all(is_reference));
}

#[test]
fn union_in_a_union_is_one_union() {
    let mut parser = new_parser(sheets(), vec![], HashMap::new());
    for formula in ["((A1,B1),C1)", "(A1,(B1,C1))", "((A1,B1,C1))"] {
        let t = parser.parse(formula, &cell_a1());
        let Node::OpUnionKind(areas) = &t else {
            panic!("Expected a union in {formula}, got {t:?}");
        };
        assert_eq!(areas.len(), 3, "{formula}");
        assert!(areas.iter().all(is_reference), "{formula}");
        assert_eq!(
            to_english_localized_string(&t, &cell_a1()),
            "(A1,B1,C1)",
            "{formula}"
        );
    }
}

#[test]
fn union_is_the_argument_of_a_function() {
    let mut parser = new_parser(sheets(), vec![], HashMap::new());
    let t = parser.parse("SUM((A1,B1),C1)", &cell_a1());
    let Node::FunctionKind { args, .. } = t else {
        panic!("Expected a function, got {t:?}");
    };
    assert_eq!(args.len(), 2);
    assert!(matches!(&args[0], Node::OpUnionKind(areas) if areas.len() == 2));
    assert!(is_reference(&args[1]));
}

// The range operator first, then the space, then the comma
#[test]
fn precedence() {
    let mut parser = new_parser(sheets(), vec![], HashMap::new());
    let t = parser.parse("(A1:A5 A2:C2,C5)", &cell_a1());
    let Node::OpUnionKind(areas) = t else {
        panic!("Expected a union, got {t:?}");
    };
    assert_eq!(areas.len(), 2);
    assert!(matches!(areas[0], Node::OpIntersectKind { .. }));
    assert!(is_reference(&areas[1]));

    // The intersection binds tighter than any arithmetic
    let t = parser.parse("-A1:A5 A2:C2+1", &cell_a1());
    let Node::OpSumKind { left, .. } = t else {
        panic!("Expected a sum, got {t:?}");
    };
    let Node::UnaryKind { right, .. } = *left else {
        panic!("Expected a minus");
    };
    assert!(matches!(*right, Node::OpIntersectKind { .. }));
}

// A space that is not between two references is just a space
#[test]
fn a_space_is_not_always_an_operator() {
    let mut parser = new_parser(sheets(), vec![], HashMap::new());
    for (formula, expected) in [
        (" A1 * 2", "A1*2"),
        ("A1 +A2", "A1+A2"),
        ("A1 + A2", "A1+A2"),
        ("A1 -A2", "A1-A2"),
        ("SUM(A1, A2 )", "SUM(A1,A2)"),
        ("SUM( A1 , A2 )", "SUM(A1,A2)"),
        ("IF(A1 =1, 2, 3)", "IF(A1=1,2,3)"),
        ("A1 &A2", "A1&A2"),
        ("A1:A3 %", "A1:A3%"),
        ("( A1 )", "A1"),
    ] {
        let t = parser.parse(formula, &cell_a1());
        assert_eq!(
            to_english_localized_string(&t, &cell_a1()),
            expected,
            "{formula}"
        );
    }
}

#[test]
fn not_everything_can_be_intersected() {
    let mut parser = new_parser(sheets(), vec![], HashMap::new());
    for formula in ["1 A2", "A1 2", "\"a\" A1", "A1 \"a\"", "A1 A2 3", "A1 +"] {
        let t = parser.parse(formula, &cell_a1());
        assert!(
            matches!(t, Node::ParseErrorKind(_)),
            "Expected an error in {formula}, got {t:?}"
        );
    }
}

// What is written is read back as the same formula
#[test]
fn round_trip() {
    let mut parser = new_parser(sheets(), vec![], HashMap::new());
    let cell = CellReferenceRC {
        sheet: "Sheet1".to_string(),
        row: 15,
        column: 11,
    };
    for formula in [
        "SUM((A4:A13,C4:C13))",
        "SUM((A4:A13,C4:C13,E4:E13))",
        "AREAS((A4:A13,C4:C13,E4:E13,A4:A6))",
        "INDEX((A4:A13,C4:C13),3,1,2)",
        "(A4:A13,C4:C13)",
        "SUM(A4:F8 C4:D13)",
        "C:C 7:7",
        "A6:F6 D4:D13",
        "SUM((A4:A13,C4:C13) A7:F7)",
        "SUM(A7:F7 (A4:A13,C4:C13))",
        "SUM((A4:A13,Sheet2!A4:A13))",
        "SUM(A4:F13 Sheet2!C4:D13)",
        "SUM((A1:A5 A2:C2,C5))",
        "A1:C5 B:B 2:3",
        "A1:C5 (B:B 2:3)",
        "(A1:C5 B:B):C7",
        "$A$1:$C$5 $B$2",
        "-A1:C5 B2",
        "(A1:C5 B2)^2",
        "2^(A1:C5 B2)",
        "@(A1:C5 B2:B3)",
        "@(A1,B2)",
        "A1:C5 B2*2+1",
        "LARGE((A1:A2,A4:A5),2)",
        "SUM(A1,(A2,A3))",
        "OFFSET(A1,1,1) B1:C5",
        "A1:C5 INDEX(B1:B5,2)",
        "A1:C5 (1+2)",
        "IF(A1,(A2,A3),A4:A5 A5:B5)",
    ] {
        let t = parser.parse(formula, &cell);
        assert!(
            !matches!(t, Node::ParseErrorKind(_)),
            "Error parsing {formula}: {t:?}"
        );
        assert_eq!(to_english_localized_string(&t, &cell), formula);
        // The internal R1C1 text is read back as the same tree
        let internal = to_rc_format(&t);
        parser.set_lexer_mode(LexerMode::R1C1);
        let again = parser.parse(&internal, &cell);
        parser.set_lexer_mode(LexerMode::A1);
        assert_eq!(again, t, "{formula} as {internal}");
    }
}

#[test]
fn internal_format() {
    let mut parser = new_parser(sheets(), vec![], HashMap::new());
    let t = parser.parse("SUM((A1:A2,$C$4) B1:B2)", &cell_a1());
    assert_eq!(
        to_rc_format(&t),
        "SUM((R[0]C[0]:R[1]C[0],R4C3) R[0]C[1]:R[1]C[1])"
    );
}

// What is left of a reference whose cells are gone can still be read
#[test]
fn deleted_references() {
    let mut parser = new_parser(sheets(), vec![], HashMap::new());
    for formula in ["SUM(A1:A4 #REF!)", "SUM(#REF! A1:A4)", "SUM((A1,#REF!))"] {
        let t = parser.parse(formula, &cell_a1());
        assert!(
            !matches!(t, Node::ParseErrorKind(_)),
            "Error parsing {formula}: {t:?}"
        );
        assert_eq!(to_english_localized_string(&t, &cell_a1()), formula);
    }
}

// Where the comma is the decimal separator the union is written with `;`
#[test]
fn locale_with_decimal_comma() {
    let locale = get_locale("de").unwrap_or(get_default_locale());
    let language = get_language("en").unwrap_or(get_default_language());
    let mut parser = Parser::new(sheets(), vec![], HashMap::new(), locale, language);
    let t = parser.parse("SUM((A1:A2;C1:C2) A2:C2; 1,5)", &cell_a1());
    assert!(
        !matches!(t, Node::ParseErrorKind(_)),
        "Error parsing: {t:?}"
    );
    assert_eq!(
        to_localized_string(&t, &cell_a1(), locale, language),
        "SUM((A1:A2;C1:C2) A2:C2;1,5)"
    );
    // internally it is always a comma
    assert_eq!(
        to_rc_format(&t),
        "SUM((R[0]C[0]:R[1]C[0],R[0]C[2]:R[1]C[2]) R[1]C[0]:R[1]C[2],1.5)"
    );
    let english = to_english_localized_string(&t, &cell_a1());
    assert_eq!(english, "SUM((A1:A2,C1:C2) A2:C2,1.5)");
}

#[test]
fn moved_formula() {
    let mut parser = new_parser(sheets(), vec![], HashMap::new());
    // The formula is in C2, in the area C2:F6 that moves 10 rows and 10 columns
    let context = &CellReferenceRC {
        sheet: "Sheet1".to_string(),
        row: 2,
        column: 3,
    };
    let area = &Area {
        sheet: 0,
        row: 2,
        column: 3,
        width: 4,
        height: 5,
    };
    let move_context = MoveContext {
        source_sheet_name: "Sheet1",
        row: 2,
        column: 3,
        area,
        target_sheet_name: "Sheet1",
        area_target_sheet_name: "Sheet1",
        row_delta: 10,
        column_delta: 10,
    };
    // D3:D4 and E5 are in the area and move with it. A1:A2 and the row 20 do not.
    for (formula, expected) in [
        ("SUM((A1:A2,D3:D4))", "SUM((A1:A2,N13:N14))"),
        ("SUM(D3:D4 A20:Z20)", "SUM(N13:N14 A20:Z20)"),
        (
            "SUM((A1:A2,D3:D4) (E5,A20:Z20))",
            "SUM((A1:A2,N13:N14) (O15,A20:Z20))",
        ),
        ("(D3:D4 E5):A1", "(N13:N14 O15):A1"),
    ] {
        let node = parser.parse(formula, context);
        let t = move_formula(
            &node,
            &move_context,
            get_default_locale(),
            get_default_language(),
        );
        assert_eq!(t, expected, "{formula}");
    }
}

// A union needs no parentheses at the top level of a formula. It is written
// back with them.
#[test]
fn union_at_the_top_level() {
    let mut parser = new_parser(sheets(), vec![], HashMap::new());
    for (formula, expected) in [
        ("A1,B1", "(A1,B1)"),
        ("A1:B2,D6:E7", "(A1:B2,D6:E7)"),
        (
            "Sheet2!$A$1:$B$2,Sheet2!$D$6:$E$7",
            "(Sheet2!$A$1:$B$2,Sheet2!$D$6:$E$7)",
        ),
        // the space binds tighter than the comma
        ("A1:A5,A6:A10 A4:A8", "(A1:A5,A6:A10 A4:A8)"),
        ("SUM(A1,B1),C1", "(SUM(A1,B1),C1)"),
        ("(A1,B1),C1", "(A1,B1,C1)"),
        ("1,2", "(1,2)"),
    ] {
        let t = parser.parse(formula, &cell_a1());
        assert!(
            matches!(t, Node::OpUnionKind(_)),
            "Expected a union in {formula}, got {t:?}"
        );
        assert_eq!(to_english_localized_string(&t, &cell_a1()), expected);
    }
    for formula in ["A1,", ",A1", "A1,,B1", "A1,B1)"] {
        let t = parser.parse(formula, &cell_a1());
        assert!(
            matches!(t, Node::ParseErrorKind(_)),
            "Expected an error in {formula}, got {t:?}"
        );
    }
}
