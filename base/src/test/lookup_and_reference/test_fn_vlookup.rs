#![allow(clippy::unwrap_used)]

use crate::test::util::new_empty_model;

#[test]
fn test_vlookup_range_sorted() {
    let mut model = new_empty_model();
    // First column is the (sorted) search column, second column holds the results.
    model._set("A1", "10");
    model._set("A2", "20");
    model._set("A3", "30");
    model._set("B1", "a");
    model._set("B2", "b");
    model._set("B3", "c");
    model._set("D1", "=VLOOKUP(20,A1:B3,2)");
    model.evaluate();
    assert_eq!(model._get_text("D1"), "b");
}

#[test]
fn test_vlookup_range_exact() {
    let mut model = new_empty_model();
    model._set("A1", "banana");
    model._set("A2", "apple");
    model._set("A3", "cherry");
    model._set("B1", "1");
    model._set("B2", "2");
    model._set("B3", "3");
    model._set("D1", r#"=VLOOKUP("apple",A1:B3,2,FALSE)"#);
    model.evaluate();
    assert_eq!(model._get_text("D1"), "2");
}

#[test]
fn test_vlookup_array_sorted() {
    let mut model = new_empty_model();
    model._set("A1", "=VLOOKUP(20,{10,\"a\";20,\"b\";30,\"c\"},2)");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "b");
}

#[test]
fn test_vlookup_array_exact() {
    let mut model = new_empty_model();
    model._set(
        "A1",
        r#"=VLOOKUP("banana",{"apple",1;"banana",2;"cherry",3},2,FALSE)"#,
    );
    model.evaluate();
    assert_eq!(model._get_text("A1"), "2");
}

#[test]
fn test_vlookup_array_wildcard() {
    let mut model = new_empty_model();
    model._set(
        "A1",
        r#"=VLOOKUP("ban*",{"apple",1;"banana",2;"cherry",3},2,FALSE)"#,
    );
    model.evaluate();
    assert_eq!(model._get_text("A1"), "2");
}

#[test]
fn test_vlookup_array_not_found() {
    let mut model = new_empty_model();
    model._set("A1", "=VLOOKUP(99,{10,\"a\";20,\"b\";30,\"c\"},2,FALSE)");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "#N/A");
}

#[test]
fn test_vlookup_array_column_index_out_of_range() {
    let mut model = new_empty_model();
    model._set("A1", "=VLOOKUP(20,{10,\"a\";20,\"b\";30,\"c\"},3)");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "#REF!");
}

#[test]
fn test_vlookup_array_sorted_largest_smaller() {
    let mut model = new_empty_model();
    // 25 is not present, sorted search returns the largest value <= 25, i.e. 20.
    model._set("A1", "=VLOOKUP(25,{10,\"a\";20,\"b\";30,\"c\"},2)");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "b");
}

#[test]
fn test_vlookup_column_index_below_one() {
    let mut model = new_empty_model();
    model._set("A1", "1");
    model._set("B1", "one");
    model._set("C1", "10");
    model._set("A2", "2");
    model._set("B2", "two");
    model._set("C2", "20");
    model._set("E1", "=VLOOKUP(2,A1:C2,0,FALSE)");
    model._set("E2", "=VLOOKUP(2,A1:C2,-1,FALSE)");
    model._set("E3", "=VLOOKUP(2,A1:C2,0.5,FALSE)");
    model._set("E4", "=VLOOKUP(2,A1:C2,4,FALSE)");
    model._set("E5", "=VLOOKUP(2,A1:C2,1.9,FALSE)");
    model._set("E6", "=VLOOKUP(2,A1:C2,2.5,FALSE)");
    model._set("E7", "=VLOOKUP(2,A1:C2,TRUE,FALSE)");
    model.evaluate();
    // Below 1 after truncation is #VALUE!, past the table is #REF!
    assert_eq!(model._get_text("E1"), "#VALUE!");
    assert_eq!(model._get_text("E2"), "#VALUE!");
    assert_eq!(model._get_text("E3"), "#VALUE!");
    assert_eq!(model._get_text("E4"), "#REF!");
    assert_eq!(model._get_text("E5"), "2");
    assert_eq!(model._get_text("E6"), "two");
    assert_eq!(model._get_text("E7"), "2");
}

#[test]
fn test_vlookup_exact_empty_cell() {
    let mut model = new_empty_model();
    // A1 is an empty lookup value. The keys are in D1:D4, the results in E1:E4.
    model._set("D2", "0");
    model._set("D3", "FALSE");
    model._set("D4", "=\"\"");
    model._set("E1", "1");
    model._set("E2", "2");
    model._set("E3", "3");
    model._set("E4", "4");
    model._set("B2", "=\"\"");
    for r in 1..=4 {
        let table = format!("D{r}:E{r}");
        model._set(&format!("G{r}"), &format!("=VLOOKUP(A1,{table},2,FALSE)"));
        model._set(&format!("H{r}"), &format!("=VLOOKUP(0,{table},2,FALSE)"));
        model._set(
            &format!("I{r}"),
            &format!("=VLOOKUP(FALSE,{table},2,FALSE)"),
        );
        model._set(&format!("J{r}"), &format!("=VLOOKUP(B2,{table},2,FALSE)"));
        model._set(&format!("K{r}"), &format!("=VLOOKUP(,{table},2,FALSE)"));
    }
    model.evaluate();
    // Rows are the keys (empty cell, 0, FALSE, ""), columns the lookup values
    // (empty cell, 0, FALSE, "", omitted). An empty key is never found, and an
    // empty lookup value or an omitted one is the number 0.
    let expected = [
        ["#N/A", "#N/A", "#N/A", "#N/A", "#N/A"],
        ["2", "2", "#N/A", "#N/A", "2"],
        ["#N/A", "#N/A", "3", "#N/A", "#N/A"],
        ["#N/A", "#N/A", "#N/A", "4", "#N/A"],
    ];
    for (row, values) in expected.iter().enumerate() {
        for (column, value) in values.iter().enumerate() {
            let cell = format!("{}{}", ["G", "H", "I", "J", "K"][column], row + 1);
            assert_eq!(model._get_text(&cell), *value, "{cell}");
        }
    }
}

// A whole column is read only as far as the sheet's used area. The cells past
// it are empty, and an exact search never matches an empty key, so 0 is not
// found there either.
#[test]
fn test_vlookup_whole_column() {
    let mut model = new_empty_model();
    model._set("D1", "10");
    model._set("D2", "20");
    model._set("D3", "30");
    model._set("E1", "a");
    model._set("E2", "b");
    model._set("E3", "c");
    model._set("A1", "=VLOOKUP(20,D:E,2,FALSE)");
    model._set("A2", "=VLOOKUP(25,D:E,2,FALSE)");
    model._set("A3", "=VLOOKUP(0,D:E,2,FALSE)");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "b");
    assert_eq!(model._get_text("A2"), "#N/A");
    assert_eq!(model._get_text("A3"), "#N/A");
}

#[test]
fn test_vlookup_whole_column_sees_a_spill_beyond_the_used_area() {
    let mut model = new_empty_model();
    model._set("A1", "=SEQUENCE(1,1,VLOOKUP(5,D:D,1,FALSE))");
    model._set("C1", "=SEQUENCE(3,1,10)");
    model._set("D1", "=SEQUENCE(5)");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "5");
    assert_eq!(model.evaluation.restarts_in_last_evaluation, 1);
}
