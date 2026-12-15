#![allow(clippy::unwrap_used)]
#![allow(clippy::panic)]

use ironcalc::{
    export::save_xlsx_to_writer, import::load_from_xlsx, import::load_from_xlsx_bytes_cached,
};
use ironcalc_base::autofilters::types::{
    AutoFilter, Filter, FilterColumn, FilterCondition, FilterOperator, SortCondition,
};
use std::io::{Cursor, Read};

fn values(values: &[&str]) -> Filter {
    Filter::Values {
        values: values.iter().map(|s| s.to_string()).collect(),
        blanks: false,
    }
}

fn condition(operator: FilterOperator, value: &str) -> FilterCondition {
    FilterCondition {
        operator,
        value: value.to_string(),
    }
}

fn expected() -> Vec<AutoFilter> {
    vec![
        AutoFilter {
            range: "A1:K25".to_string(),
            sort: Some(SortCondition {
                column: 9,
                descending: true,
            }),
            columns: vec![FilterColumn {
                column: 7,
                filter: values(&["TRUE"]),
            }],
        },
        AutoFilter {
            range: "B4:L28".to_string(),
            sort: Some(SortCondition {
                column: 5,
                descending: true,
            }),
            columns: vec![
                FilterColumn {
                    column: 3,
                    filter: values(&[
                        "Denmark", "France", "Germany", "Italy", "Poland", "Spain", "Sweden", "UK",
                    ]),
                },
                FilterColumn {
                    column: 10,
                    filter: Filter::Custom {
                        and: true,
                        conditions: vec![
                            condition(FilterOperator::GreaterThan, "46327"),
                            condition(FilterOperator::LessThan, "46356"),
                        ],
                    },
                },
            ],
        },
        // Sorted by cell color, that is not supported
        AutoFilter {
            range: "A5:L29".to_string(),
            sort: None,
            columns: vec![],
        },
        AutoFilter {
            range: "A1:K25".to_string(),
            sort: Some(SortCondition {
                column: 1,
                descending: true,
            }),
            columns: vec![
                // contains "e"
                FilterColumn {
                    column: 3,
                    filter: Filter::Custom {
                        and: false,
                        conditions: vec![condition(FilterOperator::Equal, "*e*")],
                    },
                },
                // above average
                FilterColumn {
                    column: 5,
                    filter: Filter::Custom {
                        and: false,
                        conditions: vec![condition(FilterOperator::GreaterThan, "60743.75")],
                    },
                },
            ],
        },
    ]
}

#[test]
fn test_auto_filter_import() {
    let model = load_from_xlsx("tests/filters.xlsx", "en", "UTC", "en").unwrap();
    let auto_filters: Vec<AutoFilter> = model
        .workbook
        .worksheets
        .iter()
        .map(|ws| ws.auto_filter.clone().unwrap())
        .collect();
    assert_eq!(auto_filters, expected());
}

#[test]
fn test_auto_filter_roundtrip() {
    let model = load_from_xlsx("tests/filters.xlsx", "en", "UTC", "en").unwrap();
    let bytes = save_xlsx_to_writer(&model, Cursor::new(Vec::new()))
        .unwrap()
        .into_inner();
    let workbook = load_from_xlsx_bytes_cached(&bytes, "filters", "en", "UTC").unwrap();
    let auto_filters: Vec<AutoFilter> = workbook
        .worksheets
        .iter()
        .map(|ws| ws.auto_filter.clone().unwrap())
        .collect();
    assert_eq!(auto_filters, expected());

    // The hidden rows survive
    let hidden_rows = |sheet: usize| {
        workbook.worksheets[sheet]
            .rows
            .iter()
            .filter(|r| r.hidden)
            .count()
    };
    assert_eq!(
        [
            hidden_rows(0),
            hidden_rows(1),
            hidden_rows(2),
            hidden_rows(3)
        ],
        [4, 11, 0, 20]
    );
    // The hidden defined names with the ranges are not in the model, but they are exported
    assert!(workbook
        .defined_names
        .iter()
        .all(|d| d.name != "_xlnm._FilterDatabase"));
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    let mut workbook_xml = String::new();
    archive
        .by_name("xl/workbook.xml")
        .unwrap()
        .read_to_string(&mut workbook_xml)
        .unwrap();
    for (index, range) in [
        "Sheet1!$A$1:$K$25",
        "Sheet2!$B$4:$L$28",
        "Sheet3!$A$5:$L$29",
        "Sheet4!$A$1:$K$25",
    ]
    .iter()
    .enumerate()
    {
        assert!(workbook_xml.contains(&format!(
            "<definedName name=\"_xlnm._FilterDatabase\" localSheetId=\"{index}\" hidden=\"1\">{range}</definedName>"
        )));
    }
    assert_eq!(workbook_xml.matches("_xlnm._FilterDatabase").count(), 4);
}

#[test]
fn test_auto_filter_export_empty_and_too_many_conditions() {
    let mut model = load_from_xlsx("tests/filters.xlsx", "en", "UTC", "en").unwrap();
    // No autofilter in the first sheet
    model.workbook.worksheets[0].auto_filter = None;
    // Three conditions cannot be expressed in Excel, the criteria of the column are dropped
    model.workbook.worksheets[1].auto_filter = Some(AutoFilter {
        range: "B4:L28".to_string(),
        sort: None,
        columns: vec![
            FilterColumn {
                column: 2,
                filter: Filter::Custom {
                    and: false,
                    conditions: vec![
                        condition(FilterOperator::Equal, "a"),
                        condition(FilterOperator::Equal, "b"),
                        condition(FilterOperator::NotEqual, "<&\">"),
                    ],
                },
            },
            FilterColumn {
                column: 0,
                filter: Filter::Values {
                    values: vec!["<&\">".to_string()],
                    blanks: true,
                },
            },
        ],
    });
    let bytes = save_xlsx_to_writer(&model, Cursor::new(Vec::new()))
        .unwrap()
        .into_inner();
    let workbook = load_from_xlsx_bytes_cached(&bytes, "filters", "en", "UTC").unwrap();
    assert_eq!(workbook.worksheets[0].auto_filter, None);
    assert_eq!(
        workbook.worksheets[1].auto_filter,
        Some(AutoFilter {
            range: "B4:L28".to_string(),
            sort: None,
            columns: vec![FilterColumn {
                column: 0,
                filter: Filter::Values {
                    values: vec!["<&\">".to_string()],
                    blanks: true,
                },
            }],
        })
    );
}
