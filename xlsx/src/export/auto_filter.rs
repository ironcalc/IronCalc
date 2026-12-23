use ironcalc_base::{
    autofilters::types::{AutoFilter, Filter, FilterCondition},
    expressions::utils::{number_to_column, parse_reference_a1},
};

use super::escape::escape_xml;

/// The operator and the value of a condition.
/// Numbers are written the same way in all locales and dates are serial
/// numbers: a file does not tell a condition with a date from one with a number.
/// In a file "equal" and "notEqual" compare texts: a number or a date that is
/// not equal is read back as a text, and so is one that is equal if it is not
/// the only condition of its column (see `get_filter_xml`).
fn operator_and_value(condition: &FilterCondition) -> (&'static str, String) {
    use FilterCondition::*;
    match condition {
        NumberEquals(n) | DateEquals(n) => ("equal", n.to_string()),
        NumberNotEquals(n) | DateNotEquals(n) => ("notEqual", n.to_string()),
        NumberGreaterThan(n) | DateGreaterThan(n) => ("greaterThan", n.to_string()),
        NumberGreaterThanOrEqual(n) | DateGreaterThanOrEqual(n) => {
            ("greaterThanOrEqual", n.to_string())
        }
        NumberLessThan(n) | DateLessThan(n) => ("lessThan", n.to_string()),
        NumberLessThanOrEqual(n) | DateLessThanOrEqual(n) => ("lessThanOrEqual", n.to_string()),
        TextEquals(text) => ("equal", text.clone()),
        TextNotEquals(text) => ("notEqual", text.clone()),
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
            // In a file "equal" compares texts. A number, or a date, is equal
            // to another if it is not less and not greater than it.
            if let [FilterCondition::NumberEquals(n) | FilterCondition::DateEquals(n)] =
                conditions.as_slice()
            {
                return Some(format!(
                    "<customFilters and=\"1\">\
                       <customFilter operator=\"greaterThanOrEqual\" val=\"{n}\"/>\
                       <customFilter operator=\"lessThanOrEqual\" val=\"{n}\"/>\
                     </customFilters>"
                ));
            }
            let and = if *and { " and=\"1\"" } else { "" };
            let filters: String = conditions
                .iter()
                .map(|c| {
                    let (operator, value) = operator_and_value(c);
                    // "equal" is the default
                    let operator = match operator {
                        "equal" => String::new(),
                        _ => format!(" operator=\"{operator}\""),
                    };
                    format!("<customFilter{operator} val=\"{}\"/>", escape_xml(&value))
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
