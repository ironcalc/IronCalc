#![allow(clippy::unwrap_used)]

use crate::{cell::CellValue, test::util::new_empty_model};

// For a rate close to zero, 1 + rate drops most of the rate's digits and
// (1 + rate)^nper - 1 cancels. Excel keeps PMT's digits (the expected values
// are exact, mpmath at 50 digits, and match Excel); FV and PV are left as
// Excel computes them, see PMT_issue_1933.xlsx.
#[test]
fn pmt_keeps_its_digits_for_a_rate_close_to_zero() {
    let mut model = new_empty_model();
    model._set("A1", "=PMT(1E-15,360,100000)");
    model._set("A2", "=PMT(1E-15,360,100000,0,1)");
    model._set("A3", "=PMT(1E-10,12,1000)");
    // ordinary and high rates are unchanged
    model._set("A4", "=PMT(0.05/12,360,200000)");
    model._set("A5", "=PMT(7,36,8000,0,1)");

    model.evaluate();

    let expected = [
        ("A1", -277.777_777_777_827_9),
        ("A2", -277.777_777_777_827_6),
        ("A3", -83.333_333_387_5),
        ("A4", -1_073.643_246_024_278),
        ("A5", -7_000.0),
    ];
    for (cell, value) in expected {
        let result = model.get_cell_value_by_ref(&format!("Sheet1!{cell}"));
        assert!(
            matches!(result, Ok(CellValue::Number(v)) if ((v - value) / value).abs() < 1e-12),
            "{cell}: {result:?}, expected {value}"
        );
    }
}

#[test]
fn tvm_functions_with_a_zero_period_count() {
    let mut model = new_empty_model();
    model._set("A1", "=PMT(0.1,0,100)");
    model._set("A2", "=FV(0.1,0,10,100)");
    model._set("A3", "=PV(0.1,0,10,100)");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"#NUM!");
    for cell in ["A2", "A3"] {
        let result = model.get_cell_value_by_ref(&format!("Sheet1!{cell}"));
        assert!(
            matches!(result, Ok(CellValue::Number(v)) if v == -100.0),
            "{cell}: {result:?}"
        );
    }
}
