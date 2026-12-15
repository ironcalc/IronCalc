use crate::{
    actions::{displace_interval_for_move, interval_survives_move},
    autofilters::{
        range::FilterRange,
        types::{AutoFilter, FilterColumn, SortCondition},
    },
    constants::{LAST_COLUMN, LAST_ROW},
    Model,
};

/// Where an interval of rows or columns `[first, last]` ends up after inserting
/// `count` of them at `at`. `None` if it falls out of the sheet.
fn insert_in_interval(
    first: i32,
    last: i32,
    at: i32,
    count: i32,
    limit: i32,
) -> Option<(i32, i32)> {
    let new_first = if first >= at { first + count } else { first };
    let new_last = if last >= at { last + count } else { last };
    if new_first > limit {
        return None;
    }
    Some((new_first, new_last.min(limit)))
}

/// Where an interval of rows or columns `[first, last]` ends up after deleting
/// `count` of them starting at `at`. `None` if all of it is deleted.
fn delete_in_interval(first: i32, last: i32, at: i32, count: i32) -> Option<(i32, i32)> {
    let map = |x: i32, deleted: i32| {
        if x < at {
            x
        } else if x < at + count {
            deleted
        } else {
            x - count
        }
    };
    let new_first = map(first, at);
    let new_last = map(last, at - 1);
    if new_last < new_first {
        return None;
    }
    Some((new_first, new_last))
}

/// Where an interval of rows or columns `[first, last]` ends up after moving
/// the group of `count` starting at `at` by `delta`. An interval that would be
/// split (for instance when things move within it) stays where it is.
fn move_interval(first: i32, last: i32, at: i32, count: i32, delta: i32) -> (i32, i32) {
    let group_end = at + count - 1;
    if interval_survives_move(first, last, at, group_end, delta) {
        displace_interval_for_move(first, last, at, group_end, delta, count)
    } else {
        (first, last)
    }
}

impl<'a> Model<'a> {
    /// Rewrites the autofilter of the sheet, if any, after a structural change.
    ///  * `rows` and `columns` return the new first and last row (or column) of
    ///    the range, or `None` if the autofilter does not survive the change
    ///  * `column` returns where a column ends up, or `None` if it is deleted.
    ///
    /// The filters and the sort condition follow their columns. They are
    /// dropped if their column is deleted or leaves the range.
    fn displace_auto_filter<R, C, M>(
        &mut self,
        sheet: u32,
        rows: R,
        columns: C,
        column: M,
    ) -> Result<(), String>
    where
        R: Fn(i32, i32) -> Option<(i32, i32)>,
        C: Fn(i32, i32) -> Option<(i32, i32)>,
        M: Fn(i32) -> Option<i32>,
    {
        let worksheet = self.workbook.worksheet_mut(sheet)?;
        let auto_filter = match worksheet.auto_filter.take() {
            Some(auto_filter) => auto_filter,
            None => return Ok(()),
        };
        let range = match FilterRange::parse(&auto_filter.range) {
            Ok(range) => range,
            Err(_) => {
                // We do not know where it is, we leave it alone
                worksheet.auto_filter = Some(auto_filter);
                return Ok(());
            }
        };
        let (Some((first_row, last_row)), Some((first_column, last_column))) = (
            rows(range.first_row, range.last_row),
            columns(range.first_column, range.last_column),
        ) else {
            return Ok(());
        };
        let new_range = FilterRange {
            first_row,
            first_column,
            last_row,
            last_column,
        };
        let new_offset = |offset: i32| {
            column(range.first_column + offset)
                .filter(|c| *c >= first_column && *c <= last_column)
                .map(|c| c - first_column)
        };
        let mut columns: Vec<FilterColumn> = auto_filter
            .columns
            .into_iter()
            .filter_map(|c| {
                Some(FilterColumn {
                    column: new_offset(c.column)?,
                    filter: c.filter,
                })
            })
            .collect();
        columns.sort_by_key(|c| c.column);
        worksheet.auto_filter = Some(AutoFilter {
            range: new_range.to_a1()?,
            sort: auto_filter.sort.and_then(|s| {
                Some(SortCondition {
                    column: new_offset(s.column)?,
                    descending: s.descending,
                })
            }),
            columns,
        });
        Ok(())
    }

    /// The range of the autofilter moves down or grows
    pub(crate) fn displace_auto_filter_insert_rows(
        &mut self,
        sheet: u32,
        row: i32,
        row_count: i32,
    ) -> Result<(), String> {
        self.displace_auto_filter(
            sheet,
            |first, last| insert_in_interval(first, last, row, row_count, LAST_ROW),
            |first, last| Some((first, last)),
            Some,
        )
    }

    /// The range of the autofilter moves up or shrinks.
    /// If the header row is deleted the autofilter is removed.
    pub(crate) fn displace_auto_filter_delete_rows(
        &mut self,
        sheet: u32,
        row: i32,
        row_count: i32,
    ) -> Result<(), String> {
        self.displace_auto_filter(
            sheet,
            |first, last| {
                if first >= row && first < row + row_count {
                    return None;
                }
                delete_in_interval(first, last, row, row_count)
            },
            |first, last| Some((first, last)),
            Some,
        )
    }

    /// The range of the autofilter moves right or grows
    pub(crate) fn displace_auto_filter_insert_columns(
        &mut self,
        sheet: u32,
        column: i32,
        column_count: i32,
    ) -> Result<(), String> {
        self.displace_auto_filter(
            sheet,
            |first, last| Some((first, last)),
            |first, last| insert_in_interval(first, last, column, column_count, LAST_COLUMN),
            |c| Some(if c >= column { c + column_count } else { c }),
        )
    }

    /// The range of the autofilter moves left or shrinks.
    /// If all its columns are deleted the autofilter is removed.
    pub(crate) fn displace_auto_filter_delete_columns(
        &mut self,
        sheet: u32,
        column: i32,
        column_count: i32,
    ) -> Result<(), String> {
        self.displace_auto_filter(
            sheet,
            |first, last| Some((first, last)),
            |first, last| delete_in_interval(first, last, column, column_count),
            |c| {
                if c < column {
                    Some(c)
                } else if c < column + column_count {
                    None
                } else {
                    Some(c - column_count)
                }
            },
        )
    }

    /// The range of the autofilter follows its rows
    pub(crate) fn displace_auto_filter_move_rows(
        &mut self,
        sheet: u32,
        row: i32,
        row_count: i32,
        delta: i32,
    ) -> Result<(), String> {
        self.displace_auto_filter(
            sheet,
            |first, last| Some(move_interval(first, last, row, row_count, delta)),
            |first, last| Some((first, last)),
            Some,
        )
    }

    /// The range of the autofilter follows its columns
    pub(crate) fn displace_auto_filter_move_columns(
        &mut self,
        sheet: u32,
        column: i32,
        column_count: i32,
        delta: i32,
    ) -> Result<(), String> {
        self.displace_auto_filter(
            sheet,
            |first, last| Some((first, last)),
            |first, last| Some(move_interval(first, last, column, column_count, delta)),
            |c| Some(move_interval(c, c, column, column_count, delta).0),
        )
    }
}
