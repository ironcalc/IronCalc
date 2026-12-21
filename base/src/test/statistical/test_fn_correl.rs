#![allow(clippy::unwrap_used)]

use crate::test::util::new_empty_model;

// ── values far from zero ────────────────────────────────────────────────────

// x = 1..5 and y = x + 2 + e, with e = (1, -1, 0, -1, 1). The slope is 1 and
// the intercept is 2. Adding the same constant to x and y changes none of
// these results (FORECAST moves by the constant, so we take it off again).
#[test]
fn values_far_from_zero() {
    let cases = [
        ("CORREL(A1:A5, B1:B5)", "0.845154255"),
        ("PEARSON(A1:A5, B1:B5)", "0.845154255"),
        ("RSQ(B1:B5, A1:A5)", "0.714285714"),
        ("SLOPE(B1:B5, A1:A5)", "1"),
        ("INTERCEPT(B1:B5, A1:A5)", "2"),
        ("STEYX(B1:B5, A1:A5)", "1.154700538"),
        ("FORECAST(6+C1, B1:B5, A1:A5)-C1", "8"),
        ("FORECAST.LINEAR(6+C1, B1:B5, A1:A5)-C1", "8"),
    ];
    let ys = [4, 3, 5, 5, 8];
    for offset in ["0", "1000000000", "-1000000000"] {
        let mut model = new_empty_model();
        model._set("C1", offset);
        for row in 1..=5 {
            model._set(&format!("A{row}"), &format!("={offset}+{row}"));
            model._set(&format!("B{row}"), &format!("={offset}+{}", ys[row - 1]));
        }
        for (row, (formula, _)) in cases.iter().enumerate() {
            model._set(&format!("D{}", row + 1), &format!("={formula}"));
        }
        model.evaluate();
        for (row, (formula, expected)) in cases.iter().enumerate() {
            let cell = format!("D{}", row + 1);
            assert_eq!(model._get_text(&cell), *expected, "{formula} {offset}");
        }
    }
}

// All the x values are equal, so there is no line to fit
#[test]
fn equal_x_values() {
    let mut model = new_empty_model();
    for row in 1..=10 {
        model._set(&format!("A{row}"), "123456789.1");
        model._set(&format!("B{row}"), &format!("{row}"));
    }
    let formulas = [
        "CORREL(A1:A10, B1:B10)",
        "PEARSON(A1:A10, B1:B10)",
        "RSQ(B1:B10, A1:A10)",
        "SLOPE(B1:B10, A1:A10)",
        "INTERCEPT(B1:B10, A1:A10)",
        "STEYX(B1:B10, A1:A10)",
        "FORECAST(1, B1:B10, A1:A10)",
    ];
    for (row, formula) in formulas.iter().enumerate() {
        model._set(&format!("D{}", row + 1), &format!("={formula}"));
    }
    model.evaluate();
    for (row, formula) in formulas.iter().enumerate() {
        let cell = format!("D{}", row + 1);
        assert_eq!(model._get_text(&cell), *"#DIV/0!", "{formula}");
    }
}

// A different number of values gives #N/A in every function that pairs two
// ranges or arrays
#[test]
fn different_sizes() {
    let mut model = new_empty_model();
    for row in 1..=3 {
        model._set(&format!("A{row}"), &format!("{row}"));
        model._set(&format!("B{row}"), &format!("{}", 2 * row));
    }
    let formulas = [
        "CORREL(A1:A3, B1:B2)",
        "PEARSON(A1:A3, B1:B2)",
        "RSQ(B1:B2, A1:A3)",
        "SLOPE(B1:B2, A1:A3)",
        "INTERCEPT(B1:B2, A1:A3)",
        "STEYX(B1:B2, A1:A3)",
        "FORECAST(1, B1:B2, A1:A3)",
        "FORECAST.LINEAR(1, B1:B2, A1:A3)",
        "CHISQ.TEST(A1:A3, B1:B2)",
        "CORREL({1,2,3}, {1,2})",
    ];
    for (row, formula) in formulas.iter().enumerate() {
        model._set(&format!("D{}", row + 1), &format!("={formula}"));
    }
    model.evaluate();
    for (row, formula) in formulas.iter().enumerate() {
        let cell = format!("D{}", row + 1);
        assert_eq!(model._get_text(&cell), *"#N/A", "{formula}");
    }
}
