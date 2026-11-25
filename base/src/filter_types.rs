use bitcode::{Decode, Encode};
use serde::{Deserialize, Serialize};

/// The autofilter of a worksheet. There is at most one per worksheet.
///
/// The criteria stored here are _not_ live: they are applied on user demand
/// (like Excel does). Applying them hides or unhides the rows of the range and,
/// if there is a sort condition, physically moves the cells of the range.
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

// ECMA-376-1:2016 section 18.3.2.2
#[derive(Serialize, Deserialize, Encode, Decode, Debug, PartialEq, Clone)]
pub struct FilterCondition {
    pub operator: FilterOperator,
    /// If it parses as a number the comparison is numeric.
    /// Otherwise it is a text comparison where `*` and `?` are wildcards.
    pub value: String,
}

// ECMA-376-1:2016 section 18.18.31
#[derive(Serialize, Deserialize, Encode, Decode, Debug, PartialEq, Clone)]
pub enum FilterOperator {
    Equal,
    NotEqual,
    GreaterThan,
    GreaterThanOrEqual,
    LessThan,
    LessThanOrEqual,
}
