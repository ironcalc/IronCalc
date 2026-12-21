#![allow(clippy::unwrap_used)]

use crate::test::util::new_empty_model;
#[test]
fn test_fn_gamma() {
    let mut model = new_empty_model();

    // Valid inputs
    model._set("A1", "=GAMMA(1)");
    model._set("A2", "=GAMMA(5)");
    model._set("A3", "=GAMMA(2.5)");

    // Domain errors: x <= 0 -> #NUM!
    model._set("A4", "=GAMMA(0)");
    model._set("A5", "=GAMMA(-1)");

    // Wrong number of arguments -> #ERROR!
    model._set("A6", "=GAMMA()");
    model._set("A7", "=GAMMA(0.1, 2)");

    // Should accept booleans
    model._set("A8", "=GAMMA(TRUE)");
    model._set("A9", "=GAMMA(FALSE)");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"1");
    assert_eq!(model._get_text("A2"), *"24");
    assert_eq!(model._get_text("A3"), *"1.329340388");

    assert_eq!(model._get_text("A4"), *"#NUM!");
    assert_eq!(model._get_text("A5"), *"#NUM!");

    assert_eq!(model._get_text("A6"), *"#ERROR!");
    assert_eq!(model._get_text("A7"), *"#ERROR!");

    assert_eq!(model._get_text("A8"), *"1");
    assert_eq!(model._get_text("A9"), *"#NUM!");
}

#[test]
fn test_fn_gamma_dist() {
    let mut model = new_empty_model();

    // Valid inputs
    model._set("A1", "=GAMMA.DIST(10, 9, 2, TRUE)");
    model._set("A2", "=GAMMA.DIST(2, 2, 2, TRUE)");
    model._set("A3", "=GAMMA.DIST(0, 9, 2, FALSE)");

    // Wrong number of arguments -> #ERROR!
    model._set("A4", "=GAMMA.DIST()");
    model._set("A5", "=GAMMA.DIST(10)");
    model._set("A6", "=GAMMA.DIST(10, 9)");
    model._set("A7", "=GAMMA.DIST(10, 9, 2)");
    model._set("A8", "=GAMMA.DIST(10, 9, 2, TRUE, 2)");

    // Should accept booleans
    model._set("A9", "=GAMMA.DIST(TRUE, 1, 2, TRUE)");
    model._set("A10", "=GAMMA.DIST(10, TRUE, 2, TRUE)");
    model._set("A11", "=GAMMA.DIST(10, 9, TRUE, TRUE)");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"0.068093635");
    assert_eq!(model._get_text("A2"), *"0.264241118");
    assert_eq!(model._get_text("A3"), *"0");

    assert_eq!(model._get_text("A4"), *"#ERROR!");
    assert_eq!(model._get_text("A5"), *"#ERROR!");
    assert_eq!(model._get_text("A6"), *"#ERROR!");
    assert_eq!(model._get_text("A7"), *"#ERROR!");
    assert_eq!(model._get_text("A8"), *"#ERROR!");

    assert_eq!(model._get_text("A9"), *"0.39346934");
    assert_eq!(model._get_text("A10"), *"0.993262053");
    assert_eq!(model._get_text("A11"), *"0.667180321");
}

#[test]
fn test_fn_gamma_inv() {
    let mut model = new_empty_model();

    // Valid inputs
    model._set("A1", "=GAMMA.INV(0.5, 9, 2)");
    model._set("A2", "=GAMMA.INV(0.25, 9, 2)");
    model._set("A3", "=GAMMA.INV(0.75, 9, 2)");

    // Wrong number of arguments -> #ERROR!
    model._set("A4", "=GAMMA.INV()");
    model._set("A5", "=GAMMA.INV(0.5)");
    model._set("A6", "=GAMMA.INV(0.5, 9)");
    model._set("A7", "=GAMMA.INV(0.5, 9, 2, 1)");

    // Should accept booleans
    model._set("A8", "=GAMMA.INV(TRUE, 1, 2)");
    model._set("A9", "=GAMMA.INV(0.5, TRUE, 2)");
    model._set("A10", "=GAMMA.INV(0.5, 9, TRUE)");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"17.337902369");
    assert_eq!(model._get_text("A2"), *"13.67529035");
    assert_eq!(model._get_text("A3"), *"21.604889796");

    assert_eq!(model._get_text("A4"), *"#ERROR!");
    assert_eq!(model._get_text("A5"), *"#ERROR!");
    assert_eq!(model._get_text("A6"), *"#ERROR!");
    assert_eq!(model._get_text("A7"), *"#ERROR!");

    assert_eq!(model._get_text("A8"), *"#NUM!");
    assert_eq!(model._get_text("A9"), *"1.386294361");
    assert_eq!(model._get_text("A10"), *"8.668951184");
}

#[test]
fn test_fn_gammaln() {
    let mut model = new_empty_model();

    // Valid inputs
    model._set("A1", "=GAMMALN(0.5)");

    // Wrong number of arguments -> #ERROR!
    model._set("A2", "=GAMMALN()");
    model._set("A3", "=GAMMALN(0.5, 9)");

    // Should accept booleans
    model._set("A4", "=GAMMALN(FALSE)");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"0.572364943");

    assert_eq!(model._get_text("A2"), *"#ERROR!");
    assert_eq!(model._get_text("A3"), *"#ERROR!");

    assert_eq!(model._get_text("A4"), *"#NUM!");
}

#[test]
fn test_fn_gammaln_precise() {
    let mut model = new_empty_model();

    // Valid inputs
    model._set("A1", "=GAMMALN.PRECISE(0.5)");

    // Wrong number of arguments -> #ERROR!
    model._set("A2", "=GAMMALN.PRECISE()");
    model._set("A3", "=GAMMALN.PRECISE(0.5, 9)");

    // Should accept booleans
    model._set("A4", "=GAMMALN.PRECISE(FALSE)");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"0.572364943");

    assert_eq!(model._get_text("A2"), *"#ERROR!");
    assert_eq!(model._get_text("A3"), *"#ERROR!");

    assert_eq!(model._get_text("A4"), *"#NUM!");
}

#[test]
fn test_fn_gamma_large_arguments() {
    let mut model = new_empty_model();
    // Γ(x) fits in an f64 up to x ≈ 171.62
    model._set("A1", "=GAMMA(160.5)");
    model._set("A2", "=GAMMA(170)");
    model._set("A3", "=GAMMA(171)");
    model._set("A4", "=GAMMA(171.5)");
    model._set("A5", "=GAMMA(171.6)");
    model._set("A6", "=GAMMA(172)");
    model._set("B1", "=ABS(GAMMA(171)/7.257415615307999E+306-1)<1E-13");
    model._set("B2", "=ABS(GAMMA(171.5)/9.4833675668248E+307-1)<1E-13");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"3.72441E+283");
    assert_eq!(model._get_text("A2"), *"4.26907E+304");
    assert_eq!(model._get_text("A3"), *"7.25742E+306");
    assert_eq!(model._get_text("A4"), *"9.48337E+307");
    assert_eq!(model._get_text("A5"), *"1.5859E+308");
    assert_eq!(model._get_text("A6"), *"#NUM!");
    assert_eq!(model._get_text("B1"), *"TRUE");
    assert_eq!(model._get_text("B2"), *"TRUE");
}

// These used to loop once per unit of the argument
#[test]
fn test_fn_gamma_huge_arguments() {
    let mut model = new_empty_model();
    model._set("A1", "=GAMMA(171.6)");
    model._set("A2", "=GAMMA(171.7)");
    model._set("A3", "=GAMMA(1E+10)");
    model._set("A4", "=GAMMA(1E+300)");
    model.evaluate();

    assert_eq!(model._get_text("A1"), *"1.5859E+308");
    assert_eq!(model._get_text("A2"), *"#NUM!");
    assert_eq!(model._get_text("A3"), *"#NUM!");
    assert_eq!(model._get_text("A4"), *"#NUM!");
}

#[test]
fn test_fn_gamma_integers_are_factorials() {
    let mut model = new_empty_model();
    // Γ(n) = (n - 1)!, to the last digit while it is an exact double
    for n in 1..=23 {
        model._set(&format!("A{n}"), &format!("=GAMMA({n})-FACT({n}-1)"));
    }
    // After that, within a few units in the last place
    for n in 24..=171 {
        model._set(
            &format!("A{n}"),
            &format!("=ABS(GAMMA({n})/FACT({n}-1)-1)<1E-15"),
        );
    }
    model.evaluate();

    for n in 1..=23 {
        assert_eq!(model._get_text(&format!("A{n}")), *"0", "GAMMA({n})");
    }
    for n in 24..=171 {
        assert_eq!(model._get_text(&format!("A{n}")), *"TRUE", "GAMMA({n})");
    }
}

#[test]
fn test_fn_gamma_ln_near_its_zeros() {
    let mut model = new_empty_model();
    // ln Γ(x) crosses zero at 1 and 2: the digits there are all significant
    model._set("A1", "=GAMMALN(1)");
    model._set("A2", "=GAMMALN(2)");
    model._set("A3", "=GAMMALN(1.000001)*1E+6");
    model._set("A4", "=GAMMALN(2.000001)*1E+6");
    model._set("A5", "=GAMMALN.PRECISE(1.000001)*1E+6");
    model.evaluate();

    assert_eq!(model._get_text("A1"), *"0");
    assert_eq!(model._get_text("A2"), *"0");
    assert_eq!(model._get_text("A3"), *"-0.577214842");
    assert_eq!(model._get_text("A4"), *"0.422784658");
    assert_eq!(model._get_text("A5"), *"-0.577214842");
}

// Reference values computed with mpmath: (formula, value, relative tolerance)
#[test]
fn test_fn_gamma_dist_and_inv_precision() {
    let mut model = new_empty_model();
    let cases = [
        ("GAMMA.DIST(10,9,2,TRUE)", "0.06809363472184855877", "1E-14"),
        (
            "GAMMA.DIST(10,9,2,FALSE)",
            "0.032639019674079372329",
            "1E-14",
        ),
        (
            "GAMMA.DIST(2000,1000,2,TRUE)",
            "0.5042052441802155085",
            "1E-14",
        ),
        (
            "GAMMA.DIST(1E-5,9,2,TRUE)",
            "5.3822646906896911142E-54",
            "1E-13",
        ),
        (
            "(1-GAMMA.DIST(0.3,0.5,3,TRUE))",
            "0.65472084601857702044",
            "1E-14",
        ),
        ("GAMMA.INV(1E-7,9,2)", "1.4902187371078088989", "1E-14"),
        ("GAMMA.INV(0.5,1000,2)", "1999.3333728539303641", "1E-14"),
        ("GAMMA.INV(0.25,0.1,5)", "2.8958566474848032612E-6", "1E-13"),
        ("GAMMA.INV(GAMMA.DIST(10,9,2,TRUE),9,2)", "10", "1E-14"),
        (
            "GAMMA.INV(GAMMA.DIST(3,200,0.02,TRUE),200,0.02)",
            "3",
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
fn test_fn_gamma_dist_density_at_zero() {
    let mut model = new_empty_model();
    model._set("A1", "=GAMMA.DIST(0, 1, 1, FALSE)");
    model._set("A2", "=GAMMA.DIST(0, 0.5, 1, FALSE)");
    model._set("A3", "=GAMMA.DIST(0, 9, 2, FALSE)");
    // The cumulative function is fine there
    model._set("A4", "=GAMMA.DIST(0, 1, 1, TRUE)");
    model._set("A5", "=GAMMA.DIST(0, 0.5, 1, TRUE)");
    model.evaluate();

    assert_eq!(model._get_text("A1"), *"#NUM!");
    assert_eq!(model._get_text("A2"), *"#NUM!");
    assert_eq!(model._get_text("A3"), *"0");
    assert_eq!(model._get_text("A4"), *"0");
    assert_eq!(model._get_text("A5"), *"0");
}
