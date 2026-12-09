#![allow(clippy::unwrap_used)]

use crate::test::util::new_empty_model;
use crate::Model;

// Column A has an error, column B has not. Row 5 is hidden, and rows 6 and 7
// are a SUBTOTAL and an AGGREGATE of the first two rows.
fn model_with_data() -> Model<'static> {
    let mut model = new_empty_model();
    for (row, (a, b)) in [
        ("4", "1"),
        ("8", "2"),
        ("=1/0", "4"),
        ("16", "8"),
        ("32", "16"),
        ("=SUBTOTAL(9,A1:A2)", "=SUBTOTAL(9,B1:B2)"),
        ("=AGGREGATE(9,4,A1:A2)", "=AGGREGATE(9,4,B1:B2)"),
        ("64", "32"),
    ]
    .iter()
    .enumerate()
    {
        model._set(&format!("A{}", row + 1), a);
        model._set(&format!("B{}", row + 1), b);
    }
    model.set_row_hidden(0, 5, true).unwrap();
    model
}

#[test]
fn options() {
    let mut model = model_with_data();
    for options in 0..=7 {
        let row = options + 1;
        model._set(
            &format!("D{row}"),
            &format!("=AGGREGATE(9,{options},A1:A8)"),
        );
        model._set(
            &format!("E{row}"),
            &format!("=AGGREGATE(9,{options},B1:B8)"),
        );
    }
    model.evaluate();
    // The error is the result unless errors are left out (2, 3, 6 and 7)
    assert_eq!(model._get_text("D1"), "#DIV/0!");
    assert_eq!(model._get_text("D2"), "#DIV/0!");
    assert_eq!(model._get_text("D3"), "124");
    assert_eq!(model._get_text("D4"), "92");
    assert_eq!(model._get_text("D5"), "#DIV/0!");
    assert_eq!(model._get_text("D6"), "#DIV/0!");
    assert_eq!(model._get_text("D7"), "148");
    assert_eq!(model._get_text("D8"), "116");
    // 0 to 3 leave out the SUBTOTAL and the AGGREGATE (3 each), the odd ones
    // leave out the hidden row (16)
    assert_eq!(model._get_text("E1"), "63");
    assert_eq!(model._get_text("E2"), "47");
    assert_eq!(model._get_text("E3"), "63");
    assert_eq!(model._get_text("E4"), "47");
    assert_eq!(model._get_text("E5"), "69");
    assert_eq!(model._get_text("E6"), "53");
    assert_eq!(model._get_text("E7"), "69");
    assert_eq!(model._get_text("E8"), "53");
}

// With nothing left out, each function_num is the function of its name
#[test]
fn function_nums() {
    let mut model = new_empty_model();
    for (row, value) in [4, 8, 15, 16, 23, 42, 8, 7, 1, 30].iter().enumerate() {
        model._set(&format!("A{}", row + 1), &value.to_string());
    }
    let functions = [
        ("AVERAGE", ""),
        ("COUNT", ""),
        ("COUNTA", ""),
        ("MAX", ""),
        ("MIN", ""),
        ("PRODUCT", ""),
        ("STDEV.S", ""),
        ("STDEV.P", ""),
        ("SUM", ""),
        ("VAR.S", ""),
        ("VAR.P", ""),
        ("MEDIAN", ""),
        ("MODE.SNGL", ""),
        ("LARGE", ",3"),
        ("SMALL", ",3"),
        ("PERCENTILE.INC", ",0.3"),
        ("QUARTILE.INC", ",3"),
        ("PERCENTILE.EXC", ",0.3"),
        ("QUARTILE.EXC", ",3"),
    ];
    for (i, (function, k)) in functions.iter().enumerate() {
        let row = i + 1;
        model._set(
            &format!("C{row}"),
            &format!("=AGGREGATE({row},4,A1:A10{k})"),
        );
        model._set(&format!("D{row}"), &format!("={function}(A1:A10{k})"));
    }
    model.evaluate();
    for row in 1..=functions.len() {
        let result = model._get_text(&format!("C{row}"));
        assert!(!result.starts_with('#'), "C{row} is {result}");
        assert_eq!(result, model._get_text(&format!("D{row}")), "row {row}");
    }
    assert_eq!(model._get_text("C1"), "15.4");
    assert_eq!(model._get_text("C13"), "8");
    assert_eq!(model._get_text("C14"), "23");
    assert_eq!(model._get_text("C15"), "7");
}

#[test]
fn counting_does_not_mind_errors() {
    let mut model = model_with_data();
    model._set("B9", "text");
    model._set("B10", "TRUE");
    // COUNT: the numbers. COUNTA: what is not empty, errors too
    model._set("D1", "=AGGREGATE(2,4,A1:A8)");
    model._set("D2", "=AGGREGATE(3,4,A1:A8)");
    // unless they are left out
    model._set("D3", "=AGGREGATE(3,6,A1:A8)");
    model._set("D4", "=AGGREGATE(2,4,B1:B12)");
    model._set("D5", "=AGGREGATE(3,4,B1:B12)");
    model.evaluate();
    assert_eq!(model._get_text("D1"), "7");
    assert_eq!(model._get_text("D2"), "8");
    assert_eq!(model._get_text("D3"), "7");
    assert_eq!(model._get_text("D4"), "8");
    assert_eq!(model._get_text("D5"), "10");
}

#[test]
fn with_no_values() {
    let mut model = new_empty_model();
    model._set("A1", "=1/0");
    model._set("A2", "=NA()");
    // All the errors are left out
    for function_num in 1..=13 {
        model._set(
            &format!("C{function_num}"),
            &format!("=AGGREGATE({function_num},6,A1:A2)"),
        );
    }
    for function_num in 14..=19 {
        model._set(
            &format!("C{function_num}"),
            &format!("=AGGREGATE({function_num},6,A1:A2,1)"),
        );
    }
    // Nothing is left out: the first error
    model._set("D1", "=AGGREGATE(9,4,A1:A2)");
    model._set("D2", "=AGGREGATE(14,4,A1:A2,1)");
    model.evaluate();
    let expected = [
        "#DIV/0!", "0", "0", "0", "0", "0", "#DIV/0!", "#DIV/0!", "0", "#DIV/0!", "#DIV/0!",
        "#NUM!", "#N/A", "#NUM!", "#NUM!", "#NUM!", "#NUM!", "#NUM!", "#NUM!",
    ];
    for (i, value) in expected.iter().enumerate() {
        let row = i + 1;
        assert_eq!(model._get_text(&format!("C{row}")), *value, "row {row}");
    }
    assert_eq!(model._get_text("D1"), "#DIV/0!");
    assert_eq!(model._get_text("D2"), "#DIV/0!");
}

#[test]
fn function_num_and_options() {
    let mut model = model_with_data();
    for (row, formula) in [
        // function_num is 1 to 19, cut down to an integer
        "=AGGREGATE(0,4,B1:B4)",
        "=AGGREGATE(20,4,B1:B4)",
        "=AGGREGATE(9.9,4,B1:B4)",
        "=AGGREGATE(\"9\",4,B1:B4)",
        "=AGGREGATE(\"sum\",4,B1:B4)",
        "=AGGREGATE(G1,4,B1:B4)",
        "=AGGREGATE(1/0,4,B1:B4)",
        // options is 0 to 7, cut down to an integer; without it, 0
        "=AGGREGATE(9,8,B1:B4)",
        "=AGGREGATE(9,-1,B1:B4)",
        "=AGGREGATE(9,7.9,B1:B8)",
        "=AGGREGATE(9,,B1:B8)",
        "=AGGREGATE(9,G1,B1:B8)",
        "=AGGREGATE(9,TRUE,B1:B8)",
        "=AGGREGATE(9,NA(),B1:B8)",
        "=AGGREGATE(9,\"x\",B1:B8)",
        // at least a reference
        "=AGGREGATE(9,4)",
    ]
    .iter()
    .enumerate()
    {
        model._set(&format!("D{}", row + 1), formula);
    }
    model.evaluate();
    let expected = [
        "#VALUE!", "#VALUE!", "15", "15", "#VALUE!", "#VALUE!", "#DIV/0!", "#VALUE!", "#VALUE!",
        "53", "63", "63", "47", "#N/A", "#VALUE!", "#ERROR!",
    ];
    for (i, value) in expected.iter().enumerate() {
        let row = i + 1;
        assert_eq!(model._get_text(&format!("D{row}")), *value, "row {row}");
    }
}

// From LARGE (14) on, the arguments are an array and k
#[test]
fn array_and_k() {
    let mut model = model_with_data();
    for (row, formula) in [
        // k is needed, and only k
        "=AGGREGATE(14,4,B1:B4)",
        "=AGGREGATE(14,4,B1:B4,1,2)",
        // an error in k is #VALUE!, an empty cell is 0
        "=AGGREGATE(14,4,B1:B4,NA())",
        "=AGGREGATE(14,4,B1:B4,\"x\")",
        "=AGGREGATE(14,4,B1:B4,G1)",
        "=AGGREGATE(14,4,B1:B4,5)",
        // LARGE rounds k up, SMALL down
        "=AGGREGATE(14,4,B1:B4,1.5)",
        "=AGGREGATE(15,4,B1:B4,1.5)",
        // The reference is as in the other functions: the hidden row (16)
        // and the nested functions are left out
        "=AGGREGATE(14,4,B1:B8,2)",
        "=AGGREGATE(14,5,B1:B8,2)",
        "=AGGREGATE(15,4,B1:B8,3)",
        "=AGGREGATE(15,0,B1:B8,3)",
        // An array has no hidden rows
        "=AGGREGATE(14,5,B1:B8*1,2)",
        "=AGGREGATE(14,4,{4,8,15,16,23},2)",
        // but its errors can be left out
        "=AGGREGATE(14,6,A1:A4/(A1:A4>5),1)",
        "=AGGREGATE(14,4,A1:A4/(A1:A4>5),1)",
        "=AGGREGATE(14,6,A1:A4,1)",
        "=AGGREGATE(14,4,A1:A4,1)",
    ]
    .iter()
    .enumerate()
    {
        model._set(&format!("D{}", row + 1), formula);
    }
    model.evaluate();
    let expected = [
        "#VALUE!", "#VALUE!", "#VALUE!", "#VALUE!", "#NUM!", "#NUM!", "4", "1", "16", "8", "3",
        "4", "16", "16", "16", "#DIV/0!", "16", "#DIV/0!",
    ];
    for (i, value) in expected.iter().enumerate() {
        let row = i + 1;
        assert_eq!(model._get_text(&format!("D{row}")), *value, "row {row}");
    }
}

// Up to MODE.SNGL (13) the arguments are references
#[test]
fn only_references() {
    let mut model = model_with_data();
    model.add_sheet("Other").unwrap();
    model._set("D1", "=AGGREGATE(9,4,B1:B4*1)");
    model._set("D2", "=AGGREGATE(9,4,{1,2,3})");
    model._set("D3", "=AGGREGATE(9,4,5)");
    // several of them
    model._set("D4", "=AGGREGATE(9,4,B1:B2,B4,B8)");
    // or a union, also in SUBTOTAL
    model._set("D5", "=AGGREGATE(9,4,(B1:B2,B4,B8))");
    model._set("D6", "=SUBTOTAL(9,(B1:B2,B4,B8))");
    model._set("D7", "=AGGREGATE(9,4,(B1:B2,Other!A1))");
    model._set("D8", "=AGGREGATE(14,4,(B1:B2,B4,B8),2)");
    model.evaluate();
    assert_eq!(model._get_text("D1"), "#VALUE!");
    assert_eq!(model._get_text("D2"), "#VALUE!");
    assert_eq!(model._get_text("D3"), "#VALUE!");
    assert_eq!(model._get_text("D4"), "43");
    assert_eq!(model._get_text("D5"), "43");
    assert_eq!(model._get_text("D6"), "43");
    assert_eq!(model._get_text("D7"), "#VALUE!");
    assert_eq!(model._get_text("D8"), "8");
}

// A hidden column is never left out
#[test]
fn hidden_columns() {
    let mut model = new_empty_model();
    model._set("A1", "1");
    model._set("B1", "2");
    model._set("C1", "4");
    model.set_column_hidden(0, 2, true).unwrap();
    model._set("A3", "=AGGREGATE(9,5,A1:C1)");
    model.evaluate();
    assert_eq!(model._get_text("A3"), "7");
}

#[test]
fn name_is_not_case_sensitive() {
    let mut model = model_with_data();
    model._set("D1", "=aggregate(9,4,B1:B2)");
    model.evaluate();
    assert_eq!(model._get_text("D1"), "3");
    assert_eq!(model._get_formula("D1"), "=AGGREGATE(9,4,B1:B2)");
}
