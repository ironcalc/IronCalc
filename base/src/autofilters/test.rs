#![allow(clippy::unwrap_used)]
#![allow(clippy::panic)]

use crate::autofilters::types::{
    AutoFilter, Filter, FilterColumn, FilterCondition, FilterNumber, SortCondition,
};
use crate::expressions::types::Area;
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

fn custom(column: i32, and: bool, conditions: &[FilterCondition]) -> FilterColumn {
    FilterColumn {
        column,
        filter: Filter::Custom {
            and,
            conditions: conditions.to_vec(),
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
    use FilterCondition::*;
    // numbers
    assert_eq!(
        apply(vec![custom(1, false, &[NumberGreaterThan(10.0)])]),
        vec![2, 5, 6]
    );
    assert_eq!(
        apply(vec![custom(1, false, &[NumberGreaterThanOrEqual(20.0)])]),
        vec![2, 5, 6]
    );
    assert_eq!(
        apply(vec![custom(1, false, &[NumberLessThan(20.0)])]),
        vec![3, 7]
    );
    assert_eq!(
        apply(vec![custom(1, false, &[NumberLessThanOrEqual(20.0)])]),
        vec![3, 5, 7]
    );
    assert_eq!(
        apply(vec![custom(1, false, &[NumberEquals(10.0)])]),
        vec![3, 7]
    );
    // The blank is not equal to 10
    assert_eq!(
        apply(vec![custom(1, false, &[NumberNotEquals(10.0)])]),
        vec![2, 4, 5, 6]
    );
    // and / or
    assert_eq!(
        apply(vec![custom(
            1,
            true,
            &[NumberGreaterThan(10.0), NumberLessThan(40.0)]
        )]),
        vec![2, 5]
    );
    assert_eq!(
        apply(vec![custom(
            1,
            false,
            &[NumberLessThan(20.0), NumberEquals(40.0)]
        )]),
        vec![3, 6, 7]
    );
    // text and wildcards
    assert_eq!(
        apply(vec![custom(0, false, &[TextEquals("APPLE".to_string())])]),
        vec![3]
    );
    assert_eq!(
        apply(vec![custom(0, false, &[TextEquals("*e*".to_string())])]),
        vec![3, 4, 5, 7]
    );
    assert_eq!(
        apply(vec![custom(0, false, &[TextEquals("?a*".to_string())])]),
        vec![2, 5]
    );
    assert_eq!(
        apply(vec![custom(0, false, &[TextNotEquals("*e*".to_string())])]),
        vec![2, 6]
    );
    // A text is neither larger nor smaller than a number, nor equal to it
    assert_eq!(
        apply(vec![custom(0, false, &[NumberGreaterThan(0.0)])]),
        Vec::<i32>::new()
    );
    assert_eq!(
        apply(vec![custom(0, false, &[NumberLessThanOrEqual(0.0)])]),
        Vec::<i32>::new()
    );
    assert_eq!(
        apply(vec![custom(0, false, &[NumberNotEquals(0.0)])]),
        vec![2, 3, 4, 5, 6, 7]
    );
    // blanks and non blanks
    assert_eq!(
        apply(vec![custom(0, false, &[TextEquals("".to_string())])]),
        vec![6]
    );
    assert_eq!(
        apply(vec![custom(0, false, &[TextNotEquals(" ".to_string())])]),
        vec![2, 3, 4, 5, 7]
    );
    // no conditions
    assert_eq!(apply(vec![custom(0, true, &[])]), vec![2, 3, 4, 5, 6, 7]);
}

#[test]
fn columns_are_anded() {
    use FilterCondition::*;
    assert_eq!(
        apply(vec![
            custom(0, false, &[TextEquals("*e*".to_string())]),
            custom(1, false, &[NumberEquals(10.0)]),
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
fn column_values() {
    let mut model = sample_model();
    // There is no autofilter
    assert!(model.get_auto_filter_column_values(0, 0).is_err());

    let auto_filter = filter(None, vec![values(1, &["10", "20"], false)]);
    model.set_auto_filter(0, auto_filter).unwrap();
    model.apply_auto_filter(0).unwrap();
    assert_eq!(visible_rows(&model), vec![3, 5, 7]);

    let column_values = |model: &Model, column: i32| -> Vec<(String, bool)> {
        model
            .get_auto_filter_column_values(0, column)
            .unwrap()
            .into_iter()
            .map(|v| (v.value, v.hidden))
            .collect()
    };
    let expect = |model: &Model, column: i32, expected: &[(&str, bool)]| {
        let expected: Vec<(String, bool)> =
            expected.iter().map(|(v, h)| (v.to_string(), *h)).collect();
        assert_eq!(column_values(model, column), expected);
    };

    // The values are in the order of the column. The ones in rows that the
    // filter of the other column hides are hidden
    expect(
        &model,
        0,
        &[
            ("banana", true),
            ("Apple", false),
            ("cherry", true),
            ("date", false),
            ("", true),
            ("Elder", false),
        ],
    );
    // The values that the filter of the column leaves out are not hidden
    expect(
        &model,
        1,
        &[
            ("30", false),
            ("10", false),
            ("", false),
            ("20", false),
            ("40", false),
        ],
    );

    // A value is hidden only if all its rows are. Rows hidden by hand count
    model.set_row_hidden(0, 3, true).unwrap();
    assert_eq!(column_values(&model, 0)[1], ("Apple".to_string(), true));
    assert_eq!(column_values(&model, 1)[1], ("10".to_string(), false));
    model.set_row_hidden(0, 7, true).unwrap();
    assert_eq!(column_values(&model, 1)[1], ("10".to_string(), true));
    assert_eq!(column_values(&model, 1)[0], ("30".to_string(), false));

    // The case is ignored: there is one "Apple", in rows 3 and 4
    model._set("A4", "APPLE");
    model.evaluate();
    let names = column_values(&model, 0);
    assert_eq!(names.len(), 5);
    assert_eq!(names[1], ("Apple".to_string(), true));
    model.set_row_hidden(0, 4, false).unwrap();
    assert_eq!(column_values(&model, 0)[1], ("Apple".to_string(), false));

    // wrong column or sheet
    assert!(model.get_auto_filter_column_values(0, -1).is_err());
    assert!(model.get_auto_filter_column_values(0, 3).is_err());
    assert!(model.get_auto_filter_column_values(7, 0).is_err());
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
fn sort_moves_only_the_cells_in_the_range() {
    let mut model = sample_model();
    // Things outside of the range, in the row of "Apple" (row 3)
    model._set("F3", "outside");
    model.set_row_height(0, 3, 42.0).unwrap();
    let link = Link::External {
        target: "https://www.ironcalc.com/".to_string(),
        tooltip: None,
    };
    // A link in the range and another one outside
    model.set_cell_link(0, 3, 1, link.clone()).unwrap();
    model.set_cell_link(0, 3, 6, link.clone()).unwrap();
    // A formula outside of the range that points to it
    model._set("E1", "=B2");
    // and one in the row of "Apple" that points to its row
    model._set("E3", "=B3");
    model.evaluate();
    assert_eq!(model._get_text("E1"), "30");
    assert_eq!(model._get_text("E3"), "10");

    let sort = Some(SortCondition {
        column: 0,
        descending: false,
    });
    model.set_auto_filter(0, filter(sort, vec![])).unwrap();
    model.apply_auto_filter(0).unwrap();
    model.evaluate();

    // Apple is now in row 2, banana in row 3
    assert_eq!(model._get_text("A2"), "Apple");
    assert_eq!(model._get_text("A3"), "banana");
    // What was outside of the range did not move
    assert_eq!(model._get_text("F3"), "outside");
    assert_eq!(model._get_text("F2"), "");
    let worksheet = model.workbook.worksheet(0).unwrap();
    assert_eq!(worksheet.row_height(3), Ok(42.0));
    assert_ne!(worksheet.row_height(2), Ok(42.0));
    // The link in the range moved with its cell, the other one did not
    assert_eq!(worksheet.links.get(&(2, 1)), Some(&link));
    assert_eq!(worksheet.links.get(&(3, 6)), Some(&link));
    assert_eq!(worksheet.links.len(), 2);

    // Formulas in the range point to their new row
    assert_eq!(model._get_formula("C2"), "=B2*2");
    assert_eq!(model._get_text("C2"), "20");
    assert_eq!(model._get_formula("C3"), "=B3*2");
    assert_eq!(model._get_text("C3"), "60");
    // Formulas outside keep pointing to the same cell
    assert_eq!(model._get_formula("E1"), "=B2");
    assert_eq!(model._get_text("E1"), "10");
    assert_eq!(model._get_formula("E3"), "=B3");
    assert_eq!(model._get_text("E3"), "30");
}

#[test]
fn sort_formula_in_the_range_pointing_outside() {
    let mut model = sample_model();
    // Column C points to column E, that is outside of the range
    for row in 2..=7 {
        model._set(&format!("E{row}"), &format!("{}", row * 100));
        model._set(&format!("C{row}"), &format!("=E{row}"));
    }
    model.evaluate();
    let sort = Some(SortCondition {
        column: 0,
        descending: false,
    });
    model.set_auto_filter(0, filter(sort, vec![])).unwrap();
    model.apply_auto_filter(0).unwrap();
    model.evaluate();

    // Column E did not move and the formulas point to their own row
    assert_eq!(model._get_text("A2"), "Apple");
    for row in 2..=7 {
        assert_eq!(model._get_formula(&format!("C{row}")), format!("=E{row}"));
        assert_eq!(
            model._get_text(&format!("C{row}")),
            format!("{}", row * 100)
        );
    }
}

#[test]
fn sort_ignores_merged_cells_outside_of_the_range() {
    let sort = Some(SortCondition {
        column: 0,
        descending: false,
    });

    // In the rows but outside of the columns
    let mut model = sample_model();
    model
        .merge_cells(&Area {
            sheet: 0,
            row: 3,
            column: 5,
            width: 2,
            height: 2,
        })
        .unwrap();
    // A CSE array formula too
    model
        .set_user_array_formula(0, 4, 8, 1, 2, "=B4:B5")
        .unwrap();
    model.evaluate();
    model.set_auto_filter(0, filter(sort, vec![])).unwrap();
    model.apply_auto_filter(0).unwrap();
    assert_eq!(model._get_text("A2"), "Apple");
}

#[test]
fn sort_keeps_hidden_rows_in_place() {
    let mut model = sample_model();
    let sort = Some(SortCondition {
        column: 0,
        descending: false,
    });
    // Only "Apple" passes the filter. It starts in row 3 and is sorted to row 2
    let auto_filter = filter(sort, vec![values(0, &["Apple"], false)]);
    model.set_auto_filter(0, auto_filter).unwrap();
    model.apply_auto_filter(0).unwrap();
    assert_eq!(model._get_text("A2"), "Apple");
    assert_eq!(visible_rows(&model), vec![2]);

    // Applying it again changes nothing
    model.apply_auto_filter(0).unwrap();
    assert_eq!(model._get_text("A2"), "Apple");
    assert_eq!(visible_rows(&model), vec![2]);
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
        vec![custom(
            1,
            false,
            &[FilterCondition::NumberGreaterThan(10.0)],
        )],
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
            column: 3,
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
        .set_user_array_formula(0, 4, 3, 1, 2, "=B4:B5")
        .unwrap();
    model.evaluate();
    model.set_auto_filter(0, filter(sort, vec![])).unwrap();
    assert!(model.apply_auto_filter(0).is_err());
    assert_eq!(column_a(&model)[0], "banana");
}

#[test]
fn sort_fails_with_spilled_arrays() {
    let sort = Some(SortCondition {
        column: 1,
        descending: false,
    });
    let error = Err("Cannot sort rows: you cannot change part of an array".to_string());

    // The whole array is in the range
    let mut model = sample_model();
    model._set("C2", "=B2:B7*10");
    for row in 3..=7 {
        model._set(&format!("C{row}"), "");
    }
    model.evaluate();
    assert_eq!(model._get_text("C7"), "100");
    model
        .set_auto_filter(0, filter(sort.clone(), vec![]))
        .unwrap();
    assert_eq!(model.apply_auto_filter(0), error);
    model.evaluate();
    // Nothing moved and the array is still there
    assert_eq!(column_a(&model)[0], "banana");
    assert_eq!(model._get_formula("C2"), "=B2:B7*10");
    assert_eq!(model._get_text("C2"), "300");
    assert_eq!(model._get_text("C7"), "100");

    // The array starts in the range and spills out of it
    let mut model = sample_model();
    model._set("D3", "=B3:B4*{1,2}");
    model.evaluate();
    assert_eq!(model._get_text("E4"), "0");
    let with_range = |range: &str| AutoFilter {
        range: range.to_string(),
        ..filter(sort.clone(), vec![])
    };
    model.set_auto_filter(0, with_range("A1:D7")).unwrap();
    assert_eq!(model.apply_auto_filter(0), error);
    assert_eq!(column_a(&model)[0], "banana");

    // Outside of the range it does not matter
    model.set_auto_filter(0, with_range("A1:C7")).unwrap();
    model.apply_auto_filter(0).unwrap();
    assert_eq!(column_a(&model)[0], "Apple");

    // The array starts in the header, that does not move, and spills into the rows
    let mut model = sample_model();
    model._set("D1", "=B1:B7");
    model.evaluate();
    assert_eq!(model._get_text("D7"), "10");
    model.set_auto_filter(0, with_range("A1:D7")).unwrap();
    assert_eq!(model.apply_auto_filter(0), error);
    assert_eq!(column_a(&model)[0], "banana");
}

#[test]
fn sort_moves_dynamic_formulas_that_do_not_spill() {
    let mut model = sample_model();
    // A formula that is evaluated as a dynamic array but is a single cell
    model._set("C2", "=SUM(B2:B3*2)");
    model.evaluate();
    assert_eq!(model._get_text("C2"), "80");
    let sort = Some(SortCondition {
        column: 0,
        descending: false,
    });
    model.set_auto_filter(0, filter(sort, vec![])).unwrap();
    model.apply_auto_filter(0).unwrap();
    model.evaluate();
    // "banana" is now in row 3, with its formula
    assert_eq!(model._get_text("A3"), "banana");
    assert_eq!(model._get_formula("C3"), "=SUM(B3:B4*2)");
}

// Insert, delete and move rows and columns

/// The sample model with a filter in B3:D9 (so there is room around it),
/// filters in "Name" and "Double" and sorted by "Amount"
fn displaced_model<'a>() -> Model<'a> {
    let mut model = sample_model();
    model.insert_rows(0, 1, 2).unwrap();
    model.insert_columns(0, 1, 1).unwrap();
    let auto_filter = AutoFilter {
        range: "B3:D9".to_string(),
        sort: Some(SortCondition {
            column: 1,
            descending: true,
        }),
        columns: vec![values(0, &["Apple"], false), values(2, &["20"], true)],
    };
    model.set_auto_filter(0, auto_filter).unwrap();
    model
}

/// The range, the sort column and the filtered columns
fn layout(model: &Model) -> Option<(String, Option<i32>, Vec<i32>)> {
    model.get_auto_filter(0).unwrap().map(|f| {
        (
            f.range,
            f.sort.map(|s| s.column),
            f.columns.iter().map(|c| c.column).collect(),
        )
    })
}

fn expect(
    range: &str,
    sort: Option<i32>,
    columns: &[i32],
) -> Option<(String, Option<i32>, Vec<i32>)> {
    Some((range.to_string(), sort, columns.to_vec()))
}

#[test]
fn structural_changes_in_an_earlier_setup_displace_the_filter() {
    // displaced_model inserts rows and columns before setting the filter,
    // here we do it afterwards
    let mut model = sample_model();
    model
        .set_auto_filter(0, filter(None, vec![values(0, &["Apple"], false)]))
        .unwrap();
    model.insert_rows(0, 1, 2).unwrap();
    model.insert_columns(0, 1, 1).unwrap();
    assert_eq!(layout(&model), expect("B3:D9", None, &[0]));
    // and it still filters the right cells
    model.evaluate();
    model.apply_auto_filter(0).unwrap();
    let worksheet = model.workbook.worksheet(0).unwrap();
    let visible: Vec<i32> = (4..=9)
        .filter(|row| !worksheet.is_row_hidden(*row).unwrap())
        .collect();
    assert_eq!(visible, vec![5]);
}

#[test]
fn insert_rows_displaces_the_filter() {
    // above: it moves down
    let mut model = displaced_model();
    model.insert_rows(0, 2, 3).unwrap();
    assert_eq!(layout(&model), expect("B6:D12", Some(1), &[0, 2]));
    // at the header: it moves down
    let mut model = displaced_model();
    model.insert_rows(0, 3, 1).unwrap();
    assert_eq!(layout(&model), expect("B4:D10", Some(1), &[0, 2]));
    // inside: it grows
    let mut model = displaced_model();
    model.insert_rows(0, 5, 2).unwrap();
    assert_eq!(layout(&model), expect("B3:D11", Some(1), &[0, 2]));
    // below: nothing changes
    let mut model = displaced_model();
    model.insert_rows(0, 10, 2).unwrap();
    assert_eq!(layout(&model), expect("B3:D9", Some(1), &[0, 2]));
}

#[test]
fn delete_rows_displaces_the_filter() {
    // above: it moves up
    let mut model = displaced_model();
    model.delete_rows(0, 1, 2).unwrap();
    assert_eq!(layout(&model), expect("B1:D7", Some(1), &[0, 2]));
    // inside: it shrinks
    let mut model = displaced_model();
    model.delete_rows(0, 5, 2).unwrap();
    assert_eq!(layout(&model), expect("B3:D7", Some(1), &[0, 2]));
    // the last rows and some more
    let mut model = displaced_model();
    model.delete_rows(0, 8, 5).unwrap();
    assert_eq!(layout(&model), expect("B3:D7", Some(1), &[0, 2]));
    // all the data rows: only the header is left
    let mut model = displaced_model();
    model.delete_rows(0, 4, 6).unwrap();
    assert_eq!(layout(&model), expect("B3:D3", Some(1), &[0, 2]));
    // below: nothing changes
    let mut model = displaced_model();
    model.delete_rows(0, 10, 2).unwrap();
    assert_eq!(layout(&model), expect("B3:D9", Some(1), &[0, 2]));
    // the header: the filter is removed
    let mut model = displaced_model();
    model.delete_rows(0, 3, 1).unwrap();
    assert_eq!(layout(&model), None);
    let mut model = displaced_model();
    model.delete_rows(0, 1, 20).unwrap();
    assert_eq!(layout(&model), None);
}

#[test]
fn insert_columns_displaces_the_filter() {
    // to the left: it moves right
    let mut model = displaced_model();
    model.insert_columns(0, 1, 2).unwrap();
    assert_eq!(layout(&model), expect("D3:F9", Some(1), &[0, 2]));
    // at the first column: it moves right
    let mut model = displaced_model();
    model.insert_columns(0, 2, 1).unwrap();
    assert_eq!(layout(&model), expect("C3:E9", Some(1), &[0, 2]));
    // inside: it grows, filters and sort follow their columns
    let mut model = displaced_model();
    model.insert_columns(0, 3, 2).unwrap();
    assert_eq!(layout(&model), expect("B3:F9", Some(3), &[0, 4]));
    let mut model = displaced_model();
    model.insert_columns(0, 4, 1).unwrap();
    assert_eq!(layout(&model), expect("B3:E9", Some(1), &[0, 3]));
    // to the right: nothing changes
    let mut model = displaced_model();
    model.insert_columns(0, 5, 2).unwrap();
    assert_eq!(layout(&model), expect("B3:D9", Some(1), &[0, 2]));
}

#[test]
fn delete_columns_displaces_the_filter() {
    // to the left: it moves left
    let mut model = displaced_model();
    model.delete_columns(0, 1, 1).unwrap();
    assert_eq!(layout(&model), expect("A3:C9", Some(1), &[0, 2]));
    // the first column: its filter goes away
    let mut model = displaced_model();
    model.delete_columns(0, 2, 1).unwrap();
    assert_eq!(layout(&model), expect("B3:C9", Some(0), &[1]));
    // the sort column
    let mut model = displaced_model();
    model.delete_columns(0, 3, 1).unwrap();
    assert_eq!(layout(&model), expect("B3:C9", None, &[0, 1]));
    // the last column and some more
    let mut model = displaced_model();
    model.delete_columns(0, 4, 3).unwrap();
    assert_eq!(layout(&model), expect("B3:C9", Some(1), &[0]));
    // to the right: nothing changes
    let mut model = displaced_model();
    model.delete_columns(0, 5, 2).unwrap();
    assert_eq!(layout(&model), expect("B3:D9", Some(1), &[0, 2]));
    // all the columns: the filter is removed
    let mut model = displaced_model();
    model.delete_columns(0, 2, 3).unwrap();
    assert_eq!(layout(&model), None);
}

#[test]
fn move_rows_displaces_the_filter() {
    // rows above the filter move below it: it moves up
    let mut model = displaced_model();
    model.move_rows_action(0, 1, 2, 9).unwrap();
    assert_eq!(layout(&model), expect("B1:D7", Some(1), &[0, 2]));
    // a row below moves above it: it moves down
    let mut model = displaced_model();
    model.move_rows_action(0, 12, 1, -11).unwrap();
    assert_eq!(layout(&model), expect("B4:D10", Some(1), &[0, 2]));
    // the whole filter moves
    let mut model = displaced_model();
    model.move_rows_action(0, 3, 7, 5).unwrap();
    assert_eq!(layout(&model), expect("B8:D14", Some(1), &[0, 2]));
    // rows moving inside the filter do not change it, but the data moves
    let mut model = displaced_model();
    assert_eq!(model._get_text("B4"), "banana");
    model.move_rows_action(0, 4, 1, 2).unwrap();
    assert_eq!(layout(&model), expect("B3:D9", Some(1), &[0, 2]));
    assert_eq!(model._get_text("B6"), "banana");
    // rows moving outside of the filter do not change it
    let mut model = displaced_model();
    model.move_rows_action(0, 11, 1, 3).unwrap();
    assert_eq!(layout(&model), expect("B3:D9", Some(1), &[0, 2]));
}

#[test]
fn move_columns_displaces_the_filter() {
    // a column to the left moves to the right of the filter: it moves left
    let mut model = displaced_model();
    model.move_columns_action(0, 1, 1, 5).unwrap();
    assert_eq!(layout(&model), expect("A3:C9", Some(1), &[0, 2]));
    // the whole filter moves
    let mut model = displaced_model();
    model.move_columns_action(0, 2, 3, 4).unwrap();
    assert_eq!(layout(&model), expect("F3:H9", Some(1), &[0, 2]));
    // a column moves inside the filter: filters and sort follow their columns
    // Name, Amount, Double => Amount, Double, Name
    let mut model = displaced_model();
    model.move_columns_action(0, 2, 1, 2).unwrap();
    assert_eq!(layout(&model), expect("B3:D9", Some(0), &[1, 2]));
    assert_eq!(model._get_text("D3"), "Name");
    // and they still filter the same data
    model.evaluate();
    model.apply_auto_filter(0).unwrap();
    let worksheet = model.workbook.worksheet(0).unwrap();
    let visible: Vec<String> = (4..=9)
        .filter(|row| !worksheet.is_row_hidden(*row).unwrap())
        .map(|row| model._get_text_at(0, row, 4))
        .collect();
    assert_eq!(visible, ["Apple"]);
    // a column moves outside of the filter
    let mut model = displaced_model();
    model.move_columns_action(0, 6, 1, 2).unwrap();
    assert_eq!(layout(&model), expect("B3:D9", Some(1), &[0, 2]));
}

// Formatted values, booleans, errors and wildcard escapes

/// A model with a header in A1 and the inputs below it, filtered by `column`.
/// Returns the visible rows.
fn apply_to_column(inputs: &[&str], column: FilterColumn) -> Vec<i32> {
    let mut model = new_empty_model();
    model._set("A1", "Value");
    for (index, input) in inputs.iter().enumerate() {
        model._set(&format!("A{}", index + 2), input);
    }
    model.evaluate();
    let last_row = inputs.len() as i32 + 1;
    let auto_filter = AutoFilter {
        range: format!("A1:A{last_row}"),
        sort: None,
        columns: vec![column],
    };
    model.set_auto_filter(0, auto_filter).unwrap();
    model.apply_auto_filter(0).unwrap();
    let worksheet = model.workbook.worksheet(0).unwrap();
    (2..=last_row)
        .filter(|row| !worksheet.is_row_hidden(*row).unwrap())
        .collect()
}

#[test]
fn filter_formatted_numbers() {
    use FilterCondition::*;
    let apply = |column: FilterColumn| {
        let mut model = sample_model();
        for row in 2..=7 {
            let mut style = model.get_style_for_cell(0, row, 2).unwrap();
            style.num_fmt = "$#,##0.00".to_string();
            model.set_cell_style(0, row, 2, &style).unwrap();
        }
        model
            .set_auto_filter(0, filter(None, vec![column]))
            .unwrap();
        model.apply_auto_filter(0).unwrap();
        let listed: Vec<String> = model
            .get_auto_filter_column_values(0, 1)
            .unwrap()
            .into_iter()
            .map(|v| v.value)
            .collect();
        // The list of values is the formatted text
        assert_eq!(listed, ["$30.00", "$10.00", "", "$20.00", "$40.00"]);
        visible_rows(&model)
    };
    // A values filter sees the formatted text, not the number
    assert_eq!(
        apply(values(1, &["$10.00", "$40.00"], false)),
        vec![3, 6, 7]
    );
    assert_eq!(apply(values(1, &["10"], false)), Vec::<i32>::new());
    // A condition compares the number
    assert_eq!(
        apply(custom(1, false, &[NumberGreaterThan(10.0)])),
        vec![2, 5, 6]
    );
    assert_eq!(apply(custom(1, false, &[NumberEquals(10.0)])), vec![3, 7]);
    // or the formatted text
    assert_eq!(
        apply(custom(1, false, &[TextEquals("$10.00".to_string())])),
        vec![3, 7]
    );
    assert_eq!(
        apply(custom(1, false, &[TextNotEquals("$10.00".to_string())])),
        vec![2, 4, 5, 6]
    );
    assert_eq!(
        apply(custom(1, false, &[TextEquals("$?0.00".to_string())])),
        vec![2, 3, 5, 6, 7]
    );
}

#[test]
fn filter_numbers_rounded_by_their_format() {
    use FilterCondition::*;
    let apply = |condition: FilterCondition| {
        let mut model = new_empty_model();
        model._set("A1", "Amount");
        // Both are shown as 10
        for (row, number) in [(2, "10"), (3, "9.6")] {
            model._set(&format!("A{row}"), number);
            let mut style = model.get_style_for_cell(0, row, 1).unwrap();
            style.num_fmt = "0".to_string();
            model.set_cell_style(0, row, 1, &style).unwrap();
        }
        model.evaluate();
        assert_eq!(model._get_text("A3"), "10");
        let auto_filter = AutoFilter {
            range: "A1:A3".to_string(),
            sort: None,
            columns: vec![custom(0, false, &[condition])],
        };
        model.set_auto_filter(0, auto_filter).unwrap();
        model.apply_auto_filter(0).unwrap();
        (2..=3)
            .filter(|row| !model.is_row_hidden(0, *row).unwrap())
            .collect::<Vec<i32>>()
    };
    // The conditions with a number look at the number
    assert_eq!(apply(NumberEquals(10.0)), vec![2]);
    assert_eq!(apply(NumberEquals(9.6)), vec![3]);
    assert_eq!(apply(NumberNotEquals(10.0)), vec![3]);
    assert_eq!(apply(NumberGreaterThan(9.7)), vec![2]);
    // The ones with a text look at the text that is shown
    assert_eq!(apply(TextEquals("10".to_string())), vec![2, 3]);
    assert_eq!(apply(TextEquals("9.6".to_string())), Vec::<i32>::new());
}

#[test]
fn filter_booleans_and_errors() {
    use FilterCondition::*;
    // rows:      2       3        4       5    6
    let inputs = ["TRUE", "FALSE", "=1/0", "x", "1"];
    let apply = |column: FilterColumn| apply_to_column(&inputs, column);

    // They are matched by their text
    assert_eq!(apply(values(0, &["TRUE"], false)), vec![2]);
    assert_eq!(apply(values(0, &["false", "#div/0!"], false)), vec![3, 4]);
    assert_eq!(
        apply(custom(0, false, &[TextEquals("true".to_string())])),
        vec![2]
    );
    assert_eq!(
        apply(custom(0, false, &[TextEquals("#DIV/0!".to_string())])),
        vec![4]
    );
    assert_eq!(
        apply(custom(0, false, &[TextEquals("#*".to_string())])),
        vec![4]
    );
    assert_eq!(
        apply(custom(0, false, &[TextNotEquals("#DIV/0!".to_string())])),
        vec![2, 3, 5, 6]
    );
    assert_eq!(
        apply(custom(0, false, &[TextNotEquals("".to_string())])),
        vec![2, 3, 4, 5, 6]
    );

    // Booleans are neither larger nor smaller than a number, nor equal to it
    // rows:      2       3        4    5
    let inputs = ["TRUE", "FALSE", "x", "1"];
    let apply = |column: FilterColumn| apply_to_column(&inputs, column);
    assert_eq!(
        apply(custom(0, false, &[NumberGreaterThanOrEqual(0.0)])),
        vec![5]
    );
    assert_eq!(
        apply(custom(0, false, &[NumberLessThan(0.0)])),
        Vec::<i32>::new()
    );
    assert_eq!(
        apply(custom(0, false, &[NumberNotEquals(1.0)])),
        vec![2, 3, 4]
    );
}

#[test]
fn filter_wildcard_escapes() {
    use FilterCondition::*;
    // rows:      2      3      4      5      6
    let inputs = ["a*b", "axb", "a?b", "a~b", "ab"];
    let apply = |column: FilterColumn| apply_to_column(&inputs, column);

    assert_eq!(
        apply(custom(0, false, &[TextEquals("a*b".to_string())])),
        vec![2, 3, 4, 5, 6]
    );
    assert_eq!(
        apply(custom(0, false, &[TextEquals("a?b".to_string())])),
        vec![2, 3, 4, 5]
    );
    // '~' escapes the wildcards and itself
    assert_eq!(
        apply(custom(0, false, &[TextEquals("a~*b".to_string())])),
        vec![2]
    );
    assert_eq!(
        apply(custom(0, false, &[TextEquals("a~?b".to_string())])),
        vec![4]
    );
    assert_eq!(
        apply(custom(0, false, &[TextEquals("a~~b".to_string())])),
        vec![5]
    );
    assert_eq!(
        apply(custom(0, false, &[TextNotEquals("a~*b".to_string())])),
        vec![3, 4, 5, 6]
    );
    // There are no wildcards in a values filter
    assert_eq!(apply(values(0, &["a*b"], false)), vec![2]);
    assert_eq!(apply(values(0, &["a?b", "a~b"], false)), vec![4, 5]);
}

#[test]
fn range_spellings() {
    let mut model = sample_model();
    let mut canonical = |range: &str| -> Option<String> {
        let auto_filter = AutoFilter {
            range: range.to_string(),
            sort: None,
            columns: vec![],
        };
        model.set_auto_filter(0, auto_filter).ok()?;
        model.get_auto_filter(0).unwrap().map(|f| f.range)
    };
    assert_eq!(canonical("A1:C7"), Some("A1:C7".to_string()));
    assert_eq!(canonical("$A$1:$C$7"), Some("A1:C7".to_string()));
    assert_eq!(canonical("A$1:$C7"), Some("A1:C7".to_string()));
    assert_eq!(canonical("AA10:AB20"), Some("AA10:AB20".to_string()));
    assert_eq!(canonical("B4"), Some("B4:B4".to_string()));
    assert_eq!(
        canonical("A1:XFD1048576"),
        Some("A1:XFD1048576".to_string())
    );
    assert_eq!(canonical("a1:c7"), None);
    assert_eq!(canonical(" A1:C7"), None);
    assert_eq!(canonical("A1 : C7"), None);
    assert_eq!(canonical("Sheet1!A1:C7"), None);
    assert_eq!(canonical("A:C"), None);
    assert_eq!(canonical("1:7"), None);
    assert_eq!(canonical("A0:C7"), None);
    assert_eq!(canonical("A1:C1048577"), None);
    assert_eq!(canonical("A1:XFE7"), None);
    assert_eq!(canonical("A1:C7:D9"), None);
    assert_eq!(canonical(""), None);
}

// The edges of the sheet

#[test]
fn insert_rows_at_the_end_of_the_sheet() {
    let with_range = |range: &str| {
        let mut model = sample_model();
        let auto_filter = AutoFilter {
            range: range.to_string(),
            sort: Some(SortCondition {
                column: 1,
                descending: false,
            }),
            columns: vec![values(0, &["Apple"], false)],
        };
        model.set_auto_filter(0, auto_filter).unwrap();
        model
    };
    // It cannot grow past the last row
    let mut model = with_range("A1:C1048576");
    model.insert_rows(0, 3, 2).unwrap();
    assert_eq!(layout(&model), expect("A1:C1048576", Some(1), &[0]));
    // nor move past it: it shrinks
    let mut model = with_range("A1048570:C1048576");
    model.insert_rows(0, 1, 3).unwrap();
    assert_eq!(layout(&model), expect("A1048573:C1048576", Some(1), &[0]));
    // until only the header is left
    let mut model = with_range("A1048570:C1048576");
    model.insert_rows(0, 1, 6).unwrap();
    assert_eq!(layout(&model), expect("A1048576:C1048576", Some(1), &[0]));
    // If the header falls out of the sheet the filter is removed
    let mut model = with_range("A1048570:C1048576");
    model.insert_rows(0, 1, 7).unwrap();
    assert_eq!(layout(&model), None);
}

#[test]
fn insert_columns_at_the_end_of_the_sheet() {
    let with_range = |range: &str| {
        let mut model = sample_model();
        let auto_filter = AutoFilter {
            range: range.to_string(),
            sort: Some(SortCondition {
                column: 2,
                descending: false,
            }),
            columns: vec![values(0, &["Apple"], false), values(2, &["20"], false)],
        };
        model.set_auto_filter(0, auto_filter).unwrap();
        model
    };
    // It cannot grow past the last column
    let mut model = with_range("A1:XFD7");
    model.insert_columns(0, 2, 2).unwrap();
    assert_eq!(layout(&model), expect("A1:XFD7", Some(4), &[0, 4]));
    // nor move past it: it shrinks, and the filters and the sort condition
    // of the columns that fall out of the sheet are dropped
    let mut model = with_range("XFB20:XFD30");
    model.insert_columns(0, 5, 1).unwrap();
    assert_eq!(layout(&model), expect("XFC20:XFD30", None, &[0]));
    let mut model = with_range("XFB20:XFD30");
    model.insert_columns(0, 5, 2).unwrap();
    assert_eq!(layout(&model), expect("XFD20:XFD30", None, &[0]));
    // If all of it falls out of the sheet the filter is removed
    let mut model = with_range("XFB20:XFD30");
    model.insert_columns(0, 5, 3).unwrap();
    assert_eq!(layout(&model), None);
}

// permute_rows

#[test]
fn permute_rows_checks_the_order() {
    let mut model = sample_model();
    let names = column_a(&model);
    let invalid = Err("Invalid row order".to_string());
    // repeated
    assert_eq!(model.permute_rows(0, 2, 1, 3, &[0, 0, 1, 2, 3, 4]), invalid);
    // out of range
    assert_eq!(model.permute_rows(0, 2, 1, 3, &[0, 1, 2, 3, 4, 6]), invalid);
    assert_eq!(
        model.permute_rows(0, 2, 1, 3, &[-1, 1, 2, 3, 4, 5]),
        invalid
    );
    assert_eq!(
        model.permute_rows(0, 2, 1, 3, &[5, 4, 3, 2, 1, -6]),
        invalid
    );
    // rows and columns out of the sheet
    assert!(model.permute_rows(0, 0, 1, 3, &[1, 0]).is_err());
    assert!(model.permute_rows(0, 1_048_576, 1, 3, &[1, 0]).is_err());
    assert!(model.permute_rows(0, 2, 0, 3, &[1, 0]).is_err());
    assert!(model.permute_rows(0, 2, 1, 16_385, &[1, 0]).is_err());
    assert!(model.permute_rows(0, 2, 3, 1, &[1, 0]).is_err());
    assert!(model.permute_rows(7, 2, 1, 3, &[1, 0]).is_err());
    // Nothing moved
    assert_eq!(column_a(&model), names);

    // An empty order does nothing, wherever it is
    assert_eq!(model.permute_rows(0, 0, 0, 0, &[]), Ok(()));
    assert_eq!(column_a(&model), names);
}

#[test]
fn inverse_row_order_undoes_a_permutation() {
    use crate::autofilters::sort::inverse_row_order;

    assert_eq!(inverse_row_order(&[]), Vec::<i32>::new());
    assert_eq!(inverse_row_order(&[0, 1, 2]), vec![0, 1, 2]);
    assert_eq!(inverse_row_order(&[2, 0, 1]), vec![1, 2, 0]);

    let mut model = sample_model();
    let names = column_a(&model);
    let order = [3, 5, 0, 4, 1, 2];
    model.permute_rows(0, 2, 1, 3, &order).unwrap();
    model.evaluate();
    assert_eq!(
        column_a(&model),
        ["date", "Elder", "banana", "", "Apple", "cherry"]
    );
    // The formulas in the range move like in a copy
    assert_eq!(model._get_formula("C2"), "=B2*2");
    assert_eq!(model._get_text("C2"), "40");

    model
        .permute_rows(0, 2, 1, 3, &inverse_row_order(&order))
        .unwrap();
    model.evaluate();
    assert_eq!(column_a(&model), names);
    assert_eq!(model._get_text("C2"), "60");
}

// Locales

/// A1:C4 with a header and three rows:
///
/// | Amount | Day        | Done  |
/// |    1.5 | 2024-01-15 | TRUE  |
/// |    2.5 | 2024-03-20 | FALSE |
/// |    0.5 | 2023-12-01 | TRUE  |
fn locale_model<'a>() -> Model<'a> {
    let mut model = new_empty_model();
    let rows = [
        ("Amount", "Day", "Done"),
        ("1.5", "2024-01-15", "TRUE"),
        ("2.5", "2024-03-20", "FALSE"),
        ("0.5", "2023-12-01", "TRUE"),
    ];
    for (index, (amount, day, done)) in rows.iter().enumerate() {
        let row = index + 1;
        model._set(&format!("A{row}"), amount);
        model._set(&format!("B{row}"), day);
        model._set(&format!("C{row}"), done);
    }
    model.evaluate();
    model
}

/// The visible rows among rows 2 to `last_row`
fn visible_rows_to(model: &Model, last_row: i32) -> Vec<i32> {
    let worksheet = model.workbook.worksheet(0).unwrap();
    (2..=last_row)
        .filter(|row| !worksheet.is_row_hidden(*row).unwrap())
        .collect()
}

fn locale_filter(columns: Vec<FilterColumn>) -> AutoFilter {
    AutoFilter {
        range: "A1:C4".to_string(),
        sort: None,
        columns,
    }
}

fn column_filter(model: &Model, column: i32) -> Filter {
    let auto_filter = model.get_auto_filter(0).unwrap().unwrap();
    let column = auto_filter.columns.iter().find(|c| c.column == column);
    column.unwrap().filter.clone()
}

#[test]
fn conditions_do_not_depend_on_the_locale() {
    use FilterCondition::*;
    let mut model = locale_model();
    let jan_first = match model.parse_auto_filter_number("1/1/2024") {
        Some(FilterNumber::Date(date)) => date,
        other => panic!("not a date: {other:?}"),
    };
    let columns = vec![
        custom(0, false, &[NumberGreaterThan(1.2)]),
        custom(1, false, &[DateGreaterThanOrEqual(jan_first)]),
    ];
    model.set_auto_filter(0, locale_filter(columns)).unwrap();
    model.apply_auto_filter(0).unwrap();
    assert_eq!(visible_rows_to(&model, 4), vec![2, 3]);
    assert_eq!(model.format_auto_filter_number(1.2), "1.2");
    assert_eq!(model.format_auto_filter_date(jan_first), "1/1/2024");

    model.set_locale("de").unwrap();
    assert_eq!(model._get_text("A2"), "1,5");
    model.apply_auto_filter(0).unwrap();
    assert_eq!(visible_rows_to(&model, 4), vec![2, 3]);
    // They are shown, and typed, in the new locale
    assert_eq!(model.format_auto_filter_number(1.2), "1,2");
    assert_eq!(model.format_auto_filter_date(jan_first), "01.01.2024");
    assert_eq!(
        model.parse_auto_filter_number("1,2"),
        Some(FilterNumber::Number(1.2))
    );
    assert_eq!(
        model.parse_auto_filter_number("1.1.2024"),
        Some(FilterNumber::Date(jan_first))
    );
}

#[test]
fn date_conditions_filter_like_number_conditions() {
    use FilterCondition::*;
    // rows:      2             3             4      5
    let inputs = ["2024-01-15", "2024-03-20", "45306", "x"];
    let day = 45306.0;
    let apply =
        |condition: FilterCondition| apply_to_column(&inputs, custom(0, false, &[condition]));
    let pairs = [
        (DateEquals(day), NumberEquals(day), vec![2, 4]),
        (DateNotEquals(day), NumberNotEquals(day), vec![3, 5]),
        (DateGreaterThan(day), NumberGreaterThan(day), vec![3]),
        (
            DateGreaterThanOrEqual(day),
            NumberGreaterThanOrEqual(day),
            vec![2, 3, 4],
        ),
        (
            DateLessThan(day + 1.0),
            NumberLessThan(day + 1.0),
            vec![2, 4],
        ),
        (
            DateLessThanOrEqual(day),
            NumberLessThanOrEqual(day),
            vec![2, 4],
        ),
    ];
    for (date, number, rows) in pairs {
        assert_eq!(date.number(), number.number());
        assert_eq!(apply(date), rows);
        assert_eq!(apply(number), rows);
    }
    assert_eq!(TextEquals("x".to_string()).number(), None);
}

#[test]
fn parse_and_format_condition_numbers() {
    use FilterNumber::*;
    let mut model = locale_model();
    let parse = |model: &Model, text: &str| model.parse_auto_filter_number(text);
    let day = 45306.0;
    assert_eq!(parse(&model, "2024-01-15"), Some(Date(day)));
    assert_eq!(parse(&model, "1/15/2024"), Some(Date(day)));
    assert_eq!(parse(&model, "1/15/24"), Some(Date(day)));
    assert_eq!(parse(&model, "45306"), Some(Number(day)));
    assert_eq!(parse(&model, " 1.5 "), Some(Number(1.5)));
    assert_eq!(parse(&model, "1,234.5"), Some(Number(1234.5)));
    assert_eq!(parse(&model, "50%"), Some(Number(0.5)));
    assert_eq!(parse(&model, "$3"), Some(Number(3.0)));
    assert_eq!(parse(&model, "-2"), Some(Number(-2.0)));
    assert_eq!(parse(&model, "apple"), None);
    assert_eq!(parse(&model, "1*"), None);
    assert_eq!(parse(&model, ""), None);

    // A date is shown as a date, whatever the cells of the column are
    assert_eq!(model.format_auto_filter_date(day), "1/15/2024");
    // unless it is not a day
    assert_eq!(model.format_auto_filter_date(1.5), "1.5");
    assert_eq!(model.format_auto_filter_date(1e9), "1000000000");
    // A number is shown as a number
    assert_eq!(model.format_auto_filter_number(day), "45306");
    assert_eq!(model.format_auto_filter_number(1.5), "1.5");
    // with all its digits
    let long = 1.234567890123;
    assert_eq!(model.format_auto_filter_number(long), "1.234567890123");
    assert_eq!(parse(&model, "1.234567890123"), Some(Number(long)));

    model.set_locale("de").unwrap();
    assert_eq!(parse(&model, "1,5"), Some(Number(1.5)));
    assert_eq!(parse(&model, "1.234,5"), Some(Number(1234.5)));
    assert_eq!(parse(&model, "15.01.2024"), Some(Date(day)));
    assert_eq!(model.format_auto_filter_date(day), "15.01.2024");
    assert_eq!(model.format_auto_filter_number(long), "1,234567890123");

    // What is shown reads back as the same value in all the locales
    for locale in ["en", "en-GB", "de", "es", "fr", "it"] {
        model.set_locale(locale).unwrap();
        for value in [day, 1.0, 36526.0, 60000.0] {
            let text = model.format_auto_filter_date(value);
            assert_eq!(parse(&model, &text), Some(Date(value)), "{locale}: {text}");
        }
        for value in [day, 1.5, -0.001, long, 1e21, 1234567.891] {
            let text = model.format_auto_filter_number(value);
            assert_eq!(
                parse(&model, &text),
                Some(Number(value)),
                "{locale}: {text}"
            );
        }
    }
}

#[test]
fn conditions_need_finite_numbers() {
    use FilterCondition::*;
    let mut model = locale_model();
    for condition in [NumberGreaterThan(f64::NAN), NumberEquals(f64::INFINITY)] {
        let columns = vec![custom(0, false, &[condition])];
        assert!(model.set_auto_filter(0, locale_filter(columns)).is_err());
    }
}

#[test]
fn values_filters_follow_the_locale() {
    let mut model = locale_model();
    for row in 2..=4 {
        let mut style = model.get_style_for_cell(0, row, 2).unwrap();
        style.num_fmt = "d-mmmm-yyyy".to_string();
        model.set_cell_style(0, row, 2, &style).unwrap();
    }
    let day = model._get_text("B3");
    assert_eq!(day, "20-March-2024");
    let columns = vec![
        // "9" is not in the column
        values(0, &["1.5", "2.5", "9"], false),
        values(1, &[&day], true),
        values(2, &["false"], false),
    ];
    model.set_auto_filter(0, locale_filter(columns)).unwrap();
    model.apply_auto_filter(0).unwrap();
    assert_eq!(visible_rows_to(&model, 4), vec![3]);

    model.set_locale("de").unwrap();
    let day_de = model._get_text("B3");
    assert_eq!(day_de, "20-März-2024");
    assert_eq!(
        column_filter(&model, 0),
        Filter::Values {
            values: vec!["1,5".to_string(), "2,5".to_string(), "9".to_string()],
            blanks: false
        }
    );
    assert_eq!(
        column_filter(&model, 1),
        Filter::Values {
            values: vec![day_de],
            blanks: true
        }
    );
    // Applying them again shows the same rows
    model.apply_auto_filter(0).unwrap();
    assert_eq!(visible_rows_to(&model, 4), vec![3]);

    // The booleans are written in the language
    model.set_language("es").unwrap();
    assert_eq!(model._get_text("C3"), "FALSO");
    assert_eq!(
        column_filter(&model, 2),
        Filter::Values {
            values: vec!["FALSO".to_string()],
            blanks: false
        }
    );
    model.apply_auto_filter(0).unwrap();
    assert_eq!(visible_rows_to(&model, 4), vec![3]);

    // and back
    model.set_language("en").unwrap();
    model.set_locale("en").unwrap();
    assert_eq!(
        column_filter(&model, 0),
        Filter::Values {
            values: vec!["1.5".to_string(), "2.5".to_string(), "9".to_string()],
            blanks: false
        }
    );
    assert_eq!(
        column_filter(&model, 2),
        Filter::Values {
            values: vec!["FALSE".to_string()],
            blanks: false
        }
    );
}
