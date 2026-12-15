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
    autofilters::types::{
        AutoFilter, Filter, FilterColumn, FilterCondition, FilterOperator, SortCondition,
    },
    expressions::utils::parse_reference_a1,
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

fn parse_operator(operator: &str) -> Result<FilterOperator, XlsxError> {
    match operator {
        "equal" => Ok(FilterOperator::Equal),
        "notEqual" => Ok(FilterOperator::NotEqual),
        "greaterThan" => Ok(FilterOperator::GreaterThan),
        "greaterThanOrEqual" => Ok(FilterOperator::GreaterThanOrEqual),
        "lessThan" => Ok(FilterOperator::LessThan),
        "lessThanOrEqual" => Ok(FilterOperator::LessThanOrEqual),
        other => Err(XlsxError::Xml(format!("Unknown filter operator: {other}"))),
    }
}

fn single_condition(operator: FilterOperator, value: &str) -> Filter {
    Filter::Custom {
        and: false,
        conditions: vec![FilterCondition {
            operator,
            value: value.to_string(),
        }],
    }
}

/// Parses the criteria of a `filterColumn`.
/// Returns `None` if the column has no criteria or they are not supported by IronCalc:
///  * Value lists with date groups (`dateGroupItem`)
///  * Color and icon filters
///  * Dynamic filters other than above/below average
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
                    conditions.push(FilterCondition {
                        operator: parse_operator(filter.attribute("operator").unwrap_or("equal"))?,
                        value: filter.attribute("val").unwrap_or("").to_string(),
                    });
                }
                if conditions.is_empty() {
                    return Ok(None);
                }
                return Ok(Some(Filter::Custom {
                    and: get_bool_false(node, "and"),
                    conditions,
                }));
            }
            // Excel stores the value that was computed when the filter was applied.
            // Since our filters are not live either that is all we need.
            "dynamicFilter" => {
                let operator = match node.attribute("type") {
                    Some("aboveAverage") => FilterOperator::GreaterThan,
                    Some("belowAverage") => FilterOperator::LessThan,
                    _ => return Ok(None),
                };
                return Ok(node.attribute("val").map(|v| single_condition(operator, v)));
            }
            "top10" => {
                // `top` defaults to true
                let operator = match node.attribute("top") {
                    Some("0") | Some("false") => FilterOperator::LessThanOrEqual,
                    _ => FilterOperator::GreaterThanOrEqual,
                };
                return Ok(node
                    .attribute("filterVal")
                    .map(|v| single_condition(operator, v)));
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
                                FilterCondition {
                                    operator: FilterOperator::GreaterThan,
                                    value: "46327".to_string()
                                },
                                FilterCondition {
                                    operator: FilterOperator::LessThan,
                                    value: "46356".to_string()
                                },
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
                    filter: single_condition(FilterOperator::Equal, "*e*")
                },
                FilterColumn {
                    column: 5,
                    filter: single_condition(FilterOperator::GreaterThan, "60743.75")
                },
                FilterColumn {
                    column: 6,
                    filter: single_condition(FilterOperator::LessThanOrEqual, "12")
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
}
