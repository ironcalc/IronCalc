#![allow(clippy::unwrap_used)]

//! Functions that pair the cells of two ranges take them from two sheets. The
//! values are the ones Excel gives.

use crate::test::util::new_empty_model;

#[test]
fn paired_ranges_on_two_sheets() {
    let mut model = new_empty_model();
    model.new_sheet();
    for (cell, value) in [
        ("A1", "1"),
        ("A2", "2"),
        ("A3", "4"),
        ("Sheet2!B1", "70"),
        ("Sheet2!B2", "80"),
        ("Sheet2!B3", "90"),
    ] {
        model._set(cell, value);
    }
    let cases = [
        ("=CORREL(Sheet2!B1:B3,A1:A3)", "0.981980506"),
        ("=PEARSON(A1:A3,Sheet2!B1:B3)", "0.981980506"),
        ("=RSQ(Sheet2!B1:B3,A1:A3)", "0.964285714"),
        ("=SLOPE(Sheet2!B1:B3,A1:A3)", "6.428571429"),
        ("=INTERCEPT(Sheet2!B1:B3,A1:A3)", "65"),
        ("=STEYX(Sheet2!B1:B3,A1:A3)", "2.672612419"),
        ("=FORECAST(3,Sheet2!B1:B3,A1:A3)", "84.285714286"),
        ("=SUMXMY2(Sheet2!B1:B3,A1:A3)", "18241"),
        ("=SUMX2MY2(Sheet2!B1:B3,A1:A3)", "19379"),
        ("=SUMX2PY2(Sheet2!B1:B3,A1:A3)", "19421"),
        // whole columns, each as far as its own sheet is used
        ("=CORREL(Sheet2!B:B,A:A)", "0.981980506"),
        ("=SUMXMY2(Sheet2!B:B,A:A)", "18241"),
        ("=COVARIANCE.P(Sheet2!B1:B3,A1:A3)", "10"),
        ("=F.TEST(Sheet2!B1:B3,A1:A3)", "0.045602606"),
        ("=CHISQ.TEST(Sheet2!B1:B3,A1:A3)", "0"),
        // but each range is on one sheet
        ("=CORREL(OFFSET(Sheet2!B1,0,0):B3,A1:A3)", "#VALUE!"),
        ("=CORREL(OFFSET(B1,0,0):Sheet2!B3,A1:A3)", "#VALUE!"),
        (r#"=SUMXMY2(A1:A3,INDIRECT("Sheet2!B1"):B3)"#, "#VALUE!"),
        ("=CORREL(OFFSET(Sheet2!B1,0,0):B3,{1;2;4})", "#VALUE!"),
        ("=COVARIANCE.P(OFFSET(Sheet2!B1,0,0):B3,A1:A3)", "#VALUE!"),
        ("=ROWS(OFFSET(Sheet2!B1,0,0):B3)", "#VALUE!"),
        (
            "=CORREL(OFFSET(Sheet2!B1,0,0):Sheet2!B3,A1:A3)",
            "0.981980506",
        ),
    ];
    for (row, (formula, _)) in cases.iter().enumerate() {
        model._set(&format!("H{}", row + 1), formula);
    }
    model.evaluate();
    for (row, (formula, expected)) in cases.iter().enumerate() {
        let value = model._get_text(&format!("H{}", row + 1));
        assert_eq!(&value, expected, "{formula}");
    }
}
