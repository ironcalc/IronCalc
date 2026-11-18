#![allow(clippy::unwrap_used)]

use crate::expressions::types::Area;
use crate::filter_types::{
    AutoFilter, Filter, FilterColumn, FilterCondition, FilterOperator, SortCondition,
};
use crate::test::util::new_empty_model;
use crate::types::Link;
use crate::Model;

/// A1:C7 with a header and six rows:
///
/// | Name   | Amount | Double |
/// | banana |     30 | =B2*2  |
/// | Apple  |     10 | =B3*2  |
/// | cherry |        | =B4*2  |
/// | date   |     20 | =B5*2  |
/// |        |     40 | =B6*2  |
/// | Elder  |     10 | =B7*2  |
fn sample_model<'a>() -> Model<'a> {
    let mut model = new_empty_model();
    let rows = [
        ("Name", "Amount"),
        ("banana", "30"),
        ("Apple", "10"),
        ("cherry", ""),
        ("date", "20"),
        ("", "40"),
        ("Elder", "10"),
    ];
    for (index, (name, amount)) in rows.iter().enumerate() {
        let row = index + 1;
        model._set(&format!("A{row}"), name);
        model._set(&format!("B{row}"), amount);
        if row > 1 {
            model._set(&format!("C{row}"), &format!("=B{row}*2"));
        }
    }
    model._set("C1", "Double");
    model.evaluate();
    model
}

fn filter(sort: Option<SortCondition>, columns: Vec<FilterColumn>) -> AutoFilter {
    AutoFilter {
        range: "A1:C7".to_string(),
        sort,
        columns,
    }
}

fn custom(column: i32, and: bool, conditions: &[(FilterOperator, &str)]) -> FilterColumn {
    FilterColumn {
        column,
        filter: Filter::Custom {
            and,
            conditions: conditions
                .iter()
                .map(|(operator, value)| FilterCondition {
                    operator: operator.clone(),
                    value: value.to_string(),
                })
                .collect(),
        },
    }
}

fn values(column: i32, values: &[&str], blanks: bool) -> FilterColumn {
    FilterColumn {
        column,
        filter: Filter::Values {
            values: values.iter().map(|s| s.to_string()).collect(),
            blanks,
        },
    }
}

/// The visible rows among rows 2 to 7
fn visible_rows(model: &Model) -> Vec<i32> {
    let worksheet = model.workbook.worksheet(0).unwrap();
    (2..=7)
        .filter(|row| !worksheet.is_row_hidden(*row).unwrap())
        .collect()
}

fn column_a(model: &Model) -> Vec<String> {
    (2..=7).map(|row| model._get_text_at(0, row, 1)).collect()
}

fn apply(columns: Vec<FilterColumn>) -> Vec<i32> {
    let mut model = sample_model();
    model.set_auto_filter(0, filter(None, columns)).unwrap();
    model.apply_auto_filter(0).unwrap();
    visible_rows(&model)
}

#[test]
fn set_get_delete() {
    let mut model = sample_model();
    assert_eq!(model.get_auto_filter(0), Ok(None));
    assert_eq!(model.delete_auto_filter(0), Ok(None));

    let auto_filter = AutoFilter {
        range: "$A$1:$C$7".to_string(),
        sort: None,
        columns: vec![values(0, &["Apple"], false)],
    };
    assert_eq!(model.set_auto_filter(0, auto_filter), Ok(None));
    // The range is stored in its canonical form
    let stored = filter(None, vec![values(0, &["Apple"], false)]);
    assert_eq!(model.get_auto_filter(0), Ok(Some(stored.clone())));
    // Setting the filter does not hide anything
    assert_eq!(visible_rows(&model), vec![2, 3, 4, 5, 6, 7]);

    model.apply_auto_filter(0).unwrap();
    assert_eq!(visible_rows(&model), vec![3]);

    // Deleting it shows all the rows
    assert_eq!(model.delete_auto_filter(0), Ok(Some(stored)));
    assert_eq!(model.get_auto_filter(0), Ok(None));
    assert_eq!(visible_rows(&model), vec![2, 3, 4, 5, 6, 7]);

    // wrong sheet
    assert!(model.get_auto_filter(7).is_err());
    assert!(model.apply_auto_filter(7).is_err());
}

#[test]
fn validation() {
    let mut model = sample_model();
    let with_range = |range: &str| AutoFilter {
        range: range.to_string(),
        sort: None,
        columns: vec![],
    };
    assert!(model.set_auto_filter(0, with_range("C7:A1")).is_err());
    assert!(model.set_auto_filter(0, with_range("A1:")).is_err());
    assert!(model.set_auto_filter(0, with_range("Hello")).is_err());
    assert!(model.set_auto_filter(0, with_range("B2")).is_ok());

    // column out of range
    let out_of_range = filter(None, vec![values(3, &[], false)]);
    assert!(model.set_auto_filter(0, out_of_range).is_err());
    let negative = filter(None, vec![values(-1, &[], false)]);
    assert!(model.set_auto_filter(0, negative).is_err());
    // two filters in the same column
    let repeated = filter(None, vec![values(1, &[], false), values(1, &[], true)]);
    assert!(model.set_auto_filter(0, repeated).is_err());
    // sort column out of range
    let sort = Some(SortCondition {
        column: 3,
        descending: false,
    });
    assert!(model.set_auto_filter(0, filter(sort, vec![])).is_err());

    // A failed set does not change the existing filter
    // (in its canonical form)
    assert_eq!(model.get_auto_filter(0), Ok(Some(with_range("B2:B2"))));
}

#[test]
fn filter_by_values() {
    // case insensitive
    assert_eq!(
        apply(vec![values(0, &["apple", "DATE"], false)]),
        vec![3, 5]
    );
    // blanks
    assert_eq!(apply(vec![values(0, &[], true)]), vec![6]);
    assert_eq!(apply(vec![values(1, &["10"], true)]), vec![3, 4, 7]);
    // nothing selected
    assert_eq!(apply(vec![values(0, &[], false)]), Vec::<i32>::new());
    // formulas are tested by their value
    assert_eq!(apply(vec![values(2, &["20", "80"], false)]), vec![3, 6, 7]);
}

#[test]
fn filter_by_conditions() {
    use FilterOperator::*;
    // numbers
    assert_eq!(
        apply(vec![custom(1, false, &[(GreaterThan, "10")])]),
        vec![2, 5, 6]
    );
    assert_eq!(
        apply(vec![custom(1, false, &[(GreaterThanOrEqual, "20")])]),
        vec![2, 5, 6]
    );
    assert_eq!(
        apply(vec![custom(1, false, &[(LessThan, "20")])]),
        vec![3, 7]
    );
    assert_eq!(
        apply(vec![custom(1, false, &[(LessThanOrEqual, "20")])]),
        vec![3, 5, 7]
    );
    assert_eq!(apply(vec![custom(1, false, &[(Equal, "10")])]), vec![3, 7]);
    // The blank is not equal to 10
    assert_eq!(
        apply(vec![custom(1, false, &[(NotEqual, "10")])]),
        vec![2, 4, 5, 6]
    );
    // and / or
    assert_eq!(
        apply(vec![custom(
            1,
            true,
            &[(GreaterThan, "10"), (LessThan, "40")]
        )]),
        vec![2, 5]
    );
    assert_eq!(
        apply(vec![custom(1, false, &[(LessThan, "20"), (Equal, "40")])]),
        vec![3, 6, 7]
    );
    // text and wildcards
    assert_eq!(apply(vec![custom(0, false, &[(Equal, "APPLE")])]), vec![3]);
    assert_eq!(
        apply(vec![custom(0, false, &[(Equal, "*e*")])]),
        vec![3, 4, 5, 7]
    );
    assert_eq!(apply(vec![custom(0, false, &[(Equal, "?a*")])]), vec![2, 5]);
    assert_eq!(
        apply(vec![custom(0, false, &[(NotEqual, "*e*")])]),
        vec![2, 6]
    );
    assert_eq!(
        apply(vec![custom(0, false, &[(GreaterThan, "banana")])]),
        vec![4, 5, 7]
    );
    // A number is not larger than a text
    assert_eq!(
        apply(vec![custom(1, false, &[(GreaterThan, "a")])]),
        Vec::<i32>::new()
    );
    // blanks and non blanks
    assert_eq!(apply(vec![custom(0, false, &[(Equal, "")])]), vec![6]);
    assert_eq!(
        apply(vec![custom(0, false, &[(NotEqual, " ")])]),
        vec![2, 3, 4, 5, 7]
    );
    // no conditions
    assert_eq!(apply(vec![custom(0, true, &[])]), vec![2, 3, 4, 5, 6, 7]);
}

#[test]
fn columns_are_anded() {
    use FilterOperator::*;
    assert_eq!(
        apply(vec![
            custom(0, false, &[(Equal, "*e*")]),
            custom(1, false, &[(Equal, "10")]),
        ]),
        vec![3, 7]
    );
}

#[test]
fn reapply_shows_rows_again() {
    let mut model = sample_model();
    let auto_filter = filter(None, vec![values(0, &["Apple"], false)]);
    model.set_auto_filter(0, auto_filter).unwrap();
    model.apply_auto_filter(0).unwrap();
    assert_eq!(visible_rows(&model), vec![3]);

    model.set_auto_filter(0, filter(None, vec![])).unwrap();
    model.apply_auto_filter(0).unwrap();
    assert_eq!(visible_rows(&model), vec![2, 3, 4, 5, 6, 7]);

    // Rows outside of the range are not touched
    model.set_row_hidden(0, 9, true).unwrap();
    model.set_row_hidden(0, 1, true).unwrap();
    model.apply_auto_filter(0).unwrap();
    let worksheet = model.workbook.worksheet(0).unwrap();
    assert!(worksheet.is_row_hidden(9).unwrap());
    assert!(worksheet.is_row_hidden(1).unwrap());
}

#[test]
fn sort_ascending_and_descending() {
    let mut model = sample_model();
    let sort = |column, descending| Some(SortCondition { column, descending });

    // Text is sorted ignoring the case, blanks go last
    model
        .set_auto_filter(0, filter(sort(0, false), vec![]))
        .unwrap();
    model.apply_auto_filter(0).unwrap();
    assert_eq!(
        column_a(&model),
        ["Apple", "banana", "cherry", "date", "Elder", ""]
    );
    // The header does not move
    assert_eq!(model._get_text("A1"), "Name");

    // Blanks also go last in descending order
    model
        .set_auto_filter(0, filter(sort(0, true), vec![]))
        .unwrap();
    model.apply_auto_filter(0).unwrap();
    assert_eq!(
        column_a(&model),
        ["Elder", "date", "cherry", "banana", "Apple", ""]
    );

    // The sort is stable: Elder was before Apple
    model
        .set_auto_filter(0, filter(sort(1, false), vec![]))
        .unwrap();
    model.apply_auto_filter(0).unwrap();
    assert_eq!(
        column_a(&model),
        ["Elder", "Apple", "date", "banana", "", "cherry"]
    );
}

#[test]
fn sort_moves_full_rows() {
    let mut model = sample_model();
    // Things outside of the range, in the row of "Apple" (row 3)
    model._set("F3", "outside");
    model.set_row_height(0, 3, 42.0).unwrap();
    let link = Link::External {
        target: "https://www.ironcalc.com/".to_string(),
        tooltip: None,
    };
    model.set_cell_link(0, 3, 1, link.clone()).unwrap();
    // A formula outside of the rows that points to them
    model._set("E1", "=B2");
    model.evaluate();
    assert_eq!(model._get_text("E1"), "30");

    let sort = Some(SortCondition {
        column: 0,
        descending: false,
    });
    model.set_auto_filter(0, filter(sort, vec![])).unwrap();
    model.apply_auto_filter(0).unwrap();
    model.evaluate();

    // Apple is now in row 2 with everything in its row
    assert_eq!(model._get_text("A2"), "Apple");
    assert_eq!(model._get_text("F2"), "outside");
    assert_eq!(model._get_text("F3"), "");
    let worksheet = model.workbook.worksheet(0).unwrap();
    assert_eq!(worksheet.row_height(2), Ok(42.0));
    assert_ne!(worksheet.row_height(3), Ok(42.0));
    assert_eq!(worksheet.links.get(&(2, 1)), Some(&link));
    assert_eq!(worksheet.links.len(), 1);

    // Formulas in the rows point to their new row
    assert_eq!(model._get_formula("C2"), "=B2*2");
    assert_eq!(model._get_text("C2"), "20");
    assert_eq!(model._get_formula("C3"), "=B3*2");
    assert_eq!(model._get_text("C3"), "60");
    // Formulas outside keep pointing to the same cell
    assert_eq!(model._get_formula("E1"), "=B2");
    assert_eq!(model._get_text("E1"), "10");
}

#[test]
fn sort_by_type() {
    let mut model = new_empty_model();
    let inputs = ["Value", "TRUE", "b", "=1/0", "2", "", "FALSE", "a", "1"];
    for (index, input) in inputs.iter().enumerate() {
        model._set(&format!("A{}", index + 1), input);
    }
    model.evaluate();
    let column = |model: &Model| -> Vec<String> {
        (2..=9).map(|row| model._get_text_at(0, row, 1)).collect()
    };
    let auto_filter = |descending| AutoFilter {
        range: "A1:A9".to_string(),
        sort: Some(SortCondition {
            column: 0,
            descending,
        }),
        columns: vec![],
    };

    model.set_auto_filter(0, auto_filter(false)).unwrap();
    model.apply_auto_filter(0).unwrap();
    assert_eq!(
        column(&model),
        ["1", "2", "a", "b", "FALSE", "TRUE", "#DIV/0!", ""]
    );

    model.set_auto_filter(0, auto_filter(true)).unwrap();
    model.apply_auto_filter(0).unwrap();
    assert_eq!(
        column(&model),
        ["#DIV/0!", "TRUE", "FALSE", "b", "a", "2", "1", ""]
    );
}

#[test]
fn sort_and_filter_together() {
    let mut model = sample_model();
    let auto_filter = filter(
        Some(SortCondition {
            column: 1,
            descending: true,
        }),
        vec![custom(1, false, &[(FilterOperator::GreaterThan, "10")])],
    );
    model.set_auto_filter(0, auto_filter).unwrap();
    model.apply_auto_filter(0).unwrap();
    // 40, 30, 20, 10, 10, blank
    assert_eq!(
        column_a(&model),
        ["", "banana", "date", "Apple", "Elder", "cherry"]
    );
    assert_eq!(visible_rows(&model), vec![2, 3, 4]);
}

#[test]
fn sort_fails_with_merged_cells_or_array_formulas() {
    let sort = Some(SortCondition {
        column: 0,
        descending: false,
    });

    let mut model = sample_model();
    model
        .merge_cells(&Area {
            sheet: 0,
            row: 3,
            column: 5,
            width: 2,
            height: 1,
        })
        .unwrap();
    model
        .set_auto_filter(0, filter(sort.clone(), vec![]))
        .unwrap();
    assert!(model.apply_auto_filter(0).is_err());
    // Nothing moved
    assert_eq!(column_a(&model)[0], "banana");

    let mut model = sample_model();
    model
        .set_user_array_formula(0, 4, 6, 1, 2, "=B4:B5")
        .unwrap();
    model.evaluate();
    model.set_auto_filter(0, filter(sort, vec![])).unwrap();
    assert!(model.apply_auto_filter(0).is_err());
    assert_eq!(column_a(&model)[0], "banana");
}
