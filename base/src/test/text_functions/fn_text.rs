#![allow(clippy::unwrap_used)]

use crate::test::util::new_empty_model;

/// `TEXT` with the format `General` keeps at most 11 characters. The minus
/// sign is extra. The first eight strings are from issue #1752 (Excel for
/// Microsoft 365, build 16.0.20527.20150). The last six were checked in
/// desktop Excel on 2026-12-07. The same formulas are cached in
/// `xlsx/tests/calc_tests/TEXT/TEXT_issue_1752.xlsx`.
#[test]
fn text_general_matches_excel() {
    let mut model = new_empty_model();
    // (formula, Excel)
    let cases = [
        (r#"=TEXT(1/33600,"General")"#, "2.97619E-05"),
        (r#"=TEXT(-1/33600,"General")"#, "-2.97619E-05"),
        (r#"=TEXT(0.000000001,"General")"#, "0.000000001"),
        (r#"=TEXT(100000000000/3,"General")"#, "33333333333"),
        (r#"=TEXT(12345678.9012345,"General")"#, "12345678.9"),
        // The issue's other runs, which already agreed.
        (r#"=TEXT(1/3000,"General")"#, "0.000333333"),
        (r#"=TEXT(123456789012,"General")"#, "1.23457E+11"),
        (r#"=TEXT(1/3,"General")"#, "0.333333333"),
        // Checked in desktop Excel on 2026-12-07.
        (r#"=TEXT(100000000000,"General")"#, "1E+11"),
        (r#"=TEXT(99999999999,"General")"#, "99999999999"),
        (r#"=TEXT(1E-10,"General")"#, "1E-10"),
        (r#"=TEXT(-0.000000001,"General")"#, "-0.000000001"),
        (r#"=TEXT(1/86400,"General")"#, "1.15741E-05"),
        (r#"=TEXT(9999999.9999,"General")"#, "10000000"),
    ];

    for (row, (formula, _)) in cases.iter().enumerate() {
        let row = row + 1;
        model._set(&format!("A{row}"), formula);
    }
    model.evaluate();

    for (row, (formula, expected)) in cases.iter().enumerate() {
        let row = row + 1;
        assert_eq!(model._get_text(&format!("A{row}")), *expected, "{formula}");
    }
}
