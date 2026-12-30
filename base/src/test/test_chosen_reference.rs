#![allow(clippy::unwrap_used)]

//! IF, IFS and SWITCH give the reference itself when what they choose is one.
//! The values are the ones Excel gives.

use crate::test::util::new_empty_model;

fn check(cases: &[(&str, &str)]) {
    let mut model = new_empty_model();
    model.new_sheet();
    for (cell, value) in [
        ("A1", "TRUE"),
        ("A2", "4.3"),
        ("A3", "b"),
        ("A4", "'3"),
        ("A5", "=NA()"),
        ("B1", "7"),
        ("B2", "8"),
        ("B3", "9"),
        ("Sheet2!B1", "1"),
        ("Sheet2!B2", "2"),
        ("Sheet2!B3", "4"),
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
fn text_and_booleans_in_the_chosen_cell_are_skipped() {
    check(&[
        ("=SUM(IF(TRUE,A3),A2)", "4.3"),
        ("=SUM(IF(TRUE,A1),A2)", "4.3"),
        ("=SUM(IF(TRUE,A4),A2)", "4.3"),
        ("=SUM(IFS(TRUE,A3),A2)", "4.3"),
        ("=SUM(SWITCH(1,1,A3),A2)", "4.3"),
        ("=SUM(IF(FALSE,1,A3),A2)", "4.3"),
        (r#"=SUM(IF(INDIRECT("A1"),A3),A2)"#, "4.3"),
        ("=PRODUCT(IF(TRUE,A3),4)", "4"),
        ("=AVERAGE(IF(TRUE,A3),4)", "4"),
        ("=MEDIAN(IF(TRUE,A3),4)", "4"),
        ("=COUNT(IF(TRUE,A4))", "0"),
        ("=COUNT(IF(TRUE,IF(TRUE,A4)))", "0"),
        ("=MAX(IF(TRUE,A1),-1)", "-1"),
        ("=LET(a,IF(TRUE,A4),COUNT(a))", "0"),
        // MAXA and MINA count text in a cell as 0
        ("=MAXA(IF(TRUE,A3),-9)", "0"),
        (r#"=MAXA(IF(INDIRECT("A1"),A4),-9)"#, "0"),
        (r#"=MINA(IF(INDIRECT("A1"),A4),99)"#, "0"),
        ("=MAXA(IF(TRUE,A1),-9)", "1"),
        ("=MAXA(A3,-9)", "0"),
        (r#"=MAXA("3",-9)"#, "3"),
        // an error is still an error
        ("=SUM(IF(TRUE,A5),A2)", "#N/A"),
        // and a value that isn't in a cell is converted as before
        (r#"=SUM(IF(TRUE,"3"),A2)"#, "7.3"),
        ("=SUM(IF(TRUE,TRUE),A2)", "5.3"),
        (r#"=SUM(IF(TRUE,"b"),A2)"#, "#VALUE!"),
        // IFERROR gives a value, not the reference
        ("=SUM(IFERROR(A3,0),A2)", "#VALUE!"),
    ]);
}

#[test]
fn functions_that_need_a_reference_take_it() {
    check(&[
        ("=ISREF(IF(TRUE,B1))", "TRUE"),
        ("=ISREF(IF(FALSE,1,B1))", "TRUE"),
        ("=ISREF(IFS(TRUE,B1))", "TRUE"),
        ("=ISREF(SWITCH(2,1,1,B1))", "TRUE"),
        ("=ISREF(CHOOSE(1,B1))", "TRUE"),
        ("=ISREF(IF(TRUE,1,B1))", "FALSE"),
        ("=ISREF(IFERROR(B1,1))", "FALSE"),
        // what an array chooses is an array
        ("=ISREF(IF({TRUE},B1))", "FALSE"),
        ("=ISREF(IFS({TRUE},B1))", "FALSE"),
        ("=ISREF(IFS({TRUE},B1:B3))", "FALSE"),
        ("=ISREF(SWITCH({1},1,B1))", "FALSE"),
        ("=ISREF(SWITCH(1,{1},B1))", "FALSE"),
        ("=SUM(IFS({TRUE},A3),A2)", "4.3"),
        ("=SUM(SWITCH({1},1,A3),A2)", "4.3"),
        ("=ROW(IF(TRUE,B3))", "3"),
        ("=COLUMN(SWITCH(1,1,B3))", "2"),
        ("=SUM(IF(TRUE,B1):B3)", "24"),
        ("=SUM(OFFSET(IF(TRUE,B1),1,0))", "8"),
        (r#"=COUNTIF(IF(TRUE,B1),">6")"#, "1"),
        ("=FORMULATEXT(IF(TRUE,A5))", "=NA()"),
        ("=ISFORMULA(IF(TRUE,A5))", "TRUE"),
    ]);
}

#[test]
fn a_range_has_its_corners_in_any_order() {
    check(&[
        ("=SUM(IF(TRUE,B3):B1)", "24"),
        ("=SUM(B3:IF(TRUE,B1))", "24"),
        ("=ROWS(IF(TRUE,B3):B1)", "3"),
        ("=SUM(IF(TRUE,A2):B3)", "21.3"),
        ("=SUM(IF(TRUE,B1:B2):B3)", "24"),
        ("=SUM(INDEX(B1:B3,3):B1)", "24"),
        ("=SUM(OFFSET(B3,0,0):B1)", "24"),
        (r#"=SUM(INDIRECT("B3"):B1)"#, "24"),
    ]);
}

#[test]
fn a_chosen_cell_is_a_list_of_one() {
    check(&[
        ("=INDEX(IF(TRUE,A2),1)", "4.3"),
        (r#"=INDEX(IF(INDIRECT("A1"),A2),1)"#, "4.3"),
        (r#"=XMATCH("b",IF(TRUE,A3))"#, "1"),
        (r#"=XMATCH("b",IF(INDIRECT("A1"),A3))"#, "1"),
        ("=RANK(7,IF(TRUE,B1))", "1"),
        (r#"=RANK(7,IF(INDIRECT("A1"),B1))"#, "1"),
        ("=SUMXMY2(IF(TRUE,B1),IF(TRUE,B3))", "4"),
        ("=SUMXMY2(B1,B3)", "4"),
        ("=LARGE(IF(TRUE,B2),1)", "8"),
        ("=LARGE(B2,1)", "8"),
        ("=LARGE(IF(TRUE,A4),1)", "#NUM!"),
        (r#"=LARGE(IF(INDIRECT("A1"),A4),1)"#, "#NUM!"),
        ("=SMALL(IF(TRUE,A1),1)", "#NUM!"),
        (r#"=LARGE("3",1)"#, "3"),
        // and so is a value that isn't in a cell
        ("=INDEX(5,1)", "5"),
        ("=INDEX(5,2)", "#REF!"),
        (r#"=INDEX(IF(INDIRECT("A1"),5),1)"#, "5"),
        (r#"=INDEX(IF(INDIRECT("A1"),A2)*1,1)"#, "4.3"),
        (r#"=XMATCH("b","b")"#, "1"),
        (r#"=XMATCH(4.3,IF(INDIRECT("A1"),A2)*1)"#, "1"),
        ("=SUMXMY2(5,3)", "4"),
        (r#"=SUMXMY2(IF(INDIRECT("A1"),A2)*1,A2)"#, "0"),
        (r#"=SUMXMY2("5",3)"#, "#VALUE!"),
        ("=INDEX(IFERROR(Z9,0),1)", "0"),
        ("=LOOKUP(4.3,A2*1)", "4.3"),
        (r#"=LOOKUP(4.3,IF(INDIRECT("A1"),A2)*1)"#, "4.3"),
        (r#"=LOOKUP(2,1/(IF(INDIRECT("A1"),A3)="b"),B1:B1)"#, "7"),
        // the two can be on different sheets, but each is on one
        (
            r#"=CORREL(IF(INDIRECT("A1"),Sheet2!B1:B3),B1:B3)"#,
            "0.981980506",
        ),
        ("=CORREL(IF(TRUE,Sheet2!B1:B3),B1:B3)", "0.981980506"),
        ("=CORREL(IF(TRUE,Sheet2!B1):B3,B1:B3)", "#VALUE!"),
    ]);
}

#[test]
fn a_variable_keeps_the_reference() {
    check(&[
        ("=LET(q,A3,SUM(q,1))", "1"),
        ("=LAMBDA(q,SUM(q,1))(A1)", "1"),
        ("=REDUCE(CHOOSE(1,A1),B1:B3,LAMBDA(a,b,SUM(a,b)))", "24"),
        ("=REDUCE(A3,B1:B3,LAMBDA(a,b,SUM(a,b)))", "24"),
        (
            r#"=REDUCE(IF(INDIRECT("A1"),A3),B1:B3,LAMBDA(a,b,SUM(a,b)))"#,
            "24",
        ),
        ("=SUM(SCAN(A3,B1:B3,LAMBDA(a,b,SUM(a,b))))", "46"),
    ]);
}

#[test]
fn condition_of_one_cell() {
    check(&[
        (r#"=TYPE(IF(INDIRECT("A1"),5))"#, "1"),
        (r#"=TYPE(IF(INDIRECT("A1"),B1))"#, "1"),
        (r#"=CEILING.PRECISE(4.3,IF(INDIRECT("A1"),))"#, "5"),
        (r#"=SUM(IF(INDIRECT("A5"),1,2))"#, "#N/A"),
    ]);
}
