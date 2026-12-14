#![allow(clippy::unwrap_used)]

use crate::{cell::CellValue, test::util::new_empty_model};

// For a rate close to zero, 1 + rate drops most of the rate's digits and
// (1 + rate)^nper - 1 cancels. The expected values are exact (mpmath at
// 50 digits) for the binary64 inputs.
#[test]
fn tvm_functions_keep_their_digits_for_a_rate_close_to_zero() {
    let mut model = new_empty_model();
    model._set("A1", "=PMT(1E-15,360,100000)");
    model._set("A2", "=PMT(1E-15,360,100000,0,1)");
    model._set("A3", "=PMT(1E-10,12,1000)");
    model._set("A4", "=FV(1E-15,360,-100)");
    model._set("A5", "=FV(1E-12,120,-1)");
    model._set("A6", "=FV(1E-13,360,-100,0,1)");
    model._set("A7", "=PV(1E-9,360,-1000)");
    model._set("A8", "=PV(1E-12,360,-1000,0,1)");
    // ordinary rates are unchanged
    model._set("A9", "=PMT(0.05/12,360,200000)");
    model._set("A10", "=FV(0.06/12,120,-100)");

    model.evaluate();

    let expected = [
        ("A1", -277.777_777_777_827_9),
        ("A2", -277.777_777_777_827_6),
        ("A3", -83.333_333_387_5),
        ("A4", 36_000.000_000_006_46),
        ("A5", 120.000_000_007_14),
        ("A6", 36_000.000_000_649_8),
        ("A7", 359_999.935_020_007_8),
        ("A8", 359_999.999_935_38),
        ("A9", -1_073.643_246_024_278),
        ("A10", 16_387.934_680_646_265),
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
