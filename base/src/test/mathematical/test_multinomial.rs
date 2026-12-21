#![allow(clippy::unwrap_used)]

use crate::test::util::new_empty_model;

#[test]
fn test_multinomial_basic() {
    let mut model = new_empty_model();
    // MULTINOMIAL(2,3,4) = 9! / (2! * 3! * 4!) = 362880 / (2 * 6 * 24) = 362880 / 288 = 1260
    model._set("A1", "=MULTINOMIAL(2,3,4)");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "1260");
}

#[test]
fn test_multinomial_single() {
    let mut model = new_empty_model();
    // MULTINOMIAL(5) = 5!/5! = 1
    model._set("A1", "=MULTINOMIAL(5)");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "1");
}

#[test]
fn test_multinomial_zeros() {
    let mut model = new_empty_model();
    // MULTINOMIAL(0,0,1) = 1!/1! = 1
    model._set("A1", "=MULTINOMIAL(0,0,1)");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "1");
}

#[test]
fn test_multinomial_range() {
    let mut model = new_empty_model();
    model._set("A1", "2");
    model._set("A2", "3");
    model._set("A3", "4");
    model._set("B1", "=MULTINOMIAL(A1:A3)");
    model.evaluate();
    assert_eq!(model._get_text("B1"), "1260");
}

#[test]
fn test_multinomial_negative_error() {
    let mut model = new_empty_model();
    model._set("A1", "=MULTINOMIAL(2,-1)");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "#NUM!");
}

#[test]
fn test_multinomial_two_two() {
    let mut model = new_empty_model();
    // MULTINOMIAL(2,2) = 4! / (2! * 2!) = 24 / 4 = 6
    model._set("A1", "=MULTINOMIAL(2,2)");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "6");
}

#[test]
fn test_multinomial_overflow_num_error() {
    // Inputs large enough that (sum)! overflows f64 → must return #NUM!, not Inf.
    let mut model = new_empty_model();
    model._set("A1", "=MULTINOMIAL(100000,100000)");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "#NUM!");
}

#[test]
fn test_multinomial_exact() {
    let mut model = new_empty_model();
    // 30! / (10! 10! 10!)
    model._set("A1", "=MULTINOMIAL(10,10,10)=5550996791340");
    model._set("A2", "=MULTINOMIAL(2.9,3.9,4.9)");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "TRUE");
    assert_eq!(model._get_text("A2"), "1260");
}

// These used to loop once per unit of each argument
#[test]
fn test_multinomial_huge_arguments() {
    let mut model = new_empty_model();
    model._set("A1", "=MULTINOMIAL(1E+15)");
    model._set("A2", "=MULTINOMIAL(1E+15,1)");
    model._set("A3", "=MULTINOMIAL(1E+15,1E+15)");
    model._set("A4", "=MULTINOMIAL(1E+300,1E+300)");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "1");
    assert_eq!(model._get_text("A2"), "1E+15");
    assert_eq!(model._get_text("A3"), "#NUM!");
    assert_eq!(model._get_text("A4"), "#NUM!");
}
