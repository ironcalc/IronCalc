#![allow(clippy::unwrap_used)]

use crate::test::util::new_empty_model;

// ── FREQUENCY ────────────────────────────────────────────────────────────────

#[test]
fn test_frequency_basic() {
    let mut model = new_empty_model();
    // data: 1,2,3,4,5  bins: 2,4
    model._set("A1", "1");
    model._set("A2", "2");
    model._set("A3", "3");
    model._set("A4", "4");
    model._set("A5", "5");
    model._set("B1", "2");
    model._set("B2", "4");
    model._set("C1", "=FREQUENCY(A1:A5, B1:B2)");
    model.evaluate();
    // ≤2: {1,2}=2, (2,4]: {3,4}=2, >4: {5}=1
    assert_eq!(model._get_text("C1"), "2");
    assert_eq!(model._get_text("C2"), "2");
    assert_eq!(model._get_text("C3"), "1");
}

// ── MODE.SNGL ────────────────────────────────────────────────────────────────

#[test]
fn test_mode_sngl_basic() {
    let mut model = new_empty_model();
    model._set("A1", "3");
    model._set("A2", "1");
    model._set("A3", "3");
    model._set("A4", "2");
    model._set("B1", "=MODE.SNGL(A1:A4)");
    model.evaluate();
    assert_eq!(model._get_text("B1"), "3");
}

#[test]
fn test_mode_sngl_no_mode_returns_na() {
    let mut model = new_empty_model();
    model._set("A1", "1");
    model._set("A2", "2");
    model._set("A3", "3");
    model._set("B1", "=MODE.SNGL(A1:A3)");
    model.evaluate();
    assert_eq!(model._get_text("B1"), "#N/A");
}

// ── MODE.MULT ────────────────────────────────────────────────────────────────

#[test]
fn test_mode_mult_two_modes() {
    let mut model = new_empty_model();
    // 1,1,2,2,3 → modes are 1 and 2
    model._set("A1", "1");
    model._set("A2", "1");
    model._set("A3", "2");
    model._set("A4", "2");
    model._set("A5", "3");
    model._set("B1", "=MODE.MULT(A1:A5)");
    model.evaluate();
    assert_eq!(model._get_text("B1"), "1");
    assert_eq!(model._get_text("B2"), "2");
}

// ── PERCENTILE.INC ───────────────────────────────────────────────────────────

#[test]
fn test_percentile_inc_median() {
    let mut model = new_empty_model();
    model._set("A1", "1");
    model._set("A2", "2");
    model._set("A3", "3");
    model._set("A4", "4");
    model._set("A5", "5");
    model._set("B1", "=PERCENTILE.INC(A1:A5, 0.5)");
    model.evaluate();
    assert_eq!(model._get_text("B1"), "3");
}

#[test]
fn test_percentile_inc_q1() {
    let mut model = new_empty_model();
    model._set("A1", "1");
    model._set("A2", "2");
    model._set("A3", "3");
    model._set("A4", "4");
    model._set("B1", "=PERCENTILE.INC(A1:A4, 0.25)");
    model.evaluate();
    // rank = 0.25 * 3 = 0.75 → 1 + 0.75*(2-1) = 1.75
    let v: f64 = model._get_text("B1").parse().unwrap();
    assert!((v - 1.75).abs() < 1e-10);
}

// ── PERCENTILE.EXC ───────────────────────────────────────────────────────────

#[test]
fn test_percentile_exc_basic() {
    let mut model = new_empty_model();
    model._set("A1", "1");
    model._set("A2", "2");
    model._set("A3", "3");
    model._set("A4", "4");
    model._set("B1", "=PERCENTILE.EXC(A1:A4, 0.25)");
    model.evaluate();
    // rank = 0.25*(4+1)-1 = 0.25 → 1 + 0.25*(2-1) = 1.25
    let v: f64 = model._get_text("B1").parse().unwrap();
    assert!((v - 1.25).abs() < 1e-10);
}

// ── PERCENTRANK.INC ──────────────────────────────────────────────────────────

#[test]
fn test_percentrank_inc_exact_match() {
    let mut model = new_empty_model();
    model._set("A1", "1");
    model._set("A2", "2");
    model._set("A3", "3");
    model._set("A4", "4");
    model._set("A5", "5");
    // rank of 3 in {1,2,3,4,5}: 2/4 = 0.5
    model._set("B1", "=PERCENTRANK.INC(A1:A5, 3)");
    model.evaluate();
    let v: f64 = model._get_text("B1").parse().unwrap();
    assert!((v - 0.5).abs() < 0.001);
}

// ── PERCENTRANK.EXC ──────────────────────────────────────────────────────────

#[test]
fn test_percentrank_exc_basic() {
    let mut model = new_empty_model();
    model._set("A1", "1");
    model._set("A2", "2");
    model._set("A3", "3");
    model._set("A4", "4");
    model._set("A5", "5");
    // rank of 3: position 2 (0-indexed) → (2+1)/(5+1) = 3/6 = 0.5
    model._set("B1", "=PERCENTRANK.EXC(A1:A5, 3)");
    model.evaluate();
    let v: f64 = model._get_text("B1").parse().unwrap();
    assert!((v - 0.5).abs() < 0.001);
}

// ── PERMUT ───────────────────────────────────────────────────────────────────

#[test]
fn test_permut_basic() {
    let mut model = new_empty_model();
    model._set("A1", "=PERMUT(6, 2)");
    model.evaluate();
    // 6*5 = 30
    assert_eq!(model._get_text("A1"), "30");
}

#[test]
fn test_permut_invalid() {
    let mut model = new_empty_model();
    model._set("A1", "=PERMUT(2, 6)");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "#NUM!");
}

#[test]
fn test_permut_values() {
    let mut model = new_empty_model();
    model._set("A1", "=PERMUT(0, 0)");
    model._set("A2", "=PERMUT(10, 10)");
    model._set("A3", "=PERMUT(100, 3)");
    model._set("A4", "=PERMUT(170, 170)");
    model._set("A5", "=PERMUT(171, 171)");
    model._set("A6", "=PERMUT(6.9, 2.9)");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "1");
    assert_eq!(model._get_text("A2"), "3628800");
    assert_eq!(model._get_text("A3"), "970200");
    assert_eq!(model._get_text("A4"), "7.25742E+306");
    assert_eq!(model._get_text("A5"), "#NUM!");
    assert_eq!(model._get_text("A6"), "30");
}

// These used to loop once per unit of the second argument
#[test]
fn test_permut_huge_arguments() {
    let mut model = new_empty_model();
    model._set("A1", "=PERMUT(1E+15, 1E+15)");
    model._set("A2", "=PERMUT(1E+30, 1)");
    model._set("A3", "=PERMUT(1E+300, 1E+299)");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "#NUM!");
    assert_eq!(model._get_text("A2"), "1E+30");
    assert_eq!(model._get_text("A3"), "#NUM!");
}

// ── PERMUTATIONA ─────────────────────────────────────────────────────────────

#[test]
fn test_permutationa_basic() {
    let mut model = new_empty_model();
    model._set("A1", "=PERMUTATIONA(3, 2)");
    model.evaluate();
    // 3^2 = 9
    assert_eq!(model._get_text("A1"), "9");
}

// ── PROB ─────────────────────────────────────────────────────────────────────

#[test]
fn test_prob_basic() {
    let mut model = new_empty_model();
    // x: 1,2,3,4  prob: 0.1, 0.2, 0.3, 0.4
    model._set("A1", "1");
    model._set("A2", "2");
    model._set("A3", "3");
    model._set("A4", "4");
    model._set("B1", "0.1");
    model._set("B2", "0.2");
    model._set("B3", "0.3");
    model._set("B4", "0.4");
    model._set("C1", "=PROB(A1:A4, B1:B4, 2, 3)");
    model.evaluate();
    // P(2<=x<=3) = 0.2+0.3 = 0.5
    let v: f64 = model._get_text("C1").parse().unwrap();
    assert!((v - 0.5).abs() < 1e-10);
}

// ── QUARTILE.INC ─────────────────────────────────────────────────────────────

#[test]
fn test_quartile_inc_q2_is_median() {
    let mut model = new_empty_model();
    model._set("A1", "1");
    model._set("A2", "2");
    model._set("A3", "3");
    model._set("A4", "4");
    model._set("A5", "5");
    model._set("B1", "=QUARTILE.INC(A1:A5, 2)");
    model.evaluate();
    assert_eq!(model._get_text("B1"), "3");
}

// ── QUARTILE.EXC ─────────────────────────────────────────────────────────────

#[test]
fn test_quartile_exc_q2() {
    let mut model = new_empty_model();
    model._set("A1", "1");
    model._set("A2", "2");
    model._set("A3", "3");
    model._set("A4", "4");
    model._set("A5", "5");
    model._set("B1", "=QUARTILE.EXC(A1:A5, 2)");
    model.evaluate();
    assert_eq!(model._get_text("B1"), "3");
}

// ── TRIMMEAN ─────────────────────────────────────────────────────────────────

#[test]
fn test_trimmean_basic() {
    let mut model = new_empty_model();
    // data: 1,2,3,4,5,6,7,8,9,10  percent=0.2 → trim 1 from each end → mean(2..9)
    for i in 1..=10 {
        model._set(&format!("A{i}"), &i.to_string());
    }
    model._set("B1", "=TRIMMEAN(A1:A10, 0.2)");
    model.evaluate();
    // trim 1 from each end of [1..10]: mean(2,3,4,5,6,7,8,9) = 44/8 = 5.5
    let v: f64 = model._get_text("B1").parse().unwrap();
    assert!((v - 5.5).abs() < 1e-10);
}

// ── LINEST ───────────────────────────────────────────────────────────────────

#[test]
fn test_linest_slope_intercept() {
    let mut model = new_empty_model();
    // y = 2x + 1: data (1,3), (2,5), (3,7)
    model._set("A1", "3");
    model._set("A2", "5");
    model._set("A3", "7");
    model._set("B1", "1");
    model._set("B2", "2");
    model._set("B3", "3");
    model._set("C1", "=LINEST(A1:A3, B1:B3)");
    model.evaluate();
    // slope = 2, intercept = 1
    let slope: f64 = model._get_text("C1").parse().unwrap();
    let intercept: f64 = model._get_text("D1").parse().unwrap();
    assert!((slope - 2.0).abs() < 1e-10);
    assert!((intercept - 1.0).abs() < 1e-10);
}

#[test]
fn test_linest_stats_true() {
    let mut model = new_empty_model();
    // Perfect line y = 2x + 1 → R² = 1
    model._set("A1", "3");
    model._set("A2", "5");
    model._set("A3", "7");
    model._set("B1", "1");
    model._set("B2", "2");
    model._set("B3", "3");
    model._set("C1", "=LINEST(A1:A3, B1:B3, TRUE, TRUE)");
    model.evaluate();
    // LINEST stats=TRUE returns 5×2 array at C1:D5; R² is at C3
    let r_sq: f64 = model._get_text("C3").parse().unwrap();
    assert!(
        (r_sq - 1.0).abs() < 1e-10,
        "R² should be 1 for perfect fit, got {r_sq}"
    );
}

// ── TREND ────────────────────────────────────────────────────────────────────

#[test]
fn test_trend_basic() {
    let mut model = new_empty_model();
    // y = 2x + 1
    model._set("A1", "3");
    model._set("A2", "5");
    model._set("A3", "7");
    model._set("B1", "1");
    model._set("B2", "2");
    model._set("B3", "3");
    model._set("D1", "4");
    model._set("D2", "5");
    model._set("C1", "=TREND(A1:A3, B1:B3, D1:D2)");
    model.evaluate();
    // TREND(x=4) = 9, TREND(x=5) = 11
    let v1: f64 = model._get_text("C1").parse().unwrap();
    let v2: f64 = model._get_text("C2").parse().unwrap();
    assert!((v1 - 9.0).abs() < 1e-10);
    assert!((v2 - 11.0).abs() < 1e-10);
}

// ── GROWTH ───────────────────────────────────────────────────────────────────

#[test]
fn test_growth_basic() {
    let mut model = new_empty_model();
    // y = 2 * 3^x at x=1,2,3: y = 6, 18, 54
    model._set("A1", "6");
    model._set("A2", "18");
    model._set("A3", "54");
    model._set("B1", "1");
    model._set("B2", "2");
    model._set("B3", "3");
    model._set("D1", "4");
    model._set("C1", "=GROWTH(A1:A3, B1:B3, D1)");
    model.evaluate();
    // GROWTH(x=4) ≈ 2 * 3^4 = 162
    let v: f64 = model._get_text("C1").parse().unwrap();
    assert!(
        (v - 162.0).abs() < 0.01,
        "GROWTH(4) should be ~162, got {v}"
    );
}

// ── LOGEST ───────────────────────────────────────────────────────────────────

#[test]
fn test_logest_basic() {
    let mut model = new_empty_model();
    // y = 2 * 3^x: same data as GROWTH test
    model._set("A1", "6");
    model._set("A2", "18");
    model._set("A3", "54");
    model._set("B1", "1");
    model._set("B2", "2");
    model._set("B3", "3");
    model._set("C1", "=LOGEST(A1:A3, B1:B3)");
    model.evaluate();
    // Returns {m, b} where y = b * m^x; m ≈ 3, b ≈ 2
    let m: f64 = model._get_text("C1").parse().unwrap();
    let b: f64 = model._get_text("D1").parse().unwrap();
    assert!((m - 3.0).abs() < 0.01, "m should be ≈3, got {m}");
    assert!((b - 2.0).abs() < 0.01, "b should be ≈2, got {b}");
}

// ── Regression edge cases (#1803, #1599, #1397) ──────────────────────────────

#[test]
fn test_trend_row_orientation() {
    let mut model = new_empty_model();
    // known_y's and known_x's laid out as rows: y = 2x + 1
    model._set("A1", "3");
    model._set("B1", "5");
    model._set("C1", "7");
    model._set("A2", "1");
    model._set("B2", "2");
    model._set("C2", "3");
    model._set("A3", "4");
    model._set("B3", "5");
    model._set("A5", "=TREND(A1:C1, A2:C2, A3:B3)");
    model.evaluate();
    // The result spills horizontally, following the shape of new_x's
    assert_eq!(model._get_text("A5"), "9");
    assert_eq!(model._get_text("B5"), "11");
}

#[test]
fn test_trend_growth_empty_args_use_defaults() {
    let mut model = new_empty_model();
    // Omitted known_x's means {1;2;3}, omitted const means TRUE
    model._set("A1", "=TREND({3;5;7},,{4},)");
    model._set("B1", "=GROWTH({6;18;54},,{4},)");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "9");
    assert_eq!(model._get_text("B1"), "162");
}

#[test]
fn test_trend_non_numeric_data_is_value_error() {
    let mut model = new_empty_model();
    model._set("A1", "10");
    // A2 is left empty
    model._set("B1", "1");
    model._set("B2", "2");
    model._set("C1", "=TREND({10;20},{\"a\";2},3)");
    model._set("C2", "=TREND({10;20},{TRUE;2},3)");
    model._set("C3", "=TREND(A1:A2, B1:B2, 3)");
    model.evaluate();
    assert_eq!(model._get_text("C1"), "#VALUE!");
    assert_eq!(model._get_text("C2"), "#VALUE!");
    assert_eq!(model._get_text("C3"), "#VALUE!");
}

#[test]
fn test_trend_const_argument_coercion() {
    let mut model = new_empty_model();
    // y = 2x + 1. Through the origin (const = FALSE): b = Σxy/Σx² = 34/14,
    // so TREND(4) = 4 * 34/14 ≈ 9.714285714
    model._set("A1", "3");
    model._set("A2", "5");
    model._set("A3", "7");
    model._set("B1", "1");
    model._set("B2", "2");
    model._set("B3", "3");
    // D1 is left empty: an empty cell is FALSE, not the default TRUE
    model._set("D2", "0");
    model._set("D3", "1");
    model._set("C1", "=TREND(A1:A3, B1:B3, 4, D1)");
    model._set("C2", "=TREND(A1:A3, B1:B3, 4, D2:D3)");
    model._set("C3", "=TREND(A1:A3, B1:B3, 4, \"TRUE\")");
    model._set("C4", "=TREND(A1:A3, B1:B3, 4, \"abc\")");
    model.evaluate();
    assert_eq!(model._get_text("C1"), "9.714285714");
    // A multi-cell range only looks at its top-left cell (D2 = 0 → FALSE)
    assert_eq!(model._get_text("C2"), "9.714285714");
    assert_eq!(model._get_text("C3"), "9");
    assert_eq!(model._get_text("C4"), "#VALUE!");
}

#[test]
fn test_trend_multiple_regression() {
    let mut model = new_empty_model();
    // y = 1 + 2·x1 + 3·x2
    model._set("A1", "6");
    model._set("A2", "5");
    model._set("A3", "13");
    model._set("A4", "12");
    model._set("B1", "1");
    model._set("B2", "2");
    model._set("B3", "3");
    model._set("B4", "4");
    model._set("C1", "1");
    model._set("C2", "0");
    model._set("C3", "2");
    model._set("C4", "1");
    model._set("E1", "=TREND(A1:A4, B1:C4, {5,2})");
    model.evaluate();
    assert_eq!(model._get_text("E1"), "17");
}

#[test]
fn test_trend_shape_mismatch_is_ref_error() {
    let mut model = new_empty_model();
    // known_x's has fewer rows than known_y's
    model._set("A1", "=TREND({1;2;3},{1;2})");
    // Two variables in known_x's but new_x's has three columns
    model._set("A2", "=TREND({6;5;13;12},{1,1;2,0;3,2;4,1},{5,2,1})");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "#REF!");
    assert_eq!(model._get_text("A2"), "#REF!");
}

#[test]
fn test_linest_collinear_column_gets_zero() {
    let mut model = new_empty_model();
    // x2 = 2·x1, so only one of them carries information: y = 2·x1 + 1 = x2 + 1
    model._set("A1", "=LINEST({3;5;7},{1,2;2,4;3,6})");
    // Same columns in the other order
    model._set("A2", "=LINEST({3;5;7},{2,1;4,2;6,3})");
    model.evaluate();
    // Output order is {m2, m1, b}. Like Excel, the larger column (2·x1) is kept and
    // the other one dropped, whatever their order
    assert_eq!(model._get_text("A1"), "1");
    assert_eq!(model._get_text("B1"), "0");
    assert_eq!(model._get_text("C1"), "1");
    assert_eq!(model._get_text("A2"), "0");
    assert_eq!(model._get_text("B2"), "1");
    assert_eq!(model._get_text("C2"), "1");
}

#[test]
fn test_linest_zero_degrees_of_freedom() {
    let mut model = new_empty_model();
    // Two points and two parameters: exact fit with df = 0
    model._set("A1", "=LINEST({3;5},{1;2},TRUE,TRUE)");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "2");
    assert_eq!(model._get_text("B1"), "1");
    // Standard errors collapse to 0 and the F statistic is undefined
    assert_eq!(model._get_text("A2"), "0");
    assert_eq!(model._get_text("B3"), "0");
    assert_eq!(model._get_text("A4"), "#NUM!");
    assert_eq!(model._get_text("B4"), "0");
}

#[test]
fn test_trend_linest_lift_over_array_constants() {
    let mut model = new_empty_model();
    // Each value of the array constant computes its own result: 31/14·4 without
    // intercept and 28/3 with it. LINEST keeps the top-left value (the slope).
    model._set("A1", "=TREND({2;4;7},{1;2;3},4,{FALSE,TRUE})");
    model._set("A3", "=LINEST({2;4;7},{1;2;3},{FALSE,TRUE},{TRUE;FALSE})");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "8.857142857");
    assert_eq!(model._get_text("B1"), "9.333333333");
    // A row and a column broadcast into a 2×2 grid
    assert_eq!(model._get_text("A3"), "2.214285714");
    assert_eq!(model._get_text("B3"), "2.5");
    assert_eq!(model._get_text("A4"), "2.214285714");
    assert_eq!(model._get_text("B4"), "2.5");
}

// ── whole columns ────────────────────────────────────────────────────────────

// A whole column is read only as far as the sheet's used area: the cells past
// it are empty, and RANK, PERCENTILE, QUARTILE, MODE, FREQUENCY and PROB skip
// empty cells. FREQUENCY spills one count per number in its bins, so a whole
// column of bins gives the same shape.
#[test]
fn test_whole_columns() {
    let mut model = new_empty_model();
    model._set("D1", "1");
    model._set("D2", "2");
    model._set("D3", "2");
    model._set("D4", "text");
    model._set("D5", "5");
    model._set("E1", "2");
    model._set("E2", "4");
    model._set("F1", "0.25");
    model._set("F2", "0.5");
    model._set("F3", "0.25");
    model._set("G1", "1");
    model._set("G2", "2");
    model._set("G3", "3");
    model._set("A1", "=RANK.EQ(2,D:D)");
    model._set("A2", "=RANK.AVG(2,D:D,1)");
    model._set("A3", "=PERCENTILE.INC(D:D,0.5)");
    model._set("A4", "=QUARTILE.INC(D:D,3)");
    model._set("A5", "=MODE.SNGL(D:D)");
    model._set("A6", "=PROB(G:G,F:F,2)");
    model._set("A7", "=PERCENTRANK.INC(D:D,2)");
    model._set("B1", "=FREQUENCY(D:D,E:E)");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "2");
    assert_eq!(model._get_text("A2"), "2.5");
    assert_eq!(model._get_text("A3"), "2");
    assert_eq!(model._get_text("A4"), "2.75");
    assert_eq!(model._get_text("A5"), "2");
    assert_eq!(model._get_text("A6"), "0.5");
    assert_eq!(model._get_text("A7"), "0.333");
    assert_eq!(model._get_text("B1"), "3");
    assert_eq!(model._get_text("B2"), "0");
    assert_eq!(model._get_text("B3"), "1");
    assert_eq!(model._get_text("B4"), "");
}

#[test]
fn test_whole_column_sees_a_spill_beyond_the_used_area() {
    let mut model = new_empty_model();
    model._set("A1", "=SEQUENCE(1,1,PERCENTILE.INC(D:D,1))");
    model._set("B1", "=SEQUENCE(1,1,RANK.EQ(1,D:D))");
    model._set("C1", "=SEQUENCE(3,1,10)");
    model._set("D1", "=SEQUENCE(5)");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "5");
    assert_eq!(model._get_text("B1"), "5");
    assert!(model.evaluation.restarts_in_last_evaluation >= 1);
}
