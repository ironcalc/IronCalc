#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
use regex_lite as regex;

use std::cmp::Ordering;
use std::collections::HashSet;

use crate::{
    autofilters::types::{Filter, FilterCondition, FilterOperator},
    cell::CellValue,
    functions::util::from_wildcard_to_regex,
};

/// A condition of a custom filter, ready to be tested against many cells
pub(super) struct Condition<'a> {
    operator: &'a FilterOperator,
    /// The value of the condition in lower case
    text: String,
    /// The value of the condition if it is a number
    number: Option<f64>,
    /// The value of the condition as a wildcard pattern
    pattern: Option<regex::Regex>,
}

impl<'a> Condition<'a> {
    fn new(condition: &'a FilterCondition) -> Self {
        let text = condition.value.to_lowercase();
        let number = condition
            .value
            .trim()
            .parse::<f64>()
            .ok()
            .filter(|n| n.is_finite());
        let pattern = from_wildcard_to_regex(&text, true).ok();
        Condition {
            operator: &condition.operator,
            text,
            number,
            pattern,
        }
    }

    /// `value` is the value of the cell and `text` its formatted text in lower case
    pub(super) fn matches(&self, value: &CellValue, text: &str) -> bool {
        let is_blank = text.is_empty();
        // An empty condition tests for blanks. Excel writes "non blanks" as `notEqual " "`
        if self.text.trim().is_empty() {
            return match self.operator {
                FilterOperator::Equal => is_blank,
                FilterOperator::NotEqual => !is_blank,
                _ => false,
            };
        }
        let text_equal = match &self.pattern {
            Some(pattern) => pattern.is_match(text),
            None => text == self.text,
        };
        let ordering = match (self.number, value) {
            (Some(number), CellValue::Number(v)) => v.partial_cmp(&number),
            (None, CellValue::String(_)) => Some(text.cmp(&self.text)),
            _ => None,
        };
        let is_equal = text_equal || ordering == Some(Ordering::Equal);
        match self.operator {
            FilterOperator::Equal => is_equal,
            FilterOperator::NotEqual => !is_equal,
            FilterOperator::GreaterThan => ordering == Some(Ordering::Greater),
            FilterOperator::GreaterThanOrEqual => {
                matches!(ordering, Some(Ordering::Greater | Ordering::Equal))
            }
            FilterOperator::LessThan => ordering == Some(Ordering::Less),
            FilterOperator::LessThanOrEqual => {
                matches!(ordering, Some(Ordering::Less | Ordering::Equal))
            }
        }
    }
}

/// The filter of a column, ready to be tested against many cells
pub(super) enum Matcher<'a> {
    Values {
        /// In lower case
        values: HashSet<String>,
        blanks: bool,
    },
    Custom {
        and: bool,
        conditions: Vec<Condition<'a>>,
    },
}

impl<'a> Matcher<'a> {
    pub(super) fn new(filter: &'a Filter) -> Self {
        match filter {
            Filter::Values { values, blanks } => Matcher::Values {
                values: values.iter().map(|v| v.to_lowercase()).collect(),
                blanks: *blanks,
            },
            Filter::Custom { and, conditions } => Matcher::Custom {
                and: *and,
                conditions: conditions.iter().map(Condition::new).collect(),
            },
        }
    }

    pub(super) fn matches(&self, value: &CellValue, text: &str) -> bool {
        match self {
            Matcher::Values { values, blanks } => {
                if text.is_empty() {
                    *blanks
                } else {
                    values.contains(text)
                }
            }
            Matcher::Custom { and, conditions } => {
                if conditions.is_empty() {
                    true
                } else if *and {
                    conditions.iter().all(|c| c.matches(value, text))
                } else {
                    conditions.iter().any(|c| c.matches(value, text))
                }
            }
        }
    }
}
