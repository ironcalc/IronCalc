//! The visible cells of a range.
//!
//! A cell is hidden if its row or its column is hidden, whatever hid it: a
//! filter or the user. The operations of the [UserModel] on a range (styling,
//! clearing, copying, pasting, filling) only read and write visible cells.

use crate::{
    constants::{LAST_COLUMN, LAST_ROW},
    expressions::types::Area,
};

use super::UserModel;

/// Consecutive indexes, both ends included
pub(crate) type Run = (i32, i32);

// Removes the `hidden` runs (sorted, they might overlap) from `first..=last`
fn runs_without(first: i32, last: i32, hidden: &[Run]) -> Vec<Run> {
    let mut runs = Vec::new();
    let mut start = first;
    for &(hidden_first, hidden_last) in hidden {
        if hidden_last < start {
            continue;
        }
        if hidden_first > last {
            break;
        }
        if hidden_first > start {
            runs.push((start, hidden_first - 1));
        }
        start = hidden_last + 1;
    }
    if start <= last {
        runs.push((start, last));
    }
    runs
}

/// All the indexes in the runs, in order
pub(crate) fn expand_runs(runs: &[Run]) -> Vec<i32> {
    runs.iter()
        .flat_map(|&(first, last)| first..=last)
        .collect()
}

/// The sorted indexes as runs of consecutive ones
pub(crate) fn group_runs(indexes: &[i32]) -> Vec<Run> {
    let mut runs: Vec<Run> = Vec::new();
    for &index in indexes {
        match runs.last_mut() {
            Some((_, last)) if *last + 1 == index => *last = index,
            _ => runs.push((index, index)),
        }
    }
    runs
}

// The first `count` indexes in the runs
fn take_from_runs(runs: &[Run], count: usize) -> Option<Vec<i32>> {
    let mut indexes = Vec::with_capacity(count);
    for &(first, last) in runs {
        for index in first..=last {
            if indexes.len() == count {
                return Some(indexes);
            }
            indexes.push(index);
        }
    }
    (indexes.len() == count).then_some(indexes)
}

impl<'a> UserModel<'a> {
    /// The first `count` visible rows starting at `first`.
    /// It fails if there are not that many before the end of the sheet.
    pub(crate) fn visible_rows_from(
        &self,
        sheet: u32,
        first: i32,
        count: usize,
    ) -> Result<Vec<i32>, String> {
        let runs = self.visible_rows(sheet, first, LAST_ROW)?;
        take_from_runs(&runs, count).ok_or_else(|| "There are not enough visible rows".to_string())
    }

    /// The first `count` visible columns starting at `first`.
    /// It fails if there are not that many before the end of the sheet.
    pub(crate) fn visible_columns_from(
        &self,
        sheet: u32,
        first: i32,
        count: usize,
    ) -> Result<Vec<i32>, String> {
        let runs = self.visible_columns(sheet, first, LAST_COLUMN)?;
        take_from_runs(&runs, count)
            .ok_or_else(|| "There are not enough visible columns".to_string())
    }

    /// The visible rows in `first..=last` as sorted runs of consecutive rows.
    /// It is a single run if no row is hidden and it is empty if all are.
    pub(crate) fn visible_rows(
        &self,
        sheet: u32,
        first: i32,
        last: i32,
    ) -> Result<Vec<Run>, String> {
        let worksheet = self.model.workbook.worksheet(sheet)?;
        let mut hidden: Vec<Run> = worksheet
            .rows
            .iter()
            .filter(|r| r.hidden && r.r >= first && r.r <= last)
            .map(|r| (r.r, r.r))
            .collect();
        hidden.sort_unstable();
        Ok(runs_without(first, last, &hidden))
    }

    /// The visible columns in `first..=last` as sorted runs of consecutive columns.
    /// It is a single run if no column is hidden and it is empty if all are.
    pub(crate) fn visible_columns(
        &self,
        sheet: u32,
        first: i32,
        last: i32,
    ) -> Result<Vec<Run>, String> {
        let worksheet = self.model.workbook.worksheet(sheet)?;
        let mut hidden: Vec<Run> = worksheet
            .cols
            .iter()
            .filter(|c| c.hidden && c.max >= first && c.min <= last)
            .map(|c| (c.min, c.max))
            .collect();
        hidden.sort_unstable();
        Ok(runs_without(first, last, &hidden))
    }

    /// The rectangles of visible cells of `area`, by rows and then by columns.
    /// It is `area` itself if it has no hidden cells.
    pub(crate) fn visible_areas(&self, area: &Area) -> Result<Vec<Area>, String> {
        let sheet = area.sheet;
        let rows = self.visible_rows(sheet, area.row, area.row + area.height - 1)?;
        let columns = self.visible_columns(sheet, area.column, area.column + area.width - 1)?;
        let mut areas = Vec::with_capacity(rows.len() * columns.len());
        for &(first_row, last_row) in &rows {
            for &(first_column, last_column) in &columns {
                areas.push(Area {
                    sheet,
                    row: first_row,
                    column: first_column,
                    width: last_column - first_column + 1,
                    height: last_row - first_row + 1,
                });
            }
        }
        Ok(areas)
    }
}
