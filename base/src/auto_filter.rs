#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
use regex_lite as regex;

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use crate::{
    actions::{displace_interval_for_move, interval_survives_move},
    cell::CellValue,
    constants::{LAST_COLUMN, LAST_ROW},
    expressions::utils::{number_to_column, parse_reference_a1},
    filter_types::{
        AutoFilter, Filter, FilterColumn, FilterCondition, FilterOperator, FilterValue,
        SortCondition,
    },
    functions::util::from_wildcard_to_regex,
    types::{ArrayKind, Cell, CellType},
    Model,
};

/// The corners of the range of an autofilter. The first row is the header.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct FilterRange {
    pub(crate) first_row: i32,
    pub(crate) first_column: i32,
    pub(crate) last_row: i32,
    pub(crate) last_column: i32,
}

impl FilterRange {
    /// Parses a range like "B4:L28" (or a single cell like "B4")
    pub(crate) fn parse(range: &str) -> Result<FilterRange, String> {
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

    fn width(&self) -> i32 {
        self.last_column - self.first_column + 1
    }

    /// Number of rows without the header
    fn data_row_count(&self) -> i32 {
        self.last_row - self.first_row
    }

    fn to_a1(self) -> Result<String, String> {
        let first = number_to_column(self.first_column).ok_or("Invalid column")?;
        let last = number_to_column(self.last_column).ok_or("Invalid column")?;
        Ok(format!("{first}{}:{last}{}", self.first_row, self.last_row))
    }
}

/// Checks the autofilter and returns it with the range in its canonical form ("B4:L28")
fn validate(auto_filter: AutoFilter) -> Result<AutoFilter, String> {
    let range = FilterRange::parse(&auto_filter.range)?;
    let width = range.width();
    let mut seen = HashSet::new();
    for FilterColumn { column, .. } in &auto_filter.columns {
        if *column < 0 || *column >= width {
            return Err(format!("Filter column '{column}' is out of range"));
        }
        if !seen.insert(*column) {
            return Err(format!("Filter column '{column}' has more than one filter"));
        }
    }
    if let Some(sort) = &auto_filter.sort {
        if sort.column < 0 || sort.column >= width {
            return Err(format!("Sort column '{}' is out of range", sort.column));
        }
    }
    Ok(AutoFilter {
        range: range.to_a1()?,
        ..auto_filter
    })
}

/// How the sort condition of an autofilter wants its data rows, see
/// [Model::permute_rows].
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RowSort {
    pub(crate) first_row: i32,
    pub(crate) first_column: i32,
    pub(crate) last_column: i32,
    pub(crate) order: Vec<i32>,
}

/// What a cell holds, in the order Excel sorts it: numbers, then text, then
/// booleans and then errors. Blanks always go last.
enum SortKey {
    Number(f64),
    Text(String),
    Boolean(bool),
    Error,
    Blank,
}

impl SortKey {
    fn rank(&self) -> u8 {
        match self {
            SortKey::Number(_) => 0,
            SortKey::Text(_) => 1,
            SortKey::Boolean(_) => 2,
            SortKey::Error => 3,
            SortKey::Blank => 4,
        }
    }

    fn compare(&self, other: &SortKey, descending: bool) -> Ordering {
        let ordering = match (self, other) {
            // Blanks are last, also in descending order
            (SortKey::Blank, SortKey::Blank) => return Ordering::Equal,
            (SortKey::Blank, _) => return Ordering::Greater,
            (_, SortKey::Blank) => return Ordering::Less,
            (SortKey::Number(a), SortKey::Number(b)) => a.total_cmp(b),
            (SortKey::Text(a), SortKey::Text(b)) => a.cmp(b),
            (SortKey::Boolean(a), SortKey::Boolean(b)) => a.cmp(b),
            (a, b) => a.rank().cmp(&b.rank()),
        };
        if descending {
            ordering.reverse()
        } else {
            ordering
        }
    }
}

/// A condition of a custom filter, ready to be tested against many cells
struct Condition<'a> {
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
    fn matches(&self, value: &CellValue, text: &str) -> bool {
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
enum Matcher<'a> {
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
    fn new(filter: &'a Filter) -> Self {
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

    fn matches(&self, value: &CellValue, text: &str) -> bool {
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

impl<'a> Model<'a> {
    /// Returns the autofilter of the sheet, if any
    pub fn get_auto_filter(&self, sheet: u32) -> Result<Option<AutoFilter>, String> {
        Ok(self.workbook.worksheet(sheet)?.auto_filter.clone())
    }

    /// Sets the autofilter of the sheet, replacing the existing one if any.
    /// Returns the previous autofilter.
    ///
    /// Note that this only stores the criteria, it does not hide or sort any row:
    /// [Model::apply_auto_filter] does.
    ///
    /// See also:
    /// * [Model::apply_auto_filter]
    /// * [Model::delete_auto_filter]
    pub fn set_auto_filter(
        &mut self,
        sheet: u32,
        auto_filter: AutoFilter,
    ) -> Result<Option<AutoFilter>, String> {
        let auto_filter = validate(auto_filter)?;
        let worksheet = self.workbook.worksheet_mut(sheet)?;
        Ok(worksheet.auto_filter.replace(auto_filter))
    }

    /// Removes the autofilter of the sheet and shows all the rows in its range.
    /// Returns the autofilter that was removed, if any.
    /// Rows that were sorted stay where they are.
    pub fn delete_auto_filter(&mut self, sheet: u32) -> Result<Option<AutoFilter>, String> {
        for row in self.auto_filter_hidden_rows(sheet)? {
            self.set_row_hidden(sheet, row, false)?;
        }
        Ok(self.workbook.worksheet_mut(sheet)?.auto_filter.take())
    }

    /// Applies the autofilter of the sheet:
    ///  * If there is a sort condition the rows of the range (all but the header)
    ///    are sorted. Only the cells in the range are moved, like Excel does: cells
    ///    outside of it, row heights and row styles stay where they are.
    ///  * The rows that satisfy the filters of all the columns are shown, the rest are hidden.
    ///
    /// If rows are moved the model is evaluated before the filters are tested.
    /// The model needs to be evaluated afterwards.
    pub fn apply_auto_filter(&mut self, sheet: u32) -> Result<(), String> {
        if let Some(sort) = self.auto_filter_sort_order(sheet)? {
            self.permute_rows(
                sheet,
                sort.first_row,
                sort.first_column,
                sort.last_column,
                &sort.order,
            )?;
            self.evaluate();
        }
        for (row, hidden) in self.auto_filter_hidden_changes(sheet)? {
            self.set_row_hidden(sheet, row, hidden)?;
        }
        Ok(())
    }

    /// The hidden rows among the data rows of the autofilter
    pub(crate) fn auto_filter_hidden_rows(&self, sheet: u32) -> Result<Vec<i32>, String> {
        let worksheet = self.workbook.worksheet(sheet)?;
        let range = match &worksheet.auto_filter {
            Some(auto_filter) => FilterRange::parse(&auto_filter.range)?,
            None => return Ok(Vec::new()),
        };
        let mut rows: Vec<i32> = worksheet
            .rows
            .iter()
            .filter(|r| r.hidden && r.r > range.first_row && r.r <= range.last_row)
            .map(|r| r.r)
            .collect();
        rows.sort_unstable();
        Ok(rows)
    }

    /// The order in which the sort condition of the autofilter wants the data rows.
    /// It is what [Model::permute_rows] needs.
    /// Returns `None` if there is nothing to move.
    pub(crate) fn auto_filter_sort_order(&self, sheet: u32) -> Result<Option<RowSort>, String> {
        let worksheet = self.workbook.worksheet(sheet)?;
        let auto_filter = match &worksheet.auto_filter {
            Some(auto_filter) => auto_filter,
            None => return Ok(None),
        };
        let sort = match &auto_filter.sort {
            Some(sort) => sort,
            None => return Ok(None),
        };
        let range = FilterRange::parse(&auto_filter.range)?;
        let first_row = range.first_row + 1;
        let column = range.first_column + sort.column;
        let keys: Vec<SortKey> = (first_row..=range.last_row)
            .map(|row| match worksheet.cell(row, column) {
                Some(cell) => {
                    if cell.get_type() == CellType::ErrorValue {
                        return SortKey::Error;
                    }
                    match cell.value(&self.workbook.shared_strings, self.language) {
                        CellValue::None => SortKey::Blank,
                        CellValue::Number(v) => SortKey::Number(v),
                        CellValue::Boolean(v) => SortKey::Boolean(v),
                        CellValue::String(v) => SortKey::Text(v.to_lowercase()),
                    }
                }
                None => SortKey::Blank,
            })
            .collect();
        let mut order: Vec<i32> = (0..range.data_row_count()).collect();
        // The sort is stable: rows with the same value keep their order
        order.sort_by(|a, b| keys[*a as usize].compare(&keys[*b as usize], sort.descending));
        if order.iter().enumerate().all(|(i, o)| i as i32 == *o) {
            return Ok(None);
        }
        Ok(Some(RowSort {
            first_row,
            first_column: range.first_column,
            last_column: range.last_column,
            order,
        }))
    }

    /// The data rows of the autofilter that need to be hidden or shown to satisfy
    /// the filters: `(row, hidden)` where `hidden` is the new state of the row.
    /// The values of the cells need to be evaluated.
    pub(crate) fn auto_filter_hidden_changes(
        &self,
        sheet: u32,
    ) -> Result<Vec<(i32, bool)>, String> {
        let worksheet = self.workbook.worksheet(sheet)?;
        let auto_filter = match &worksheet.auto_filter {
            Some(auto_filter) => auto_filter,
            None => return Ok(Vec::new()),
        };
        let range = FilterRange::parse(&auto_filter.range)?;
        let matchers: Vec<(i32, Matcher)> = auto_filter
            .columns
            .iter()
            .map(|c| (range.first_column + c.column, Matcher::new(&c.filter)))
            .collect();
        let hidden_rows: HashSet<i32> = worksheet
            .rows
            .iter()
            .filter(|r| r.hidden)
            .map(|r| r.r)
            .collect();
        let mut result = Vec::new();
        for row in range.first_row + 1..=range.last_row {
            let mut visible = true;
            for (column, matcher) in &matchers {
                let value = self.get_cell_value_by_index(sheet, row, *column)?;
                let text = self
                    .get_formatted_cell_value(sheet, row, *column)?
                    .to_lowercase();
                if !matcher.matches(&value, &text) {
                    visible = false;
                    break;
                }
            }
            if hidden_rows.contains(&row) == visible {
                result.push((row, !visible));
            }
        }
        Ok(result)
    }

    /// The different values in the data rows of a column of the autofilter, as a
    /// values filter sees them: by their formatted text and ignoring the case.
    /// They are in the order they first appear in the column.
    /// `column` is the 0-based offset from the left of the range.
    ///
    /// A value is `hidden` if all its rows are hidden by something other than
    /// the filter of this column: the filters of other columns or the user.
    /// A value that the filter of this column leaves out is never `hidden`.
    pub fn get_auto_filter_column_values(
        &self,
        sheet: u32,
        column: i32,
    ) -> Result<Vec<FilterValue>, String> {
        let worksheet = self.workbook.worksheet(sheet)?;
        let auto_filter = match &worksheet.auto_filter {
            Some(auto_filter) => auto_filter,
            None => return Err("The sheet does not have an autofilter".to_string()),
        };
        let range = FilterRange::parse(&auto_filter.range)?;
        if column < 0 || column >= range.width() {
            return Err(format!("Filter column '{column}' is out of range"));
        }
        let matcher = auto_filter
            .columns
            .iter()
            .find(|c| c.column == column)
            .map(|c| Matcher::new(&c.filter));
        let hidden_rows: HashSet<i32> = worksheet
            .rows
            .iter()
            .filter(|r| r.hidden)
            .map(|r| r.r)
            .collect();
        let column = range.first_column + column;
        let mut result: Vec<FilterValue> = Vec::new();
        // Where each value is in `result`, by its text in lower case
        let mut positions: HashMap<String, usize> = HashMap::new();
        for row in range.first_row + 1..=range.last_row {
            let value = self.get_formatted_cell_value(sheet, row, column)?;
            let key = value.to_lowercase();
            // A row that this column filters out is not hidden by the others
            let hidden = hidden_rows.contains(&row)
                && match &matcher {
                    Some(matcher) => {
                        matcher.matches(&self.get_cell_value_by_index(sheet, row, column)?, &key)
                    }
                    None => true,
                };
            match positions.get(&key).and_then(|i| result.get_mut(*i)) {
                Some(entry) => entry.hidden = entry.hidden && hidden,
                None => {
                    positions.insert(key, result.len());
                    result.push(FilterValue { value, hidden });
                }
            }
        }
        Ok(result)
    }

    /// Reorders the rows of a range, as sorting does: the cells in columns
    /// `first_column` to `last_column` that were in row `first_row + order[i]` end
    /// up in row `first_row + i`. `order` must be a permutation of `0..order.len()`.
    ///
    /// Only the cells in those columns move, with their styles, formulas and links.
    /// Cells in other columns and the height, style and hidden state of the rows
    /// stay where they are. Formulas behave like in a copy: relative references keep
    /// pointing to the same relative position and formulas in other cells keep
    /// pointing to the same position, not to the same content.
    ///
    /// Fails if a merged cell or an array (a CSE array formula or a dynamic array
    /// that spills) has cells in the range.
    pub(crate) fn permute_rows(
        &mut self,
        sheet: u32,
        first_row: i32,
        first_column: i32,
        last_column: i32,
        order: &[i32],
    ) -> Result<(), String> {
        let count = order.len() as i32;
        if count == 0 {
            return Ok(());
        }
        let last_row = first_row + count - 1;
        if first_row < 1 || last_row > LAST_ROW {
            return Err("Rows out of boundaries".to_string());
        }
        if first_column < 1 || last_column > LAST_COLUMN || first_column > last_column {
            return Err("Columns out of boundaries".to_string());
        }
        // `position[j]` is where the row at `first_row + j` goes
        let mut position = vec![-1; order.len()];
        for (index, offset) in order.iter().enumerate() {
            match position.get_mut(*offset as usize) {
                Some(p) if *p == -1 && *offset >= 0 => *p = index as i32,
                _ => return Err("Invalid row order".to_string()),
            }
        }

        let worksheet = self.workbook.worksheet(sheet)?;
        if worksheet.merged_cells.iter().any(|m| {
            m.row <= last_row
                && m.last_row() >= first_row
                && m.column <= last_column
                && m.last_column() >= first_column
        }) {
            return Err("Cannot sort rows with merged cells".to_string());
        }
        for row in first_row..=last_row {
            for (_, cell) in
                worksheet
                    .sheet_data
                    .cells_in_row_between(row, first_column, last_column)
            {
                // Sorting would move part of an array, Excel does not do it either.
                // A dynamic array formula that does not spill is a normal cell.
                let in_array = match &*cell {
                    Cell::ArrayFormula { kind, r, .. } => *kind == ArrayKind::Cse || *r != (1, 1),
                    Cell::SpillCell { .. } => true,
                    _ => false,
                };
                if in_array {
                    return Err("Cannot sort rows: you cannot change part of an array".to_string());
                }
            }
        }

        // The dynamic arrays of the sheet might spill differently in the next evaluation
        self.reset_dynamic_array_spills(sheet)?;

        let new_row = |row: i32| {
            if row >= first_row && row <= last_row {
                first_row + position[(row - first_row) as usize]
            } else {
                row
            }
        };
        let worksheet = self.workbook.worksheet_mut(sheet)?;
        worksheet
            .sheet_data
            .permute_rows(first_row, first_column, last_column, order);
        let links = std::mem::take(&mut worksheet.links);
        worksheet.links = links
            .into_iter()
            .map(|((row, column), link)| {
                if column >= first_column && column <= last_column {
                    ((new_row(row), column), link)
                } else {
                    ((row, column), link)
                }
            })
            .collect();
        Ok(())
    }
}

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

/// The inverse of a row order (see [Model::permute_rows]): applying one after the
/// other leaves the rows where they were.
pub(crate) fn inverse_row_order(order: &[i32]) -> Vec<i32> {
    let mut inverse = vec![0; order.len()];
    for (index, offset) in order.iter().enumerate() {
        if let Some(i) = inverse.get_mut(*offset as usize) {
            *i = index as i32;
        }
    }
    inverse
}
