use bitcode::{Decode, Encode};
use serde::{Deserialize, Serialize};

/// The autofilter of a worksheet. There is at most one per worksheet.
///
/// The criteria stored here are _not_ live: they are applied when the
/// autofilter is set and, after that, on user demand (like Excel does), not
/// when the cells change. Applying them hides or unhides the rows of the range
/// and, if there is a sort condition, physically moves the cells of the range.
// ECMA-376-1:2016 section 18.3.1.2
#[derive(Serialize, Deserialize, Encode, Decode, Debug, PartialEq, Clone)]
pub struct AutoFilter {
    /// The range of the autofilter, including the header row, e.g. "B4:L28"
    pub range: String,
    /// The column the data is sorted by, if any
    pub sort: Option<SortCondition>,
    /// The filters, at most one entry per column.
    /// A row is visible only if it satisfies the filters of _all_ the columns.
    pub columns: Vec<FilterColumn>,
}

// ECMA-376-1:2016 section 18.3.1.91
#[derive(Serialize, Deserialize, Encode, Decode, Debug, PartialEq, Clone)]
pub struct SortCondition {
    /// 0-based offset of the column from the left of the autofilter range
    pub column: i32,
    pub descending: bool,
}

// ECMA-376-1:2016 section 18.3.2.7
#[derive(Serialize, Deserialize, Encode, Decode, Debug, PartialEq, Clone)]
pub struct FilterColumn {
    /// 0-based offset of the column from the left of the autofilter range
    pub column: i32,
    pub filter: Filter,
}

#[derive(Serialize, Deserialize, Encode, Decode, Debug, PartialEq, Clone)]
#[serde(tag = "type")]
pub enum Filter {
    /// A row is visible if the formatted text of the cell is one of `values`,
    /// or if the cell is blank and `blanks` is true.
    // ECMA-376-1:2016 section 18.3.2.8
    Values { values: Vec<String>, blanks: bool },
    /// A list of conditions. If `and` is true a row is visible if it satisfies
    /// all of them, otherwise if it satisfies any of them.
    // ECMA-376-1:2016 section 18.3.2.3
    Custom {
        and: bool,
        conditions: Vec<FilterCondition>,
    },
}

/// A condition of a custom filter.
///
/// The ones with a number or a date only look at the value of cells that are
/// numbers: a text, a boolean or an error is never greater or less than a
/// number, nor equal to it. They do not depend on the locale or on the number
/// format of the cells.
///
/// A date is its serial number. The conditions with a date filter exactly like
/// the ones with a number: they only differ in how the value is shown to the user.
///
/// The ones with a text look at the formatted text of the cell, ignoring the
/// case. In the text `*` and `?` are wildcards and `~` escapes them. An empty
/// (or all spaces) text stands for the blank cells.
// ECMA-376-1:2016 section 18.3.2.2
#[derive(Serialize, Deserialize, Encode, Decode, Debug, PartialEq, Clone)]
#[serde(tag = "type", content = "value")]
pub enum FilterCondition {
    NumberEquals(f64),
    NumberNotEquals(f64),
    NumberGreaterThan(f64),
    NumberGreaterThanOrEqual(f64),
    NumberLessThan(f64),
    NumberLessThanOrEqual(f64),
    DateEquals(f64),
    DateNotEquals(f64),
    DateGreaterThan(f64),
    DateGreaterThanOrEqual(f64),
    DateLessThan(f64),
    DateLessThanOrEqual(f64),
    TextEquals(String),
    TextNotEquals(String),
}

impl FilterCondition {
    /// The number, or the serial number of the date, of the condition.
    /// `None` if it is a condition with a text.
    pub fn number(&self) -> Option<f64> {
        match self {
            FilterCondition::NumberEquals(n)
            | FilterCondition::NumberNotEquals(n)
            | FilterCondition::NumberGreaterThan(n)
            | FilterCondition::NumberGreaterThanOrEqual(n)
            | FilterCondition::NumberLessThan(n)
            | FilterCondition::NumberLessThanOrEqual(n)
            | FilterCondition::DateEquals(n)
            | FilterCondition::DateNotEquals(n)
            | FilterCondition::DateGreaterThan(n)
            | FilterCondition::DateGreaterThanOrEqual(n)
            | FilterCondition::DateLessThan(n)
            | FilterCondition::DateLessThanOrEqual(n) => Some(*n),
            FilterCondition::TextEquals(_) | FilterCondition::TextNotEquals(_) => None,
        }
    }
}

/// What the user typed as the value of a condition with a number: see
/// [crate::Model::parse_auto_filter_number]
#[derive(Serialize, Debug, PartialEq, Clone)]
#[serde(tag = "type", content = "value")]
pub enum FilterNumber {
    Number(f64),
    /// The serial number of a date
    Date(f64),
}

/// One of the different values in a column of an autofilter, as a values
/// filter sees them. See [crate::Model::get_auto_filter_column_values].
#[derive(Serialize, Debug, PartialEq, Clone)]
pub struct FilterValue {
    /// The formatted text of the cells. Blank cells are the empty string.
    pub value: String,
    /// All the rows with this value are hidden, and not by the filter of the
    /// column: other filters hide them or they were hidden by hand.
    pub hidden: bool,
}
