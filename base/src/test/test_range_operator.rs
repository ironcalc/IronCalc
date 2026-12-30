#![allow(clippy::unwrap_used)]

use std::collections::HashMap;

use crate::expressions::lexer::LexerMode;
use crate::expressions::parser::{new_parser_english, stringify::to_rc_format};
use crate::expressions::types::CellReferenceRC;
use crate::model::DefinedNameEntry;
use crate::test::util::new_empty_model;

// The left side of `:` can be any reference to a cell, also if what follows is
// not a cell but something that gives one
const FORMULAS: [&str; 10] = [
    "$A$2:INDEX($A$1:$A$4,3)",
    "$A$2:INDEX($A:$A,COUNT($A$1:$A$3))",
    "Data!$A$2:INDEX(Data!$A$1:$A$4,3)",
    "Data!$A$2:INDEX(Data!$A:$A,COUNT(Data!$A$1:$A$3))",
    "'Data'!$A$2:OFFSET(Data!$A$1,2,0)",
    "(Data!$A$2):INDEX(Data!$A:$A,3)",
    "Data!$A$2:Data!$A$3",
    // these start as a cell: a sheet, a name and a function
    "'Q1'!$A$2:Q1!$A$3",
    "$A$2:Q1_Total",
    "INDEX(Data!$A:$A,2):INDEX(Data!$A:$A,3)",
];

#[test]
fn cell_and_reference() {
    let mut model = new_empty_model();
    model.add_sheet("Data").unwrap();
    model.add_sheet("Q1").unwrap();
    for sheet in ["Sheet1", "Data", "Q1"] {
        for row in 1..=4 {
            model._set(&format!("{sheet}!A{row}"), &row.to_string());
        }
    }
    model
        .new_defined_name(DefinedNameEntry::new("Q1_Total", "Sheet1!$A$3"))
        .unwrap();
    for (index, formula) in FORMULAS.iter().enumerate() {
        let row = index + 1;
        model._set(&format!("C{row}"), &format!("=SUM({formula})"));
        // Names need references with a sheet
        if !formula.starts_with('$') {
            model
                .new_defined_name(DefinedNameEntry::new(&format!("Range_{row}"), formula))
                .unwrap();
            model._set(&format!("D{row}"), &format!("=SUM(Range_{row})"));
        }
    }
    // The formulas are stored in R1C1 notation and read again
    let mut loaded = crate::Model::from_bytes(&model.to_bytes(), "en").unwrap();
    model.evaluate();
    loaded.evaluate();
    for (index, formula) in FORMULAS.iter().enumerate() {
        let row = index + 1;
        for model in [&model, &loaded] {
            assert_eq!(model._get_text(&format!("C{row}")), "5", "{formula}");
            if !formula.starts_with('$') {
                assert_eq!(model._get_text(&format!("D{row}")), "5", "{formula}");
            }
        }
    }
}

#[test]
fn r1c1_round_trip() {
    let sheets = vec!["Sheet1".to_string(), "Data".to_string()];
    let context = CellReferenceRC {
        sheet: "Sheet1".to_string(),
        row: 1,
        column: 1,
    };
    for (a1, r1c1) in [
        ("$A$2:INDEX($A$1:$A$4,3)", "R2C1:INDEX(R1C1:R4C1,3)"),
        (
            "Data!$A$2:INDEX(Data!$A$1:$A$4,3)",
            "Data!R2C1:INDEX(Data!R1C1:R4C1,3)",
        ),
        (
            "Data!B2:OFFSET(A1,1,1)",
            "Data!R[1]C[1]:OFFSET(R[0]C[0],1,1)",
        ),
        ("Data!$A$2:Data!$A$3", "Data!R2C1:Data!R3C1"),
    ] {
        let mut parser = new_parser_english(sheets.clone(), vec![], HashMap::new());
        let node = parser.parse(a1, &context);
        assert_eq!(to_rc_format(&node), r1c1);
        parser.set_lexer_mode(LexerMode::R1C1);
        assert_eq!(parser.parse(r1c1, &context), node, "{r1c1}");
    }
}

#[test]
fn incomplete_ranges_are_errors() {
    let mut model = new_empty_model();
    for formula in ["=A1:", "=$A$1:", "=Sheet1!A1:", "=SUM($A$1:)", "=$A$1:+2"] {
        model._set("C1", formula);
        model.evaluate();
        assert_eq!(model._get_text("C1"), "#ERROR!", "{formula}");
        assert_eq!(model._get_formula("C1"), formula);
    }
}

// Excel writes `TBA!$D$10:'TBA'!D12`: without the quotes `TBA!$D$10:TBA` can be
// read as a range that ends in the column TBA.
#[test]
fn a_sheet_named_like_a_column_is_quoted_at_the_end_of_a_range() {
    for (sheet, typed, written) in [
        ("TBA", "TBA!$D$10:'TBA'!D12", "TBA!$D$10:'TBA'!D12"),
        ("TBA", "TBA!$D$10:TBA!D12", "TBA!$D$10:'TBA'!D12"),
        ("xfd", "xfd!D10:xfd!E12", "xfd!D10:'xfd'!E12"),
        ("TBA", "TBA!D10:D12", "TBA!D10:D12"),
        // Not a column
        ("XFE", "XFE!D10:XFE!E12", "XFE!D10:XFE!E12"),
        ("Data", "Data!D10:Data!E12", "Data!D10:Data!E12"),
    ] {
        let mut model = new_empty_model();
        model.add_sheet(sheet).unwrap();
        for row in 10..=12 {
            model._set(&format!("{sheet}!D{row}"), &row.to_string());
        }
        model._set("A1", &format!("=SUM({typed})"));
        model.evaluate();
        assert_eq!(model._get_formula("A1"), format!("=SUM({written})"));
        assert_eq!(model._get_text("A1"), "33");
    }
}
