#![allow(clippy::unwrap_used)]

use crate::{
    cell::CellValue,
    model::{DefinedNameEntry, Model},
    test::util::new_empty_model,
};

#[test]
fn fn_arguments() {
    let mut model = new_empty_model();
    model._set("A1", "=PMT()");
    model._set("A2", "=PMT(1,1)");
    model._set("A3", "=PMT(1,1,1,1,1,1)");

    model._set("B1", "=FV()");
    model._set("B2", "=FV(1,1)");
    model._set("B3", "=FV(1,1,1,1,1,1)");

    model._set("C1", "=PV()");
    model._set("C2", "=PV(1,1)");
    model._set("C3", "=PV(1,1,1,1,1,1)");

    model._set("D1", "=NPER()");
    model._set("D2", "=NPER(1,1)");
    model._set("D3", "=NPER(1,1,1,1,1,1)");

    model._set("E1", "=RATE()");
    model._set("E2", "=RATE(1,1)");
    model._set("E3", "=RATE(1,1,1,1,1,1,1)");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"#ERROR!");
    assert_eq!(model._get_text("A2"), *"#ERROR!");
    assert_eq!(model._get_text("A3"), *"#ERROR!");

    assert_eq!(model._get_text("B1"), *"#ERROR!");
    assert_eq!(model._get_text("B2"), *"#ERROR!");
    assert_eq!(model._get_text("B3"), *"#ERROR!");

    assert_eq!(model._get_text("C1"), *"#ERROR!");
    assert_eq!(model._get_text("C2"), *"#ERROR!");
    assert_eq!(model._get_text("C3"), *"#ERROR!");

    assert_eq!(model._get_text("D1"), *"#ERROR!");
    assert_eq!(model._get_text("D2"), *"#ERROR!");
    assert_eq!(model._get_text("D3"), *"#ERROR!");

    assert_eq!(model._get_text("E1"), *"#ERROR!");
    assert_eq!(model._get_text("E2"), *"#ERROR!");
    assert_eq!(model._get_text("E3"), *"#ERROR!");
}

#[test]
fn fn_rate_guess() {
    let mut model = new_empty_model();
    // cash flows -100, 230, -132 have two rates: 10% and 20%
    model._set("A1", "=RATE(2,230,-100,-362,0,0.05)");
    model._set("A2", "=RATE(2,230,-100,-362,0,0.25)");
    // a zero guess (explicit, empty argument or empty cell) still converges
    model._set("A3", "=RATE(48,-200,8000,0,0,0)");
    model._set("A4", "=RATE(48,-200,8000,0,0,)");
    model._set("A5", "=RATE(48,-200,8000,0,0,Z1)");
    model._set("A6", "=RATE(12,-1000,10000,0,1,0)");
    model._set("A7", "=RATE(48,-200,8000,0,0,-1)");

    model.evaluate();

    // Values from Excel
    let expected = [
        ("A1", 0.09999999999201492),
        ("A2", 0.2000000000113404),
        ("A3", 0.007701472488195906),
        ("A4", 0.007701472488195906),
        ("A5", 0.007701472488195906),
        ("A6", 0.03503153036128806),
    ];
    for (cell, value) in expected {
        let result = model.get_cell_value_by_ref(&format!("Sheet1!{cell}"));
        assert!(
            matches!(result, Ok(CellValue::Number(v)) if (v - value).abs() < 1e-9),
            "{cell}: {result:?}"
        );
    }
    assert_eq!(model._get_text("A7"), *"#VALUE!");
}

#[test]
fn fn_impmt_ppmt_arguments() {
    let mut model = new_empty_model();
    model._set("A1", "=IPMT()");
    model._set("A2", "=IPMT(1,1,1)");
    model._set("A3", "=IPMT(1,1,1,1,1,1,1)");

    model._set("B1", "=PPMT()");
    model._set("B2", "=PPMT(1,1,1)");
    model._set("B3", "=PPMT(1,1,1,1,1,1,1)");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"#ERROR!");
    assert_eq!(model._get_text("A2"), *"#ERROR!");
    assert_eq!(model._get_text("A3"), *"#ERROR!");

    assert_eq!(model._get_text("B1"), *"#ERROR!");
    assert_eq!(model._get_text("B2"), *"#ERROR!");
    assert_eq!(model._get_text("B3"), *"#ERROR!");
}

#[test]
fn fn_irr_npv_arguments() {
    let mut model = new_empty_model();
    model._set("A1", "=NPV()");
    model._set("A2", "=NPV(1,1)");

    model._set("C1", "-2"); // v0
    model._set("C2", "5"); // v1
    model._set("B1", "=IRR()");
    model._set("B3", "=IRR(1, 2, 3, 4)");
    // r such that v0 + v1/(1+r) = 0
    // r = -v1/v0 - 1
    model._set("B4", "=IRR(C1:C2)");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"#ERROR!");
    assert_eq!(model._get_text("A2"), *"$0.50");

    assert_eq!(model._get_text("B1"), *"#ERROR!");
    assert_eq!(model._get_text("B3"), *"#ERROR!");
    // r = 5/2-1 = 1.5
    assert_eq!(model._get_text("B4"), *"150%");
}

#[test]
fn fn_npv_rate_minus_one() {
    // Every discount factor is 1/(1+rate)^i, so a rate of -1 divides by zero.
    // Excel returns #DIV/0! whatever the values are, but an error in the
    // values still comes first.
    let mut model = new_empty_model();
    model._set("B1", "1");
    model._set("B2", "2");
    model._set("B3", "3");
    model._set("B4", "text");
    model._set("B6", "=NA()");

    model._set("A1", "=NPV(-1,1)");
    model._set("A2", "=NPV(-1,0)");
    model._set("A3", "=NPV(-1,1,2)");
    model._set("A4", "=NPV(-1,B1:B3)");
    model._set("A5", "=NPV(-1,B4)");
    model._set("A6", "=NPV(-1,B5)");
    model._set("A7", "=ISERROR(NPV(-1,1))");
    model._set("A8", "=ERROR.TYPE(NPV(-1,1))");
    model._set("A9", "=NPV(-1,B6)");
    model._set("A10", "=NPV(-1,B1:B3,NA())");
    model._set("A11", "=NPV(-2,1,2)");
    model._set("A12", "=NPV(-1.5,1,2)");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"#DIV/0!");
    assert_eq!(model._get_text("A2"), *"#DIV/0!");
    assert_eq!(model._get_text("A3"), *"#DIV/0!");
    assert_eq!(model._get_text("A4"), *"#DIV/0!");
    assert_eq!(model._get_text("A5"), *"#DIV/0!");
    assert_eq!(model._get_text("A6"), *"#DIV/0!");
    assert_eq!(model._get_text("A7"), *"TRUE");
    assert_eq!(model._get_text("A8"), *"2");
    assert_eq!(model._get_text("A9"), *"#N/A");
    assert_eq!(model._get_text("A10"), *"#N/A");
    assert_eq!(model._get_text("A11"), *"$1.00");
    assert_eq!(model._get_text("A12"), *"$6.00");
}

#[test]
fn fn_npv_direct_boolean_keeps_its_period() {
    // A boolean typed as an argument is 1 or 0 and keeps its place in the
    // series. A boolean in a cell, a range, or INDIRECT is skipped and does
    // not take a period, so the next number moves forward.
    // Rate 1 discounts period i by 2^i: 1/2, 1/4, 1/8, ...
    let mut model = new_empty_model();
    model._set("B1", "TRUE");
    model._set("B2", "1");
    model._set("B3", "FALSE");
    model._set("B4", "=TRUE()");
    model._set("B5", "=NA()");
    model._set("B6", "1");
    model._set("B7", "TRUE");
    model._set("B8", "1");

    model._set("A1", "=NPV(1,TRUE(),1)");
    model._set("A2", "=NPV(1,TRUE,1)");
    model._set("A3", "=NPV(1,FALSE(),1)");
    model._set("A4", "=NPV(1,FALSE,1)");
    model._set("A5", "=NPV(1,1=1,1)");
    model._set("A6", "=NPV(1,1=0,1)");
    model._set("A7", "=NPV(1,B1)");
    model._set("A8", "=NPV(1,B3)");
    model._set("A9", "=NPV(1,B4)");
    model._set("A10", "=NPV(1,B1:B2)");
    model._set("A11", "=NPV(1,B6:B8)");
    model._set("A12", "=NPV(1,B1,1)");
    model._set("A13", "=NPV(1,1,B1)");
    model._set("A14", "=NPV(1,TRUE(),FALSE(),1)");
    model._set("A15", "=NPV(1,INDIRECT(\"B1\"))");
    model._set("A16", "=NPV(1,INDIRECT(\"B1:B2\"))");
    model._set("A17", "=NPV(1,TRUE())");
    model._set("A18", "=NPV(1,FALSE())");
    model._set("A19", "=NPV(1,TRUE(),NA())");
    model._set("A20", "=NPV(1,B5)");
    model._set("A21", "=NPV(1,4,TRUE(),8)");
    model._set("A22", "=NPV(1,B1:B2,1)");
    // A boolean that still points at a cell, whatever the route.
    model
        .new_defined_name(DefinedNameEntry::new("Flag", "Sheet1!$B$1"))
        .unwrap();
    model._set("A23", "=NPV(1,(B1),1)");
    model._set("A24", "=NPV(1,NOT(B1),1)");
    model._set("A25", "=NPV(1,Flag,1)");
    model._set("A26", "=NPV(1,INDEX(B1:B2,1),1)");
    model._set("A27", "=NPV(1,IF(TRUE,B1),1)");
    model._set("A28", "=NPV(1,CHOOSE(1,B1),1)");
    model._set("A29", "=NPV(1,OFFSET(B1,0,0),1)");
    model._set("A30", "=LET(x,B1,NPV(1,x,1))");
    model._set("A31", "=NPV(1,{TRUE,1})");
    model._set("A32", "=NPV(1,IF(TRUE,TRUE()),1)");
    model._set("A33", "=NPV(1,IF(FALSE,B1,1=1),1)");
    model._set("A34", "=NPV(1,IFS(TRUE,B1),1)");
    model._set("A35", "=NPV(1,SWITCH(1,1,B1),1)");

    model.evaluate();

    let npv = |model: &Model<'_>, cell: &str| {
        model
            .get_cell_value_by_ref(&format!("Sheet1!{cell}"))
            .unwrap()
    };
    assert_eq!(npv(&model, "A1"), CellValue::Number(0.75));
    assert_eq!(npv(&model, "A2"), CellValue::Number(0.75));
    assert_eq!(npv(&model, "A3"), CellValue::Number(0.25));
    assert_eq!(npv(&model, "A4"), CellValue::Number(0.25));
    assert_eq!(npv(&model, "A5"), CellValue::Number(0.75));
    assert_eq!(npv(&model, "A6"), CellValue::Number(0.25));
    assert_eq!(npv(&model, "A7"), CellValue::Number(0.0));
    assert_eq!(npv(&model, "A8"), CellValue::Number(0.0));
    assert_eq!(npv(&model, "A9"), CellValue::Number(0.0));
    // TRUE then 1 in a range: only the 1 is counted, at period 1.
    assert_eq!(npv(&model, "A10"), CellValue::Number(0.5));
    // 1, TRUE, 1 in a range: the boolean drops out, so 1/2 + 1/4.
    assert_eq!(npv(&model, "A11"), CellValue::Number(0.75));
    // A boolean cell reference does not take a period either.
    assert_eq!(npv(&model, "A12"), CellValue::Number(0.5));
    assert_eq!(npv(&model, "A13"), CellValue::Number(0.5));
    // FALSE is a zero cash flow and still occupies its period: 1/2 + 0/4 + 1/8.
    assert_eq!(npv(&model, "A14"), CellValue::Number(0.625));
    assert_eq!(npv(&model, "A15"), CellValue::Number(0.0));
    assert_eq!(npv(&model, "A16"), CellValue::Number(0.5));
    assert_eq!(npv(&model, "A17"), CellValue::Number(0.5));
    assert_eq!(npv(&model, "A18"), CellValue::Number(0.0));
    assert_eq!(model._get_text("A19"), *"#N/A");
    assert_eq!(model._get_text("A20"), *"#N/A");
    // 4/2 + 1/4 + 8/8.
    assert_eq!(npv(&model, "A21"), CellValue::Number(3.25));
    // Range TRUE, 1, then a direct 1: 1/2 + 1/4.
    assert_eq!(npv(&model, "A22"), CellValue::Number(0.75));
    // Parentheses, a name, LET, INDEX, IF, CHOOSE, OFFSET and IFS/SWITCH
    // still point at B1, so the boolean is skipped and the direct 1 is period 1.
    assert_eq!(npv(&model, "A23"), CellValue::Number(0.5));
    // NOT(B1) is a boolean the formula produced (FALSE), so it keeps period 1.
    assert_eq!(npv(&model, "A24"), CellValue::Number(0.25));
    assert_eq!(npv(&model, "A25"), CellValue::Number(0.5));
    assert_eq!(npv(&model, "A26"), CellValue::Number(0.5));
    assert_eq!(npv(&model, "A27"), CellValue::Number(0.5));
    assert_eq!(npv(&model, "A28"), CellValue::Number(0.5));
    assert_eq!(npv(&model, "A29"), CellValue::Number(0.5));
    assert_eq!(npv(&model, "A30"), CellValue::Number(0.5));
    // An array counts numbers only. TRUE takes no period, so this is NPV(1, 1).
    assert_eq!(npv(&model, "A31"), CellValue::Number(0.5));
    // IF that selects TRUE() produced the boolean itself: 1/2 + 1/4.
    assert_eq!(npv(&model, "A32"), CellValue::Number(0.75));
    assert_eq!(npv(&model, "A33"), CellValue::Number(0.75));
    assert_eq!(npv(&model, "A34"), CellValue::Number(0.5));
    assert_eq!(npv(&model, "A35"), CellValue::Number(0.5));
}

#[test]
fn fn_mirr() {
    let mut model = new_empty_model();
    model._set("A2", "-120000");
    model._set("A3", "39000");
    model._set("A4", "30000");
    model._set("A5", "21000");
    model._set("A6", "37000");
    model._set("A7", "46000");
    model._set("A8", "0.1");
    model._set("A9", "0.12");

    model._set("B1", "=MIRR(A2:A7, A8, A9)");
    model._set("B2", "=MIRR(A2:A5, A8, A9)");

    model.evaluate();
    assert_eq!(
        model.get_cell_value_by_ref("Sheet1!B1"),
        Ok(CellValue::Number(0.1260941303659051))
    );
    assert_eq!(model._get_text("B1"), "13%");
    assert_eq!(model._get_text("B2"), "-5%");
}

#[test]
fn fn_mirr_div_0() {
    // This test produces #DIV/0! in Excel (but it is incorrect)
    let mut model = new_empty_model();
    model._set("A2", "-30");
    model._set("A3", "-20");
    model._set("A4", "-10");
    model._set("A5", "5");
    model._set("A6", "5");
    model._set("A7", "5");
    model._set("A8", "-1");
    model._set("A9", "2");

    model._set("B1", "=MIRR(A2:A7, A8, A9)");

    model.evaluate();
    assert_eq!(
        model.get_cell_value_by_ref("Sheet1!B1"),
        Ok(CellValue::Number(-1.0))
    );
    assert_eq!(model._get_text("B1"), "-100%");
}

#[test]
fn fn_ispmt() {
    let mut model = new_empty_model();
    model._set("A1", "1"); // rate
    model._set("A2", "2"); // per
    model._set("A3", "5"); // nper
    model._set("A4", "4"); // pv

    model._set("B1", "=ISPMT(A1, A2, A3, A4)");
    model._set("B2", "=ISPMT(A1, A2, A3, A4, 1)");
    model._set("B3", "=ISPMT(A1, A2, A3)");

    model.evaluate();

    assert_eq!(model._get_text("B1"), "-2.4");
    assert_eq!(model._get_text("B2"), *"#ERROR!");
    assert_eq!(model._get_text("B3"), *"#ERROR!");
}

#[test]
fn fn_rri() {
    let mut model = new_empty_model();
    model._set("A1", "1"); // nper
    model._set("A2", "2"); // pv
    model._set("A3", "3"); // fv

    model._set("B1", "=RRI(A1, A2, A3)");
    model._set("B2", "=RRI(A1, A2)");
    model._set("B3", "=RRI(A1, A2, A3, 1)");

    model.evaluate();

    assert_eq!(model._get_text("B1"), "0.5");
    assert_eq!(model._get_text("B2"), *"#ERROR!");
    assert_eq!(model._get_text("B3"), *"#ERROR!");
}

#[test]
fn fn_sln() {
    let mut model = new_empty_model();
    model._set("A1", "1"); // cost
    model._set("A2", "2"); // salvage
    model._set("A3", "3"); // life

    model._set("B1", "=SLN(A1, A2, A3)");
    model._set("B2", "=SLN(A1, A2)");
    model._set("B3", "=SLN(A1, A2, A3, 1)");

    model.evaluate();

    assert_eq!(
        model.get_cell_value_by_ref("Sheet1!B1"),
        Ok(CellValue::Number(-1.0 / 3.0))
    );
    assert_eq!(model._get_text("B1"), "-$0.33");
    assert_eq!(model._get_text("B2"), *"#ERROR!");
    assert_eq!(model._get_text("B3"), *"#ERROR!");
}

#[test]
fn fn_syd() {
    let mut model = new_empty_model();
    model._set("A1", "100"); // cost
    model._set("A2", "5"); // salvage
    model._set("A3", "20"); // life
    model._set("A4", "10"); // periods

    model._set("B1", "=SYD(A1, A2, A3, A4)");
    model._set("B2", "=SYD(A1, A2, A3)");
    model._set("B3", "=SYD(A1, A2, A3, A4, 1)");

    model.evaluate();

    assert_eq!(
        model.get_cell_value_by_ref("Sheet1!B1"),
        Ok(CellValue::Number(4.976190476190476))
    );
    assert_eq!(model._get_text("B1"), "$4.98");
    assert_eq!(model._get_text("B2"), *"#ERROR!");
    assert_eq!(model._get_text("B3"), *"#ERROR!");
}

#[test]
fn fn_effect() {
    let mut model = new_empty_model();
    model._set("A1", "2"); // rate
    model._set("A2", "1"); // periods

    model._set("B1", "=EFFECT(A1, A2)");
    model._set("B2", "=EFFECT(A1)");
    model._set("B3", "=EFFECT(A1, A2, A3)");

    model.evaluate();

    assert_eq!(model._get_text("B1"), "2");
    assert_eq!(model._get_text("B2"), *"#ERROR!");
    assert_eq!(model._get_text("B3"), *"#ERROR!");
}

#[test]
fn fn_nominal() {
    let mut model = new_empty_model();
    model._set("A1", "2"); // rate
    model._set("A2", "1"); // periods

    model._set("B1", "=NOMINAL(A1, A2)");
    model._set("B2", "=NOMINAL(A1)");
    model._set("B3", "=NOMINAL(A1, A2, A3)");

    model.evaluate();

    assert_eq!(model._get_text("B1"), "2");
    assert_eq!(model._get_text("B2"), *"#ERROR!");
    assert_eq!(model._get_text("B3"), *"#ERROR!");
}

#[test]
fn fn_db() {
    let mut model = new_empty_model();
    model._set("A2", "$1,000,000"); // cost
    model._set("A3", "$100,000"); // salvage
    model._set("A4", "6"); // life

    model._set("B1", "=DB(A2,A3,A4,1,7)");
    model._set("B2", "=DB(A2,A3,A4,2,7)");
    model._set("B3", "=DB(A2,A3,A4,3,7)");
    model._set("B4", "=DB(A2,A3,A4,4,7)");
    model._set("B5", "=DB(A2,A3,A4,5,7)");
    model._set("B6", "=DB(A2,A3,A4,6,7)");
    model._set("B7", "=DB(A2,A3,A4,7,7)");

    model._set("C1", "=DB(A2,A3,A4,7,7,1)");
    model._set("C2", "=DB(A2,A3,A4)");

    model.evaluate();

    assert_eq!(model._get_text("B1"), "$186,083.33");
    assert_eq!(model._get_text("B2"), "$259,639.42");
    assert_eq!(model._get_text("B3"), "$176,814.44");
    assert_eq!(model._get_text("B4"), "$120,410.64");
    assert_eq!(model._get_text("B5"), "$81,999.64");
    assert_eq!(model._get_text("B6"), "$55,841.76");
    assert_eq!(model._get_text("B7"), "$15,845.10");

    assert_eq!(model._get_text("C1"), *"#ERROR!");
    assert_eq!(model._get_text("C2"), *"#ERROR!");
}

#[test]
fn fn_ddb() {
    let mut model = new_empty_model();
    model._set("A2", "$2,400"); // cost
    model._set("A3", "$300"); // salvage
    model._set("A4", "10"); // life

    model._set("B1", "=DDB(A2,A3,A4*365,1)");
    model._set("B2", "=DDB(A2,A3,A4*12,1,2)");
    model._set("B3", "=DDB(A2,A3,A4,1,2)");
    model._set("B4", "=DDB(A2,A3,A4,2,1.5)");
    model._set("B5", "=DDB(A2,A3,A4,10)");

    model._set("C1", "=DB(A2,A3,A4,7,7,1)");
    model._set("C2", "=DB(A2,A3,A4)");

    model.evaluate();

    assert_eq!(model._get_text("B1"), "$1.32");
    assert_eq!(model._get_text("B2"), "$40.00");
    assert_eq!(model._get_text("B3"), "$480.00");
    assert_eq!(model._get_text("B4"), "$306.00");
    assert_eq!(model._get_text("B5"), "$22.12");

    assert_eq!(model._get_text("C1"), *"#ERROR!");
    assert_eq!(model._get_text("C2"), *"#ERROR!");
}

#[test]
fn fn_tbilleq() {
    let mut model = new_empty_model();
    model._set("A2", "=DATE(2008, 3, 31)"); // settlement date
    model._set("A3", "=DATE(2008, 6, 1)"); // maturity date
    model._set("A4", "9.14%");

    model._set("B1", "=TBILLEQ(A2,A3,A4)");

    model._set("C1", "=TBILLEQ(A2,A3)");
    model._set("C2", "=TBILLEQ(A2,A3,A4,1)");

    model.evaluate();

    assert_eq!(model._get_text("B1"), "9.42%");

    assert_eq!(model._get_text("C1"), *"#ERROR!");
    assert_eq!(model._get_text("C2"), *"#ERROR!");
}

#[test]
fn fn_tbillprice() {
    let mut model = new_empty_model();
    model._set("A2", "=DATE(2008, 3, 31)"); // settlement date
    model._set("A3", "=DATE(2008, 6, 1)"); // maturity date
    model._set("A4", "9.0%");

    model._set("B1", "=TBILLPRICE(A2,A3,A4)");

    model._set("C1", "=TBILLPRICE(A2,A3)");
    model._set("C2", "=TBILLPRICE(A2,A3,A4,1)");

    model.evaluate();

    assert_eq!(model._get_text("B1"), "$98.45");

    assert_eq!(model._get_text("C1"), *"#ERROR!");
    assert_eq!(model._get_text("C2"), *"#ERROR!");
}

#[test]
fn fn_tbillyield() {
    let mut model = new_empty_model();
    model._set("A2", "=DATE(2008, 3, 31)"); // settlement date
    model._set("A3", "=DATE(2008, 6, 1)"); // maturity date
    model._set("A4", "$98.45");

    model._set("B1", "=TBILLYIELD(A2,A3,A4)");

    model._set("C1", "=TBILLYIELD(A2,A3)");
    model._set("C2", "=TBILLYIELD(A2,A3,A4,1)");

    model.evaluate();

    assert_eq!(model._get_text("B1"), "9.14%");

    assert_eq!(model._get_text("C1"), *"#ERROR!");
    assert_eq!(model._get_text("C2"), *"#ERROR!");
}

#[test]
fn fn_dollarde() {
    let mut model = new_empty_model();
    model._set("A1", "=DOLLARDE(1.02, 16)");
    model._set("A2", "=DOLLARDE(1.1, 32)");

    model._set("C1", "=DOLLARDE(1.1)");
    model._set("C2", "=DOLLARDE(1.1, 32, 1)");

    model.evaluate();

    assert_eq!(model._get_text("A1"), "1.125");
    assert_eq!(model._get_text("A2"), "1.3125");

    assert_eq!(model._get_text("C1"), *"#ERROR!");
    assert_eq!(model._get_text("C2"), *"#ERROR!");
}

#[test]
fn fn_dollarfr() {
    let mut model = new_empty_model();
    model._set("A1", "=DOLLARFR(1.125,16)");
    model._set("A2", "=DOLLARFR(1.125,32)");

    model._set("C1", "=DOLLARFR(1.1)");
    model._set("C2", "=DOLLARFR(1.1, 32, 1)");

    model.evaluate();

    assert_eq!(model._get_text("A1"), "1.02");
    assert_eq!(model._get_text("A2"), "1.04");

    assert_eq!(model._get_text("C1"), *"#ERROR!");
    assert_eq!(model._get_text("C2"), *"#ERROR!");
}

#[test]
fn fn_cumipmt() {
    let mut model = new_empty_model();
    model._set("A2", "9%"); // annual interest rate
    model._set("A3", "30"); // years of the load
    model._set("A4", "$125,000"); // present value

    model._set("B1", "=CUMIPMT(A2/12,A3*12,A4,13,24,0)");
    model._set("B2", "=CUMIPMT(A2/12,A3*12,A4,1,1,0)");

    model._set("C1", "=CUMIPMT(A2/12,A3*12,A4,1,1,0,1)");
    model._set("C2", "=CUMIPMT(A2/12,A3*12,A4,1,1)");

    model.evaluate();

    assert_eq!(model._get_text("B1"), "-$11,135.23");
    assert_eq!(model._get_text("B2"), "-$937.50");

    assert_eq!(model._get_text("C1"), *"#ERROR!");
    assert_eq!(model._get_text("C2"), *"#ERROR!");
}

#[test]
fn fn_cumprinc() {
    let mut model = new_empty_model();
    model._set("A2", "9%"); // annual interest rate
    model._set("A3", "30"); // years of the load
    model._set("A4", "$125,000"); // present value

    model._set("B1", "=CUMPRINC(A2/12,A3*12,A4,13,24,0)");
    model._set("B2", "=CUMPRINC(A2/12,A3*12,A4,1,1,0)");

    model._set("C1", "=CUMPRINC(A2/12,A3*12,A4,1,1,0,1)");
    model._set("C2", "=CUMPRINC(A2/12,A3*12,A4,1,1)");

    model.evaluate();

    assert_eq!(model._get_text("B1"), "-$934.11");
    assert_eq!(model._get_text("B2"), "-$68.28");

    assert_eq!(model._get_text("C1"), *"#ERROR!");
    assert_eq!(model._get_text("C2"), *"#ERROR!");
}

#[test]
fn fn_db_misc() {
    let mut model = new_empty_model();

    model._set("B1", "=DB(0,10,1,2,2)");

    model.evaluate();

    assert_eq!(model._get_text("B1"), "$0.00");
}

// ── whole-column range and a spill beyond the used area ─────────────────────

// A whole-column range is clipped to the sheet's used area before it is
// walked. Inside an anchor, the column may be spilled on demand during the
// walk, past the bound the walk was clipped to. The skipped part is on
// record, so the spill restarts the pass and the second run sees it all.
#[test]
fn fn_npv_whole_column_sees_a_spill_beyond_the_used_area() {
    let mut model = new_empty_model();
    model._set("A1", "=SEQUENCE(1,1,NPV(0.1,D:D))");
    model._set("C1", "=SEQUENCE(3,1,10)");
    model._set("D1", "=SEQUENCE(5)");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "10.652588311");
    assert_eq!(model.evaluation.restarts_in_last_evaluation, 1);

    model.evaluate();
    assert_eq!(model._get_text("A1"), "10.652588311");
    assert_eq!(model.evaluation.restarts_in_last_evaluation, 0);
}

#[test]
fn fn_xnpv_wrong_number_of_arguments() {
    let mut model = new_empty_model();
    model._set("B1", "1");
    model._set("B2", "2");
    model._set("A1", "=XNPV(0.1)");
    model._set("A2", "=XNPV(0.1,B1:B2)");
    model._set("A3", "=XNPV(1,1)");
    model._set("A4", "=XNPV(0.1,B1:B2,B1:B2,1)");
    model.evaluate();
    assert_eq!(model._get_text("A1"), *"#ERROR!");
    assert_eq!(model._get_text("A2"), *"#ERROR!");
    assert_eq!(model._get_text("A3"), *"#ERROR!");
    assert_eq!(model._get_text("A4"), *"#ERROR!");
}
