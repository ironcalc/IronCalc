#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
use regex_lite as regex;

use std::cmp::Ordering;
use std::collections::HashSet;

use crate::{
    autofilters::types::{Filter, FilterCondition},
    cell::CellValue,
    functions::util::from_wildcard_to_regex,
};

/// A text of a condition, ready to be tested against many cells
pub(super) struct TextPattern {
    /// In lower case
    text: String,
    /// The text as a wildcard pattern
    pattern: Option<regex::Regex>,
}

impl TextPattern {
    fn new(text: &str) -> Self {
        let text = text.to_lowercase();
        let pattern = from_wildcard_to_regex(&text, true).ok();
        TextPattern { text, pattern }
    }

    /// `text` is the formatted text of the cell in lower case
    fn matches(&self, text: &str) -> bool {
        // An empty condition tests for blanks. Excel writes "non blanks" as `notEqual " "`
        if self.text.trim().is_empty() {
            return text.is_empty();
        }
        match &self.pattern {
            Some(pattern) => pattern.is_match(text),
            None => text == self.text,
        }
    }
}

/// A condition of a custom filter, ready to be tested against many cells
pub(super) enum Condition {
    /// The number of the cell compares to the number as one of the orderings
    Number {
        number: f64,
        less: bool,
        equal: bool,
        greater: bool,
    },
    NumberNotEquals(f64),
    TextEquals(TextPattern),
    TextNotEquals(TextPattern),
}

impl Condition {
    fn new(condition: &FilterCondition) -> Self {
        let number = |number: f64, less, equal, greater| Condition::Number {
            number,
            less,
            equal,
            greater,
        };
        use FilterCondition::*;
        match condition {
            NumberEquals(n) | DateEquals(n) => number(*n, false, true, false),
            NumberNotEquals(n) | DateNotEquals(n) => Condition::NumberNotEquals(*n),
            NumberGreaterThan(n) | DateGreaterThan(n) => number(*n, false, false, true),
            NumberGreaterThanOrEqual(n) | DateGreaterThanOrEqual(n) => {
                number(*n, false, true, true)
            }
            NumberLessThan(n) | DateLessThan(n) => number(*n, true, false, false),
            NumberLessThanOrEqual(n) | DateLessThanOrEqual(n) => number(*n, true, true, false),
            TextEquals(text) => Condition::TextEquals(TextPattern::new(text)),
            TextNotEquals(text) => Condition::TextNotEquals(TextPattern::new(text)),
        }
    }

    /// `value` is the value of the cell and `text` its formatted text in lower case
    pub(super) fn matches(&self, value: &CellValue, text: &str) -> bool {
        let cell_number = match value {
            CellValue::Number(v) => Some(*v),
            _ => None,
        };
        match self {
            Condition::Number {
                number,
                less,
                equal,
                greater,
            } => match cell_number.and_then(|v| v.partial_cmp(number)) {
                Some(Ordering::Less) => *less,
                Some(Ordering::Equal) => *equal,
                Some(Ordering::Greater) => *greater,
                None => false,
            },
            Condition::NumberNotEquals(number) => cell_number != Some(*number),
            Condition::TextEquals(pattern) => pattern.matches(text),
            Condition::TextNotEquals(pattern) => !pattern.matches(text),
        }
    }
}

/// The filter of a column, ready to be tested against many cells
pub(super) enum Matcher {
    Values {
        /// In lower case
        values: HashSet<String>,
        blanks: bool,
    },
    Custom {
        and: bool,
        conditions: Vec<Condition>,
    },
}

impl Matcher {
    pub(super) fn new(filter: &Filter) -> Self {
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
