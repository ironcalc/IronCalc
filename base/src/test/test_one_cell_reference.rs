#![allow(clippy::unwrap_used)]

//! An argument that is read as one value takes the value of the cell that
//! INDIRECT or OFFSET refer to. The values are the ones Excel gives.

use crate::test::util::new_empty_model;

fn check(cases: &[(&str, &str)]) {
    let mut model = new_empty_model();
    for (cell, value) in [
        ("A1", "TRUE"),
        ("A2", "1"),
        ("A3", "b"),
        ("A4", "=NA()"),
        ("A5", "2"),
        ("A6", "'3"),
        ("B1", "a"),
        ("B2", "b"),
        ("B3", "c"),
        ("C1", "7"),
        ("C2", "8"),
        ("C3", "9"),
    ] {
        model._set(cell, value);
    }
    for (row, (formula, _)) in cases.iter().enumerate() {
        model._set(&format!("H{}", row + 1), formula);
    }
    model.evaluate();
    for (row, (formula, expected)) in cases.iter().enumerate() {
        let value = model._get_text(&format!("H{}", row + 1));
        assert_eq!(&value, expected, "{formula}");
    }
}

#[test]
fn switch_and_choose() {
    check(&[
        (r#"=SWITCH(INDIRECT("A2"),1,"one","other")"#, "one"),
        (r#"=SWITCH(1,INDIRECT("A2"),"one","other")"#, "one"),
        (r#"=SUM(CHOOSE(INDIRECT("A2"),C1:C3,1))"#, "24"),
        ("=SUM(CHOOSE(OFFSET(A2,0,0),C1:C3,1))", "24"),
        (r#"=CEILING.PRECISE(4.3,CHOOSE(INDIRECT("A2"),,2))"#, "5"),
        ("=CEILING.PRECISE(4.3,CHOOSE({1},,2))", "0"),
    ]);
}

#[test]
fn an_empty_cell_is_zero_in_switch() {
    check(&[
        (
            r#"=SWITCH(INDIRECT("Z9"),"","empty",0,"zero","other")"#,
            "zero",
        ),
        (r#"=SWITCH(Z9,"","empty",0,"zero","other")"#, "zero"),
        (r#"=SWITCH(Z9,FALSE,"hit","miss")"#, "miss"),
        (r#"=SWITCH(,0,"hit","miss")"#, "hit"),
        (r#"=SWITCH(0,INDIRECT("Z9"),"hit","miss")"#, "hit"),
        (r#"=SWITCH("",Z9,"hit","miss")"#, "miss"),
        (r#"=SWITCH(FALSE,Z9,"hit","miss")"#, "miss"),
        (r#"=SWITCH(Z9,Z8,"hit","miss")"#, "hit"),
        (r#"=SWITCH(Z9&"","","empty","other")"#, "empty"),
    ]);
}

#[test]
fn lookup_value_and_criteria() {
    check(&[
        (r#"=VLOOKUP(INDIRECT("A3"),B1:C3,2,FALSE)"#, "8"),
        (r#"=HLOOKUP(INDIRECT("A3"),B2:C3,2,FALSE)"#, "c"),
        (r#"=MATCH(INDIRECT("A3"),B1:B3,0)"#, "2"),
        ("=MATCH(OFFSET(A3,0,0),B1:B3,0)", "2"),
        (r#"=XMATCH(INDIRECT("A3"),B1:B3)"#, "2"),
        (r#"=XLOOKUP(INDIRECT("A3"),B1:B3,C1:C3)"#, "8"),
        (r#"=LOOKUP(INDIRECT("A3"),B1:B3,C1:C3)"#, "8"),
        (r#"=COUNTIF(B1:B3,INDIRECT("A3"))"#, "1"),
        (r#"=COUNTIFS(B1:B3,INDIRECT("A3"))"#, "1"),
        (r#"=COUNTIF(C1:C3,">"&INDIRECT("C1"))"#, "2"),
        (r#"=SUMIFS(C1:C3,C1:C3,">="&OFFSET(C2,0,0))"#, "17"),
        (r#"=MATCH(INDIRECT("C2")*1,C1:C3,0)"#, "2"),
        (r#"=VLOOKUP(INDIRECT("A3")&"",B1:C3,2,FALSE)"#, "8"),
        (r#"=SUMIF(B1:B3,INDIRECT("A3"),C1:C3)"#, "8"),
        (r#"=SUMIFS(C1:C3,B1:B3,INDIRECT("A3"))"#, "8"),
        (r#"=MAXIFS(C1:C3,B1:B3,INDIRECT("A3"))"#, "8"),
    ]);
}

#[test]
fn other_functions() {
    check(&[
        (r#"=TYPE(INDIRECT("A2"))"#, "1"),
        (r#"=TYPE(INDIRECT("A2:A3"))"#, "64"),
        ("=TYPE({1})", "64"),
        (r#"=ERROR.TYPE(INDIRECT("A4"))"#, "7"),
        (r#"=N(INDIRECT("A2"))"#, "1"),
        (r#"=T(INDIRECT("A3"))"#, "b"),
        (r#"=VALUE(INDIRECT("A6"))"#, "3"),
        (r#"=WORKDAY.INTL(44000,2,INDIRECT("A2"))"#, "44004"),
        (r#"=NETWORKDAYS.INTL(44000,44020,INDIRECT("A5"))"#, "15"),
        (r#"=MROUND(5,INDIRECT("A1"))"#, "#VALUE!"),
        (r#"=BETA.DIST(0.4,2,5,INDIRECT("A1"))"#, "0.76672"),
        (r#"=SUM(EXPAND(C1:C3,5,1,INDIRECT("A5")))"#, "28"),
    ]);
}

#[test]
fn left_out_value_of_ifs_and_switch_is_zero() {
    check(&[
        ("=CEILING.PRECISE(4.3,IFS(TRUE,))", "0"),
        ("=CEILING.PRECISE(4.3,SWITCH(1,1,))", "0"),
        ("=CEILING.PRECISE(4.3,SWITCH(2,1,1,))", "0"),
        ("=COUNT(IFS(TRUE,))", "1"),
        ("=COUNT(SWITCH(1,1,))", "1"),
        ("=COUNT(IFS(TRUE,Z9))", "0"),
        // with IF and CHOOSE it stays left out
        ("=CEILING.PRECISE(4.3,IF(TRUE,))", "5"),
        ("=CEILING.PRECISE(4.3,CHOOSE(1,,2))", "5"),
    ]);
}

#[test]
fn array_arguments_of_one_cell_stay_arrays() {
    check(&[
        (r#"=LOOKUP(2,1/(B1:B1="a"),C1:C1)"#, "7"),
        ("=XMATCH(TRUE,C1:C1>5)", "1"),
        ("=INDEX(C1:C1*2,1)", "14"),
        ("=SUMXMY2(C1:C1*1,A2:A2*1)", "36"),
    ]);
}
