// ECMA-376-1:2016 section 18.3.1.2 autoFilter (AutoFilter Settings)
//
// <autoFilter ref="B4:L28">
//   <filterColumn colId="3">
//     <filters blank="1"><filter val="Denmark"/><filter val="France"/></filters>
//   </filterColumn>
//   <filterColumn colId="10">
//     <customFilters and="1">
//       <customFilter operator="greaterThan" val="46327"/>
//       <customFilter operator="lessThan" val="46356"/>
//     </customFilters>
//   </filterColumn>
//   <sortState ref="B5:L28">
//     <sortCondition descending="1" ref="G4:G28"/>
//   </sortState>
// </autoFilter>

use ironcalc_base::{
    autofilters::types::{AutoFilter, Filter, FilterColumn, FilterCondition, SortCondition},
    expressions::utils::parse_reference_a1,
    formatter::lexer::is_likely_date_number_format,
    number_format::get_num_fmt,
    types::{Cell, FormulaValue, SpillValue, Styles, Worksheet},
};

use crate::error::XlsxError;

use super::util::{get_attribute, get_bool_false};
use super::xml::XmlNode;

fn child<'a>(node: &'a XmlNode, name: &str) -> Option<&'a XmlNode> {
    node.children().find(|n| n.has_tag_name(name))
}

/// Returns the first and last column of a range like "B4:L28" (or a single cell like "B4")
fn range_columns(range: &str) -> Option<(i32, i32)> {
    let (left, right) = match range.split_once(':') {
        Some((left, right)) => (left, right),
        None => (range, range),
    };
    let left = parse_reference_a1(left)?;
    let right = parse_reference_a1(right)?;
    if left.column > right.column || left.row > right.row {
        return None;
    }
    Some((left.column, right.column))
}

/// Numbers are written the same way in all locales
fn parse_number(value: &str) -> Option<f64> {
    value.trim().parse::<f64>().ok().filter(|n| n.is_finite())
}

/// Returns `None` if the condition is not supported by IronCalc: a text can only
/// be equal or not equal, there are no texts greater or less than another.
/// "equal" and "notEqual" compare the text of the cell, also if the value
/// is a number.
fn parse_condition(operator: &str, value: &str) -> Result<Option<FilterCondition>, XlsxError> {
    let number = parse_number(value);
    Ok(match operator {
        "equal" => Some(FilterCondition::TextEquals(value.to_string())),
        "notEqual" => Some(FilterCondition::TextNotEquals(value.to_string())),
        "greaterThan" => number.map(FilterCondition::NumberGreaterThan),
        "greaterThanOrEqual" => number.map(FilterCondition::NumberGreaterThanOrEqual),
        "lessThan" => number.map(FilterCondition::NumberLessThan),
        "lessThanOrEqual" => number.map(FilterCondition::NumberLessThanOrEqual),
        other => return Err(XlsxError::Xml(format!("Unknown filter operator: {other}"))),
    })
}

fn single_condition(condition: FilterCondition) -> Filter {
    Filter::Custom {
        and: false,
        conditions: vec![condition],
    }
}

/// Parses the criteria of a `filterColumn`.
/// Returns `None` if the column has no criteria or they are not supported by IronCalc:
///  * Value lists with date groups (`dateGroupItem`)
///  * Color and icon filters
///  * Dynamic filters other than above/below average
///  * Conditions with a text greater or less than another
fn parse_filter(filter_column: &XmlNode) -> Result<Option<Filter>, XlsxError> {
    for node in filter_column.children() {
        match node.tag_name() {
            "filters" => {
                if child(node, "dateGroupItem").is_some() {
                    return Ok(None);
                }
                let mut values = Vec::new();
                for filter in node.children().filter(|n| n.has_tag_name("filter")) {
                    values.push(get_attribute(filter, "val")?.to_string());
                }
                return Ok(Some(Filter::Values {
                    values,
                    blanks: get_bool_false(node, "blank"),
                }));
            }
            "customFilters" => {
                let mut conditions = Vec::new();
                for filter in node.children().filter(|n| n.has_tag_name("customFilter")) {
                    let operator = filter.attribute("operator").unwrap_or("equal");
                    let value = filter.attribute("val").unwrap_or("");
                    match parse_condition(operator, value)? {
                        Some(condition) => conditions.push(condition),
                        None => return Ok(None),
                    }
                }
                if conditions.is_empty() {
                    return Ok(None);
                }
                let and = get_bool_false(node, "and");
                // "equal" compares texts: a number that is equal to another is
                // written as not less and not greater than it
                if let [FilterCondition::NumberGreaterThanOrEqual(low), FilterCondition::NumberLessThanOrEqual(high)] =
                    conditions.as_slice()
                {
                    if and && low == high {
                        return Ok(Some(single_condition(FilterCondition::NumberEquals(*low))));
                    }
                }
                return Ok(Some(Filter::Custom { and, conditions }));
            }
            // Excel stores the value that was computed when the filter was applied.
            // Since our filters are not live either that is all we need.
            "dynamicFilter" => {
                let number = node.attribute("val").and_then(parse_number);
                let condition = match node.attribute("type") {
                    Some("aboveAverage") => number.map(FilterCondition::NumberGreaterThan),
                    Some("belowAverage") => number.map(FilterCondition::NumberLessThan),
                    _ => None,
                };
                return Ok(condition.map(single_condition));
            }
            "top10" => {
                // `top` defaults to true
                let number = node.attribute("filterVal").and_then(parse_number);
                let condition = match node.attribute("top") {
                    Some("0") | Some("false") => number.map(FilterCondition::NumberLessThanOrEqual),
                    _ => number.map(FilterCondition::NumberGreaterThanOrEqual),
                };
                return Ok(condition.map(single_condition));
            }
            _ => {}
        }
    }
    Ok(None)
}

/// Parses the first sort condition by value of the `sortState`, if any.
/// Sorting by cell color, font color or icon is not supported.
fn parse_sort(auto_filter: &XmlNode, first_column: i32, last_column: i32) -> Option<SortCondition> {
    let condition = child(auto_filter, "sortState")?
        .children()
        .find(|n| n.has_tag_name("sortCondition"))?;
    if !matches!(condition.attribute("sortBy"), None | Some("value")) {
        return None;
    }
    let (column, _) = range_columns(condition.attribute("ref")?)?;
    if column < first_column || column > last_column {
        return None;
    }
    Some(SortCondition {
        column: column - first_column,
        descending: get_bool_false(condition, "descending"),
    })
}

pub(super) fn load_auto_filter(ws: &XmlNode) -> Result<Option<AutoFilter>, XlsxError> {
    let node = match child(ws, "autoFilter") {
        Some(node) => node,
        None => return Ok(None),
    };
    let range = get_attribute(node, "ref")?.replace('$', "");
    let (first_column, last_column) = range_columns(&range)
        .ok_or_else(|| XlsxError::Xml(format!("Invalid autoFilter range: {range}")))?;

    let mut columns: Vec<FilterColumn> = Vec::new();
    for filter_column in node.children().filter(|n| n.has_tag_name("filterColumn")) {
        let column = get_attribute(filter_column, "colId")?.parse::<i32>()?;
        if column < 0 || column > last_column - first_column {
            continue;
        }
        if columns.iter().any(|c| c.column == column) {
            continue;
        }
        if let Some(filter) = parse_filter(filter_column)? {
            columns.push(FilterColumn { column, filter });
        }
    }

    Ok(Some(AutoFilter {
        sort: parse_sort(node, first_column, last_column),
        range,
        columns,
    }))
}

fn is_number(cell: &Cell) -> bool {
    matches!(
        cell,
        Cell::NumberCell { .. }
            | Cell::CellFormula {
                v: FormulaValue::Number(_),
                ..
            }
            | Cell::ArrayFormula {
                v: FormulaValue::Number(_),
                ..
            }
            | Cell::SpillCell {
                v: SpillValue::Number(_),
                ..
            }
    )
}

/// Whether the first number in the data rows of a column of the autofilter has
/// a date format
fn is_date_column(worksheet: &Worksheet, styles: &Styles, range: &str, column: i32) -> bool {
    let (left, right) = match range.split_once(':') {
        Some((left, right)) => (left, right),
        None => (range, range),
    };
    let (left, right) = match (parse_reference_a1(left), parse_reference_a1(right)) {
        (Some(left), Some(right)) => (left, right),
        _ => return false,
    };
    for row in left.row + 1..=right.row {
        let cell = match worksheet.cell(row, left.column + column) {
            Some(cell) if is_number(&cell) => cell,
            _ => continue,
        };
        let format = usize::try_from(cell.get_style())
            .ok()
            .and_then(|index| styles.cell_xfs.get(index))
            .map(|xf| get_num_fmt(xf.num_fmt_id, &styles.num_fmts));
        return format.is_some_and(|format| is_likely_date_number_format(&format));
    }
    false
}

fn number_to_date(condition: &FilterCondition) -> FilterCondition {
    use FilterCondition::*;
    match condition {
        NumberEquals(n) => DateEquals(*n),
        NumberNotEquals(n) => DateNotEquals(*n),
        NumberGreaterThan(n) => DateGreaterThan(*n),
        NumberGreaterThanOrEqual(n) => DateGreaterThanOrEqual(*n),
        NumberLessThan(n) => DateLessThan(*n),
        NumberLessThanOrEqual(n) => DateLessThanOrEqual(*n),
        other => other.clone(),
    }
}

/// A file does not tell the conditions with a date from the ones with a number:
/// both are a number, the date is its serial number. We take the ones in a
/// column of dates as dates, so that they are shown to the user as dates.
pub(super) fn set_date_conditions(worksheet: &mut Worksheet, styles: &Styles) {
    let auto_filter = match &worksheet.auto_filter {
        Some(auto_filter) => auto_filter,
        None => return,
    };
    let date_columns: Vec<i32> = auto_filter
        .columns
        .iter()
        .filter(|c| matches!(c.filter, Filter::Custom { .. }))
        .map(|c| c.column)
        .filter(|column| is_date_column(worksheet, styles, &auto_filter.range, *column))
        .collect();
    let columns = match &mut worksheet.auto_filter {
        Some(auto_filter) => &mut auto_filter.columns,
        None => return,
    };
    for column in columns {
        if let Filter::Custom { conditions, .. } = &mut column.filter {
            if date_columns.contains(&column.column) {
                *conditions = conditions.iter().map(number_to_date).collect();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    fn load(xml: &str) -> Option<AutoFilter> {
        let ws = XmlNode::parse_str(&format!("<worksheet>{xml}</worksheet>")).unwrap();
        load_auto_filter(&ws).unwrap()
    }

    #[test]
    fn no_auto_filter() {
        assert_eq!(load("<sheetData/>"), None);
    }

    #[test]
    fn values_custom_and_sort() {
        let auto_filter = load(
            r#"<autoFilter ref="B4:L28">
                <filterColumn colId="3">
                  <filters blank="1"><filter val="Denmark"/><filter val="France"/></filters>
                </filterColumn>
                <filterColumn colId="10">
                  <customFilters and="1">
                    <customFilter operator="greaterThan" val="46327"/>
                    <customFilter operator="lessThan" val="46356"/>
                  </customFilters>
                </filterColumn>
                <sortState ref="B5:L28"><sortCondition descending="1" ref="G4:G28"/></sortState>
              </autoFilter>"#,
        )
        .unwrap();
        assert_eq!(
            auto_filter,
            AutoFilter {
                range: "B4:L28".to_string(),
                sort: Some(SortCondition {
                    column: 5,
                    descending: true
                }),
                columns: vec![
                    FilterColumn {
                        column: 3,
                        filter: Filter::Values {
                            values: vec!["Denmark".to_string(), "France".to_string()],
                            blanks: true
                        }
                    },
                    FilterColumn {
                        column: 10,
                        filter: Filter::Custom {
                            and: true,
                            conditions: vec![
                                FilterCondition::NumberGreaterThan(46327.0),
                                FilterCondition::NumberLessThan(46356.0),
                            ]
                        }
                    }
                ]
            }
        );
    }

    #[test]
    fn computed_filters_become_custom() {
        let auto_filter = load(
            r#"<autoFilter ref="A1:K25">
                <filterColumn colId="3"><customFilters><customFilter val="*e*"/></customFilters></filterColumn>
                <filterColumn colId="5"><dynamicFilter type="aboveAverage" val="60743.75"/></filterColumn>
                <filterColumn colId="6"><top10 top="0" val="3" filterVal="12"/></filterColumn>
              </autoFilter>"#,
        )
        .unwrap();
        assert_eq!(auto_filter.sort, None);
        assert_eq!(
            auto_filter.columns,
            vec![
                FilterColumn {
                    column: 3,
                    filter: single_condition(FilterCondition::TextEquals("*e*".to_string()))
                },
                FilterColumn {
                    column: 5,
                    filter: single_condition(FilterCondition::NumberGreaterThan(60743.75))
                },
                FilterColumn {
                    column: 6,
                    filter: single_condition(FilterCondition::NumberLessThanOrEqual(12.0))
                },
            ]
        );
    }

    #[test]
    fn unsupported_criteria_are_dropped() {
        let auto_filter = load(
            r#"<autoFilter ref="$A$5:$L$29">
                <filterColumn colId="0"><colorFilter dxfId="0"/></filterColumn>
                <filterColumn colId="1"><dynamicFilter type="today"/></filterColumn>
                <filterColumn colId="2">
                  <filters><dateGroupItem year="2026" dateTimeGrouping="year"/></filters>
                </filterColumn>
                <filterColumn colId="3" hiddenButton="1"/>
                <filterColumn colId="4">
                  <customFilters and="1">
                    <customFilter operator="greaterThan" val="a"/>
                    <customFilter operator="lessThan" val="5"/>
                  </customFilters>
                </filterColumn>
                <filterColumn colId="40"><filters><filter val="a"/></filters></filterColumn>
                <sortState ref="A6:L29"><sortCondition sortBy="cellColor" ref="L5:L29" dxfId="1"/></sortState>
              </autoFilter>"#,
        )
        .unwrap();
        assert_eq!(
            auto_filter,
            AutoFilter {
                range: "A5:L29".to_string(),
                sort: None,
                columns: vec![]
            }
        );
    }

    #[test]
    fn a_number_between_itself_and_itself_is_equal() {
        let conditions = |and: &str, low: &str, high: &str| {
            let auto_filter = load(&format!(
                r#"<autoFilter ref="A1:D9">
                    <filterColumn colId="0">
                      <customFilters{and}>
                        <customFilter operator="greaterThanOrEqual" val="{low}"/>
                        <customFilter operator="lessThanOrEqual" val="{high}"/>
                      </customFilters>
                    </filterColumn>
                  </autoFilter>"#
            ))
            .unwrap();
            auto_filter.columns[0].filter.clone()
        };
        assert_eq!(
            conditions(" and=\"1\"", "1.5", "1.5"),
            single_condition(FilterCondition::NumberEquals(1.5))
        );
        assert_eq!(
            conditions(" and=\"1\"", "1.5", "2"),
            Filter::Custom {
                and: true,
                conditions: vec![
                    FilterCondition::NumberGreaterThanOrEqual(1.5),
                    FilterCondition::NumberLessThanOrEqual(2.0)
                ]
            }
        );
        // Any of the two is all the numbers
        assert_eq!(
            conditions("", "1.5", "1.5"),
            Filter::Custom {
                and: false,
                conditions: vec![
                    FilterCondition::NumberGreaterThanOrEqual(1.5),
                    FilterCondition::NumberLessThanOrEqual(1.5)
                ]
            }
        );
    }

    #[test]
    fn equal_conditions_are_texts() {
        let auto_filter = load(
            r#"<autoFilter ref="A1:D9">
                <filterColumn colId="0">
                  <customFilters>
                    <customFilter val=" 1.5 "/>
                    <customFilter operator="notEqual" val="-2e3"/>
                  </customFilters>
                </filterColumn>
                <filterColumn colId="1">
                  <customFilters>
                    <customFilter val="1,5"/>
                    <customFilter operator="notEqual" val=" "/>
                  </customFilters>
                </filterColumn>
                <filterColumn colId="2">
                  <customFilters><customFilter operator="greaterThanOrEqual" val="45306"/></customFilters>
                </filterColumn>
                <filterColumn colId="3"><customFilters><customFilter val="inf"/></customFilters></filterColumn>
              </autoFilter>"#,
        )
        .unwrap();
        let conditions: Vec<Vec<FilterCondition>> = auto_filter
            .columns
            .into_iter()
            .map(|c| match c.filter {
                Filter::Custom { conditions, .. } => conditions,
                Filter::Values { .. } => vec![],
            })
            .collect();
        assert_eq!(
            conditions,
            vec![
                vec![
                    FilterCondition::TextEquals(" 1.5 ".to_string()),
                    FilterCondition::TextNotEquals("-2e3".to_string())
                ],
                vec![
                    FilterCondition::TextEquals("1,5".to_string()),
                    FilterCondition::TextNotEquals(" ".to_string())
                ],
                vec![FilterCondition::NumberGreaterThanOrEqual(45306.0)],
                vec![FilterCondition::TextEquals("inf".to_string())],
            ]
        );
    }
}
