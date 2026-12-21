#![allow(clippy::unwrap_used)]

use crate::test::util::new_empty_model;

#[test]
fn test_fn_t_dist_smoke() {
    let mut model = new_empty_model();

    // Valid: cumulative (left-tail CDF)
    model._set("A1", "=T.DIST(2, 10, TRUE)");
    // Valid: probability density function (PDF)
    model._set("B1", "=T.DIST(2, 10, FALSE)");

    // Wrong number of arguments
    model._set("A2", "=T.DIST(2, 10)");
    model._set("A3", "=T.DIST(2, 10, TRUE, FALSE)");

    // Domain error: df < 1 -> #NUM!
    model._set("A4", "=T.DIST(2, 0, TRUE)");
    model._set("A5", "=T.DIST(2, -1, TRUE)");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"0.963305983");
    assert_eq!(model._get_text("B1"), *"0.061145766");

    assert_eq!(model._get_text("A2"), *"#ERROR!");
    assert_eq!(model._get_text("A3"), *"#ERROR!");
    assert_eq!(model._get_text("A4"), *"#NUM!");
    assert_eq!(model._get_text("A5"), *"#NUM!");
}

#[test]
fn test_fn_t_dist_rt_smoke() {
    let mut model = new_empty_model();

    // Valid: right tail probability
    model._set("A1", "=T.DIST.RT(2, 10)");

    // Wrong number of arguments
    model._set("A2", "=T.DIST.RT(2)");
    model._set("A3", "=T.DIST.RT(2, 10, TRUE)");

    // Domain error: df < 1
    model._set("A4", "=T.DIST.RT(2, 0)");
    model._set("A5", "=T.DIST.RT(2, -1)");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"0.036694017");

    assert_eq!(model._get_text("A2"), *"#ERROR!");
    assert_eq!(model._get_text("A3"), *"#ERROR!");
    assert_eq!(model._get_text("A4"), *"#NUM!");
    assert_eq!(model._get_text("A5"), *"#NUM!");
}

#[test]
fn test_fn_t_dist_2t_smoke() {
    let mut model = new_empty_model();

    // Valid: two-tailed probability
    model._set("A1", "=T.DIST.2T(2, 10)");

    // In the limit case of x = 0, the two-tailed probability is 1.0
    model._set("A4", "=T.DIST.2T(0, 10)");

    // Wrong number of arguments
    model._set("A2", "=T.DIST.2T(2)");
    model._set("A3", "=T.DIST.2T(2, 10, TRUE)");

    // Domain errors:
    // x < 0 -> #NUM!
    model._set("A5", "=T.DIST.2T(-0.001, 10)");
    // df < 1 -> #NUM!
    model._set("A6", "=T.DIST.2T(2, 0)");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"0.073388035");
    assert_eq!(model._get_text("A4"), *"1");

    assert_eq!(model._get_text("A2"), *"#ERROR!");
    assert_eq!(model._get_text("A3"), *"#ERROR!");
    assert_eq!(model._get_text("A5"), *"#NUM!");
    assert_eq!(model._get_text("A6"), *"#NUM!");
}

#[test]
fn test_fn_t_inv_smoke() {
    let mut model = new_empty_model();

    // Valid: upper and lower tail
    model._set("A1", "=T.INV(0.95, 10)");
    model._set("A2", "=T.INV(0.05, 10)");
    // limit case:
    model._set("B2", "=T.INV(0.95, 1)");

    // Wrong number of arguments
    model._set("A3", "=T.INV(0.95)");
    model._set("A4", "=T.INV(0.95, 10, 1)");

    // Domain errors:
    // p <= 0 or >= 1 is #NUM!, except T.INV(0, 1), which is #DIV/0!
    // (see test_fn_t_inv_probability_zero_one_df).
    model._set("A5", "=T.INV(0, 10)");
    model._set("A6", "=T.INV(1, 10)");
    // df < 1
    model._set("A7", "=T.INV(0.95, 0)");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"1.812461123");
    assert_eq!(model._get_text("A2"), *"-1.812461123");
    assert_eq!(model._get_text("B2"), *"6.313751515");

    assert_eq!(model._get_text("A3"), *"#ERROR!");
    assert_eq!(model._get_text("A4"), *"#ERROR!");
    assert_eq!(model._get_text("A5"), *"#NUM!");
    assert_eq!(model._get_text("A6"), *"#NUM!");
    assert_eq!(model._get_text("A7"), *"#NUM!");
}

// T.INV(0, 1) is #DIV/0!. T.INV(0, 2) stays #NUM!.
#[test]
fn test_fn_t_inv_probability_zero_one_df() {
    let mut model = new_empty_model();
    // Excel-verified: desktop Excel for Microsoft 365, adamlocalis, 2026-11-22.
    model._set("A1", "=T.INV(0,1)");
    model._set("A2", "=T.INV(0,2)");
    // Excel-verified: desktop Excel for Microsoft 365, adamlocalis, 2026-11-25.
    // Excel also truncates df, so T.INV(0, 1.9) is #DIV/0!.
    model._set("A3", "=T.INV(0,1.9)");
    model._set("A4", "=T.INV(1,1)");
    model._set("A5", "=T.INV(0,TRUE)");
    model.evaluate();

    assert_eq!(model._get_text("A1"), *"#DIV/0!");
    assert_eq!(model._get_text("A2"), *"#NUM!");
    assert_eq!(model._get_text("A3"), *"#DIV/0!");
    assert_eq!(model._get_text("A4"), *"#NUM!");
    assert_eq!(model._get_text("A5"), *"#DIV/0!");
}

#[test]
fn test_fn_t_inv_2t_smoke() {
    let mut model = new_empty_model();

    // Valid: two-tailed critical values
    model._set("A1", "=T.INV.2T(0.1, 10)");
    model._set("A2", "=T.INV.2T(0.05, 10)");

    // p = 1 should give t = 0 (both tails outside are 1.0, so cut at the mean)
    model._set("A3", "=T.INV.2T(1, 10)");

    model._set("A7", "=T.INV.2T(1.5, 10)");

    // Wrong number of arguments
    model._set("A4", "=T.INV.2T(0.1)");
    model._set("A5", "=T.INV.2T(0.1, 10, 1)");

    // Domain errors:
    // p <= 0
    model._set("A6", "=T.INV.2T(0, 10)");
    // df < 1
    model._set("A8", "=T.INV.2T(0.1, 0)");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"1.812461123");
    assert_eq!(model._get_text("A2"), *"2.228138852");
    assert_eq!(model._get_text("A3"), *"0");

    // A probability between 1 and 2 gives minus the value at 2 - p
    assert_eq!(model._get_text("A7"), *"-0.699812061");

    assert_eq!(model._get_text("A4"), *"#ERROR!");
    assert_eq!(model._get_text("A5"), *"#ERROR!");
    assert_eq!(model._get_text("A6"), *"#NUM!");
    assert_eq!(model._get_text("A8"), *"#NUM!");
}

#[test]
fn test_fn_t_dist_arguments() {
    let mut model = new_empty_model();

    model._set("A1", "=T.DIST()");
    model._set("A2", "=T.DIST(8)");
    model._set("A3", "=T.DIST(8, 3)");
    model._set("A4", "=T.DIST(8, 3, TRUE)");
    model._set("A5", "=T.DIST(8, 3, TRUE, 1)");

    model._set("B1", "=T.INV()");
    model._set("B2", "=T.INV(A4)");
    model._set("B3", "=T.INV(A4, 3)");
    model._set("B4", "=T.INV(A4, 3, 1)");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"#ERROR!");
    assert_eq!(model._get_text("A2"), *"#ERROR!");
    assert_eq!(model._get_text("A3"), *"#ERROR!");
    assert_eq!(model._get_text("A4"), *"0.997961711");
    assert_eq!(model._get_text("A5"), *"#ERROR!");

    assert_eq!(model._get_text("B1"), *"#ERROR!");
    assert_eq!(model._get_text("B2"), *"#ERROR!");
    assert_eq!(model._get_text("B3"), *"8");
    assert_eq!(model._get_text("B4"), *"#ERROR!");
}

// Reference values computed with mpmath: (formula, value, relative tolerance)
#[test]
fn test_fn_t_dist_and_inv_precision() {
    let mut model = new_empty_model();
    let cases = [
        ("T.DIST(1.5,10,TRUE)", "0.91774633677727990958", "1E-13"),
        ("T.DIST(-40,5,TRUE)", "9.2059810858864771776E-8", "1E-13"),
        ("T.DIST(0,7,FALSE)", "0.38499145083226732785", "1E-13"),
        ("T.DIST(1.5,10,FALSE)", "0.12744479428709168073", "1E-13"),
        (
            "T.DIST(2,1000000,FALSE)",
            "0.053991060997102184493",
            "1E-13",
        ),
        ("T.DIST.2T(3,4)", "0.039941968071718827276", "1E-13"),
        ("T.DIST.RT(100,3)", "1.1022609615924555587E-6", "1E-13"),
        ("T.INV(0.001,12)", "-3.9296332646264918828", "1E-13"),
        ("T.INV(1E-30,3)", "-10331108360.446529095", "1E-13"),
        ("T.INV.2T(0.05,99)", "1.9842169515864174951", "1E-13"),
        ("T.INV.2T(1E-10,30)", "9.6673517624925579186", "1E-13"),
        (
            "CONFIDENCE.T(0.05,50000,100)",
            "9921.0847579320874755",
            "1E-13",
        ),
    ];
    for (row, (formula, expected, tolerance)) in cases.iter().enumerate() {
        model._set(
            &format!("A{}", row + 1),
            &format!("=ABS({formula}/{expected}-1)<{tolerance}"),
        );
    }
    model.evaluate();

    for (row, (formula, expected, _)) in cases.iter().enumerate() {
        assert_eq!(
            model._get_text(&format!("A{}", row + 1)),
            *"TRUE",
            "{formula} is not {expected}"
        );
    }
}

#[test]
fn test_fn_t_dist_near_zero_keeps_digits() {
    // Near 0 the distribution moves by pdf(0) * x, with pdf(0) = 0.375 for
    // 4 degrees of freedom. 1 - cdf(x) used to round that away entirely.
    let mut model = new_empty_model();
    model._set("A1", "=ROUND((T.DIST(1E-8,4,TRUE)-0.5)*1E8,6)");
    model._set("A2", "=ROUND((0.5-T.DIST(-1E-8,4,TRUE))*1E8,6)");
    model._set("A3", "=ROUND((0.5-T.DIST.RT(1E-8,4))*1E8,6)");
    model._set("A4", "=ROUND((1-T.DIST.2T(1E-8,4))*1E8,6)");
    model._set("A5", "=ROUND((0.5-TDIST(1E-8,4,1))*1E8,6)");
    model.evaluate();
    assert_eq!(model._get_text("A1"), *"0.375");
    assert_eq!(model._get_text("A2"), *"0.375");
    assert_eq!(model._get_text("A3"), *"0.375");
    assert_eq!(model._get_text("A4"), *"0.75");
    assert_eq!(model._get_text("A5"), *"0.375");
}

#[test]
fn test_fn_t_inv_2t_probability_above_one() {
    let mut model = new_empty_model();
    model._set("A2", "=T.INV.2T(1.5, 10)+T.INV.2T(0.5, 10)");
    model._set("A3", "=T.INV.2T(1.5, 2.9)+T.INV.2T(0.5, 2)");
    model._set("A4", "=T.INV.2T(2, 10)");
    model._set("A5", "=T.INV.2T(2.5, 10)");
    model._set(
        "A6",
        "=ABS(T.INV.2T(1.0000001, 10)/-1.2849890182155129E-7-1)<1E-7",
    );
    model._set("A7", "=T.INV.2T(1.999, 10)");
    model.evaluate();

    assert_eq!(model._get_text("A2"), *"0");
    assert_eq!(model._get_text("A3"), *"0");
    assert_eq!(model._get_text("A4"), *"#NUM!");
    assert_eq!(model._get_text("A5"), *"#NUM!");
    assert_eq!(model._get_text("A6"), *"TRUE");
    assert_eq!(model._get_text("A7"), *"-4.586893859");
}

#[test]
fn test_fn_t_dist_density_below_one_degree_of_freedom() {
    let mut model = new_empty_model();
    model._set("A1", "=T.DIST(,,)");
    model._set("A2", "=T.DIST(0, 0, FALSE)");
    // The cumulative function is out of range instead
    model._set("A3", "=T.DIST(1, 0, TRUE)");
    model._set("A4", "=T.DIST(1, , TRUE)");
    model._set("A5", "=T.DIST(1, -1, FALSE)");
    model._set("A6", "=T.DIST(1, 0, FALSE)");
    model._set("A7", "=T.DIST(0, 0.5, FALSE)");
    model._set("A8", "=T.DIST(1, -1, TRUE)");
    model.evaluate();

    assert_eq!(model._get_text("A1"), *"#DIV/0!");
    assert_eq!(model._get_text("A2"), *"#DIV/0!");
    assert_eq!(model._get_text("A3"), *"#NUM!");
    assert_eq!(model._get_text("A4"), *"#NUM!");
    assert_eq!(model._get_text("A5"), *"#DIV/0!");
    assert_eq!(model._get_text("A6"), *"#DIV/0!");
    assert_eq!(model._get_text("A7"), *"#DIV/0!");
    assert_eq!(model._get_text("A8"), *"#NUM!");
}
