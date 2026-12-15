use ironcalc_base::{
    autofilters::types::{AutoFilter, Filter, FilterOperator},
    expressions::utils::{number_to_column, parse_reference_a1},
};

use super::escape::escape_xml;

fn operator_name(operator: &FilterOperator) -> &'static str {
    match operator {
        FilterOperator::Equal => "equal",
        FilterOperator::NotEqual => "notEqual",
        FilterOperator::GreaterThan => "greaterThan",
        FilterOperator::GreaterThanOrEqual => "greaterThanOrEqual",
        FilterOperator::LessThan => "lessThan",
        FilterOperator::LessThanOrEqual => "lessThanOrEqual",
    }
}

/// Returns the criteria of a column or `None` if they cannot be expressed in an xlsx file.
/// Excel allows at most two custom conditions per column.
fn get_filter_xml(filter: &Filter) -> Option<String> {
    match filter {
        Filter::Values { values, blanks } => {
            let blank = if *blanks { " blank=\"1\"" } else { "" };
            let filters: String = values
                .iter()
                .map(|v| format!("<filter val=\"{}\"/>", escape_xml(v)))
                .collect();
            Some(format!("<filters{blank}>{filters}</filters>"))
        }
        Filter::Custom { and, conditions } => {
            if conditions.is_empty() || conditions.len() > 2 {
                return None;
            }
            let and = if *and { " and=\"1\"" } else { "" };
            let filters: String = conditions
                .iter()
                .map(|c| {
                    // "equal" is the default
                    let operator = match c.operator {
                        FilterOperator::Equal => String::new(),
                        _ => format!(" operator=\"{}\"", operator_name(&c.operator)),
                    };
                    format!("<customFilter{operator} val=\"{}\"/>", escape_xml(&c.value))
                })
                .collect();
            Some(format!("<customFilters{and}>{filters}</customFilters>"))
        }
    }
}

/// The `sortState` of the autofilter. Its range are the data rows (without the header)
/// and the range of the condition is the full column, including the header
fn get_sort_state_xml(auto_filter: &AutoFilter) -> Option<String> {
    let sort = auto_filter.sort.as_ref()?;
    let (left, right) = auto_filter.range.split_once(':')?;
    let left = parse_reference_a1(left)?;
    let right = parse_reference_a1(right)?;
    let column = left.column + sort.column;
    if left.row >= right.row || sort.column < 0 || column > right.column {
        return None;
    }
    let first_column = number_to_column(left.column)?;
    let last_column = number_to_column(right.column)?;
    let sort_column = number_to_column(column)?;
    let descending = if sort.descending {
        " descending=\"1\""
    } else {
        ""
    };
    Some(format!(
        "<sortState ref=\"{first_column}{data_row}:{last_column}{last_row}\">\
           <sortCondition{descending} ref=\"{sort_column}{first_row}:{sort_column}{last_row}\"/>\
         </sortState>",
        first_row = left.row,
        data_row = left.row + 1,
        last_row = right.row,
    ))
}

// ECMA-376-1:2016 section 18.3.1.2
pub(crate) fn get_auto_filter_xml(auto_filter: &Option<AutoFilter>) -> String {
    let auto_filter = match auto_filter {
        Some(auto_filter) => auto_filter,
        None => return String::new(),
    };
    let mut columns: Vec<(i32, String)> = auto_filter
        .columns
        .iter()
        .filter_map(|c| Some((c.column, get_filter_xml(&c.filter)?)))
        .collect();
    // filterColumn elements are sorted by colId
    columns.sort_by_key(|c| c.0);
    let columns: String = columns
        .iter()
        .map(|(column, filter)| format!("<filterColumn colId=\"{column}\">{filter}</filterColumn>"))
        .collect();
    let sort_state = get_sort_state_xml(auto_filter).unwrap_or_default();
    format!(
        "<autoFilter ref=\"{}\">{columns}{sort_state}</autoFilter>",
        escape_xml(&auto_filter.range)
    )
}
