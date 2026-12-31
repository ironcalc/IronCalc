#![allow(clippy::unwrap_used)]

use crate::test::util::new_empty_model;

#[test]
fn arguments() {
    // Day 9 Dec 2025 = serial number 46000, Tuesday, week 50
    let mut model = new_empty_model();
    model._set("A1", "=WORKDAY()");
    model._set("A2", "=WORKDAY(46000)");
    model._set("A3", "=WORKDAY(46000, 5)");
    model._set("A4", "=WORKDAY(46000, 5, 46001)");
    model._set("A5", "=WORKDAY(46000, 5, 46001, 2)");

    model._set("B1", "=WORKDAY.INTL()");
    model._set("B2", "=WORKDAY.INTL(46000)");
    model._set("B3", "=WORKDAY.INTL(46000, 5)");
    model._set("B4", "=WORKDAY.INTL(46000, 5, 11)");
    model._set("B5", "=WORKDAY.INTL(46000, 5, 11, 46001)");
    model._set("B6", "=WORKDAY.INTL(46000, 5, 11, 46001, 2)");
    model.evaluate();

    assert_eq!(model._get_text("A1"), *"#ERROR!");
    assert_eq!(model._get_text("A2"), *"#ERROR!");
    assert_eq!(model._get_text("A3"), *"46007");
    assert_eq!(model._get_text("A4"), *"46008");
    assert_eq!(model._get_text("A5"), *"#ERROR!");

    assert_eq!(model._get_text("B1"), *"#ERROR!");
    assert_eq!(model._get_text("B2"), *"#ERROR!");
    assert_eq!(model._get_text("B3"), *"46007");
    assert_eq!(model._get_text("B4"), *"46006");
    assert_eq!(model._get_text("B5"), *"46007");
    assert_eq!(model._get_text("B6"), *"#ERROR!");
}

#[test]
fn workday_intl_empty_weekend_argument() {
    let mut model = new_empty_model();
    model._set("A1", "=WORKDAY.INTL(DATE(2025,1,10),10,B1)");
    model._set("A2", "=WORKDAY.INTL(DATE(2025,1,10),10,)");
    model._set("A3", "=WORKDAY.INTL(DATE(2025,1,10),10)");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"#NUM!");
    assert_eq!(model._get_text("A2"), *"45681");
    assert_eq!(model._get_text("A3"), *"45681");
}

#[test]
fn workday_ignores_empty_holiday_cell() {
    let mut model = new_empty_model();
    model._set("A1", "=WORKDAY(DATE(2025,1,10),10,B1)");
    model._set("A2", "=WORKDAY.INTL(DATE(2025,1,10),10,1,B1)");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"45681");
    assert_eq!(model._get_text("A2"), *"45681");
}

#[test]
fn workday_ignores_empty_holiday_in_array() {
    let mut model = new_empty_model();
    model._set("B1", "45672");
    model._set("B3", "45673");
    model._set("A1", "=WORKDAY(DATE(2025,1,10),10,TOCOL(B1:B3))");
    model._set("A2", "=WORKDAY.INTL(DATE(2025,1,10),10,1,TOCOL(B1:B3))");
    model._set("A3", "=WORKDAY(DATE(2025,1,10),10,B1:B3)");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"45685");
    assert_eq!(model._get_text("A2"), *"45685");
    assert_eq!(model._get_text("A3"), *"45685");
}

#[test]
fn workday_whole_column_of_holidays() {
    let mut model = new_empty_model();
    model._set("B2", "45671");
    model._set("B3", "45672");
    model._set("B4", "45673");
    model._set("C2", "=WORKDAY(DATE(2025,1,10),10,B:B)");
    model._set("D2", "=WORKDAY.INTL(DATE(2025,1,10),10,,B:B)");
    model.evaluate();

    assert_eq!(model._get_text("C2"), "45686");
    assert_eq!(model._get_text("D2"), "45686");
}
