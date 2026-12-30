#![allow(clippy::unwrap_used)]

use crate::test::util::new_empty_model;
use crate::Model;

#[test]
fn test_fn_count_arguments() {
    let mut model = new_empty_model();
    model._set("A1", "=COUNT()");
    model._set("A2", "=COUNTA()");
    model._set("A3", "=COUNTBLANK()");
    model._set("A4", "=COUNTBLANK(C1:D1, H3:H4)");
    model.evaluate();

    assert_eq!(model._get_text("A1"), *"#ERROR!");
    assert_eq!(model._get_text("A2"), *"#ERROR!");
    assert_eq!(model._get_text("A3"), *"#ERROR!");
    assert_eq!(model._get_text("A4"), *"#ERROR!");
}

#[test]
fn count_direct_arguments() {
    let mut model = new_empty_model();
    model._set("A1", "'11%");
    model._set("A2", "'1,200");
    model._set("B1", r#"=COUNT("11%","1,200")"#);
    model._set("B2", r#"=COUNT("2024-01-31")"#);
    model._set("B3", "=COUNT(2,,4)");
    model._set("B4", "=COUNT(A1,A2,A3)");
    model._set("B5", "=COUNT(A1:A3)");
    model._set("B6", r#"=COUNT("TRUE",1)"#);
    // formatted text in a cell is not a number, however the cell is reached
    model._set("B7", "=COUNT(IF(TRUE,A1),INDEX(A1:A3,2))");
    model._set("B8", r#"=COUNT("3.11.10")"#);
    model._set("B9", r#"=COUNT("1"&"1%","1"&"x")"#);
    model.evaluate();

    assert_eq!(model._get_text("B1"), "2");
    assert_eq!(model._get_text("B2"), "1");
    assert_eq!(model._get_text("B3"), "3");
    assert_eq!(model._get_text("B4"), "0");
    assert_eq!(model._get_text("B5"), "0");
    assert_eq!(model._get_text("B6"), "1");
    assert_eq!(model._get_text("B7"), "0");
    assert_eq!(model._get_text("B8"), "0");
    assert_eq!(model._get_text("B9"), "1");
}

#[test]
fn count_direct_text_follows_the_locale() {
    for (locale, thousands, dotted_date) in [("es", "1", "0"), ("it", "1", "0"), ("de", "1", "1")] {
        let mut model = Model::new_empty("model", locale, "UTC", "en").unwrap();
        model._set("A1", r#"=COUNT("1.234.567,89")"#);
        model._set("A2", r#"=COUNT("3.11.10")"#);
        model.evaluate();
        assert_eq!(model._get_text("A1"), thousands, "{locale}");
        assert_eq!(model._get_text("A2"), dotted_date, "{locale}");
    }

    // the dot belongs to the month here
    let mut model = Model::new_empty("model", "fr", "UTC", "en").unwrap();
    model._set("A1", r#"=COUNT("15-janv.-2024";"15/déc./2024")"#);
    model.evaluate();
    assert_eq!(model._get_text("A1"), "2");
}

#[test]
fn test_fn_countif_date_string_criterion() {
    // 45131..=45137 -> 7/24/2023..7/30/2023 (seven dates strictly before 7/31)
    // 45138         -> 7/31/2023
    // 45139, 45200  -> after 7/31/2023
    let mut model = new_empty_model();
    for (idx, serial) in (45131..=45137).enumerate() {
        let cell = format!("B{}", idx + 2);
        model._set(&cell, &serial.to_string());
    }
    model._set("B9", "45138");
    model._set("B10", "45139");
    model._set("B11", "45200");

    model._set("A1", "=COUNTIF(B2:B11, \"<7/31/2023\")");
    model._set("A2", "=COUNTIF(B2:B11, \"<=7/31/2023\")");
    model._set("A3", "=COUNTIF(B2:B11, \"7/31/2023\")");
    model._set("A4", "=COUNTIF(B2:B11, \">7/31/2023\")");
    model._set("A5", "=COUNTIF(B2:B11, \">=7/31/2023\")");
    model._set("A6", "=COUNTIF(B2:B11, \"<>7/31/2023\")");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"7");
    assert_eq!(model._get_text("A2"), *"8");
    assert_eq!(model._get_text("A3"), *"1");
    assert_eq!(model._get_text("A4"), *"2");
    assert_eq!(model._get_text("A5"), *"3");
    assert_eq!(model._get_text("A6"), *"9");
}

#[test]
fn test_fn_count_minimal() {
    let mut model = new_empty_model();
    model._set("B1", "3.1415926");
    model._set("B2", "Tomorrow's the day my bride's gonna come");
    model._set("B3", "'");
    model._set("A1", "=COUNT(B1:B5)");
    model._set("A2", "=COUNTA(B1:B5)");
    model._set("A3", "=COUNTBLANK(B1:B5)");
    model.evaluate();

    // There is only one number
    assert_eq!(model._get_text("A1"), *"1");
    // There are three non-empty cells
    assert_eq!(model._get_text("A2"), *"3");
    // There are 3 blank cells B4, B5 and B3 that contains the empty string
    assert_eq!(model._get_text("A3"), *"3");
}

// An omitted argument is an empty value, and COUNTA counts it. An empty cell
// is still skipped (see test_fn_count_minimal).
#[test]
fn test_fn_counta_omitted_argument() {
    let mut model = new_empty_model();
    // Excel-verified: desktop Excel for Microsoft 365, Adam Marsh, 2026-11-22.
    model._set("A1", "=COUNTA(1,)");
    // Excel-verified: desktop Excel for Microsoft 365, Adam Marsh, 2026-11-23.
    model._set("A2", "=COUNTA(,)");
    model._set("A3", "=COUNTA(1)");
    model.evaluate();

    assert_eq!(model._get_text("A1"), *"2");
    assert_eq!(model._get_text("A2"), *"2");
    assert_eq!(model._get_text("A3"), *"1");
}

// ── whole-column range and a spill beyond the used area ─────────────────────

// A whole-column range is clipped to the sheet's used area before it is
// walked. Inside an anchor, the column may be spilled on demand during the
// walk, past the bound the walk was clipped to. The skipped part is on
// record, so the spill restarts the pass and the second run sees it all.
#[test]
fn test_fn_countif_whole_column_sees_a_spill_beyond_the_used_area() {
    let cases = [
        ("COUNTIF(D:D,\">2\")", "3"),
        ("COUNTIFS(D:D,\">2\",D:D,\"<5\")", "2"),
    ];
    for (formula, expected) in cases {
        let mut model = new_empty_model();
        model._set("A1", &format!("=SEQUENCE(1,1,{formula})"));
        model._set("C1", "=SEQUENCE(3,1,10)");
        model._set("D1", "=SEQUENCE(5)");
        model.evaluate();
        assert_eq!(model._get_text("A1"), expected, "{formula}");
        assert_eq!(model.evaluation.restarts_in_last_evaluation, 1, "{formula}");
    }
}

#[test]
fn test_fn_count_whole_columns_and_rows() {
    let mut model = new_empty_model();
    model._set("A1", "1");
    model._set("A2", "text");
    model._set("A4", "=\"\"");
    model._set("A5", "5");
    model._set("C3", "7");
    model._set("B20", "x");

    model._set("E1", "=COUNT(A:A)");
    model._set("E2", "=COUNTA(A:A)");
    model._set("E3", "=COUNTBLANK(A:A)");
    model._set("E4", "=COUNT(A:C)");
    model._set("E5", "=COUNTA(A:C)");
    model._set("E6", "=COUNTBLANK(A:C)");
    model._set("E7", "=COUNTA(20:20)");
    model._set("E8", "=COUNTBLANK(20:20)");
    // A column beyond the used area
    model._set("E9", "=COUNTA(Z:Z)");
    model._set("E10", "=COUNTBLANK(Z:Z)");
    model.evaluate();

    assert_eq!(model._get_text("E1"), *"2");
    assert_eq!(model._get_text("E2"), *"4");
    // 1,048,576 rows, three of them not blank (the empty string is blank)
    assert_eq!(model._get_text("E3"), *"1048573");
    assert_eq!(model._get_text("E4"), *"3");
    assert_eq!(model._get_text("E5"), *"6");
    assert_eq!(model._get_text("E6"), *"3145723");
    assert_eq!(model._get_text("E7"), *"1");
    assert_eq!(model._get_text("E8"), *"16383");
    assert_eq!(model._get_text("E9"), *"0");
    assert_eq!(model._get_text("E10"), *"1048576");
}

#[test]
fn test_fn_count_whole_column_sees_a_spill_beyond_the_used_area() {
    let mut model = new_empty_model();
    model._set("A1", "1");
    model._set("C1", "=COUNT(A:A)");
    model._set("C2", "=COUNTA(A:A)");
    model._set("C3", "=COUNTBLANK(A:A)");
    // Spills into A10:A12, below the used area of column A
    model._set("A10", "=SEQUENCE(3)");
    model.evaluate();

    assert_eq!(model._get_text("C1"), *"4");
    assert_eq!(model._get_text("C2"), *"4");
    assert_eq!(model._get_text("C3"), *"1048572");
}

// The skipped part is on record, so a spill into it restarts the pass, and the
// cells the spill fills are no longer blank.
#[test]
fn test_fn_countblank_whole_column_sees_a_spill_beyond_the_used_area() {
    let mut model = new_empty_model();
    model._set("A1", "=SEQUENCE(1,1,COUNTBLANK(D:D))");
    model._set("B1", "=SEQUENCE(1,1,COUNTA(D:D))");
    model._set("C1", "=SEQUENCE(3,1,10)");
    model._set("D1", "=SEQUENCE(5)");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "1048571");
    assert_eq!(model._get_text("B1"), "5");
    assert!(model.evaluation.restarts_in_last_evaluation >= 1);

    model.evaluate();
    assert_eq!(model._get_text("A1"), "1048571");
    assert_eq!(model.evaluation.restarts_in_last_evaluation, 0);
}

// The skipped part is one rectangle on record, not one entry per cell.
#[test]
fn test_fn_counta_whole_column_records_one_rectangle() {
    let mut model = new_empty_model();
    model._set("A1", "=COUNTA(D:D)");
    model._set("F1", "=SEQUENCE(1)");
    model._set("D1", "1");
    model._set("D2", "2");
    model._set("D3", "3");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "3");
    assert!(model.evaluation.seen.len() <= 4);
    assert_eq!(model.evaluation.seen_ranges.len(), 1);
}

// COUNTIFS walks its ranges as far as the larger used area of their sheets:
// past it every cell of every range is empty. Sheet2 is used down to row 9,
// further than Sheet1, and the pair in row 9 counts.
#[test]
fn test_fn_countifs_whole_columns_on_two_sheets() {
    let mut model = new_empty_model();
    model.new_sheet();
    model._set("A1", "1");
    model._set("A2", "2");
    model._set("Sheet2!A1", "5");
    model._set("Sheet2!A2", "6");
    model._set("Sheet2!A9", "7");
    model._set("C1", "=COUNTIFS(Sheet1!A:A,\"\",Sheet2!A:A,\">0\")");
    model._set("C2", "=COUNTIFS(Sheet1!A1:A9,\"\",Sheet2!A1:A9,\">0\")");
    model._set("D1", "=COUNTIFS(Sheet2!A:A,\">0\",Sheet1!A:A,\"\")");
    // The same across whole rows
    model._set("Sheet2!K3", "4");
    model._set("D2", "=COUNTIFS(Sheet1!3:3,\"\",Sheet2!3:3,\">0\")");
    model.evaluate();
    assert_eq!(model._get_text("C1"), "1");
    assert_eq!(model._get_text("C2"), "1");
    assert_eq!(model._get_text("D1"), "1");
    assert_eq!(model._get_text("D2"), "1");
}
