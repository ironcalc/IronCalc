use crate::{
    constants::{LAST_COLUMN, LAST_ROW},
    expressions::utils::{number_to_column, parse_reference_a1},
};

/// The corners of the range of an autofilter. The first row is the header.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct FilterRange {
    pub(super) first_row: i32,
    pub(super) first_column: i32,
    pub(super) last_row: i32,
    pub(super) last_column: i32,
}

impl FilterRange {
    /// Parses a range like "B4:L28" (or a single cell like "B4")
    pub(super) fn parse(range: &str) -> Result<FilterRange, String> {
        let error = || format!("Invalid range: '{range}'");
        let (left, right) = range.split_once(':').unwrap_or((range, range));
        let left = parse_reference_a1(left).ok_or_else(error)?;
        let right = parse_reference_a1(right).ok_or_else(error)?;
        let is_valid = left.row >= 1
            && left.column >= 1
            && left.row <= right.row
            && left.column <= right.column
            && right.row <= LAST_ROW
            && right.column <= LAST_COLUMN;
        if !is_valid {
            return Err(error());
        }
        Ok(FilterRange {
            first_row: left.row,
            first_column: left.column,
            last_row: right.row,
            last_column: right.column,
        })
    }

    pub(super) fn width(&self) -> i32 {
        self.last_column - self.first_column + 1
    }

    /// Number of rows without the header
    pub(super) fn data_row_count(&self) -> i32 {
        self.last_row - self.first_row
    }

    pub(super) fn to_a1(self) -> Result<String, String> {
        let first = number_to_column(self.first_column).ok_or("Invalid column")?;
        let last = number_to_column(self.last_column).ok_or("Invalid column")?;
        Ok(format!("{first}{}:{last}{}", self.first_row, self.last_row))
    }
}
