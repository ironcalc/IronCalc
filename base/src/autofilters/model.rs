use std::collections::{HashMap, HashSet};

use crate::{
    autofilters::{
        matcher::Matcher,
        range::FilterRange,
        types::{AutoFilter, Filter, FilterColumn, FilterCondition, FilterNumber, FilterValue},
    },
    formatter::{
        format::{format_number, parse_formatted_number},
        lexer::is_likely_date_number_format,
    },
    Model,
};

/// The rows that each value of the values filters matches: see
/// [Model::auto_filter_ticked_rows]
pub(crate) struct TickedRows {
    sheet: u32,
    /// The column, as in [FilterColumn]
    column: i32,
    /// The rows of each of the values of the filter, in the same order
    rows: Vec<Vec<i32>>,
}

/// Checks the autofilter and returns it with the range in its canonical form ("B4:L28")
fn validate(auto_filter: AutoFilter) -> Result<AutoFilter, String> {
    let range = FilterRange::parse(&auto_filter.range)?;
    let width = range.width();
    let mut seen = HashSet::new();
    for FilterColumn { column, filter } in &auto_filter.columns {
        if *column < 0 || *column >= width {
            return Err(format!("Filter column '{column}' is out of range"));
        }
        if !seen.insert(*column) {
            return Err(format!("Filter column '{column}' has more than one filter"));
        }
        if let Filter::Custom { conditions, .. } = filter {
            let numbers = conditions.iter().filter_map(FilterCondition::number);
            if let Some(number) = numbers.into_iter().find(|n| !n.is_finite()) {
                return Err(format!("Invalid number in a filter condition: '{number}'"));
            }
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

    /// True if a hidden row counts as hidden by the autofilter of the sheet: it is
    /// one of its data rows and at least one column has a filter.
    /// Like in Excel, that includes the rows hidden by hand while there is a filter.
    pub(crate) fn is_in_filtered_rows(&self, sheet: u32, row: i32) -> Result<bool, String> {
        let auto_filter = match &self.workbook.worksheet(sheet)?.auto_filter {
            Some(auto_filter) if !auto_filter.columns.is_empty() => auto_filter,
            _ => return Ok(false),
        };
        let range = FilterRange::parse(&auto_filter.range)?;
        Ok(row > range.first_row && row <= range.last_row)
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

    /// Reads a text typed by the user as the number or the date of a filter
    /// condition. It is read like the input of a cell, in the locale of the
    /// workbook: "1,5" is the number 1.5 in German and "15.01.2024" is a date,
    /// whose value is its serial number. Percentages and currencies are numbers.
    /// Returns `None` if it is none of them.
    ///
    /// See also:
    /// * [Model::format_auto_filter_number]
    /// * [Model::format_auto_filter_date]
    pub fn parse_auto_filter_number(&self, text: &str) -> Option<FilterNumber> {
        let mut currencies = vec!["$", "€"];
        let currency = self.locale.currency.symbol.as_str();
        if !currencies.contains(&currency) {
            currencies.push(currency);
        }
        let (number, format) =
            parse_formatted_number(text, &currencies, self.locale, self.date_system()).ok()?;
        if !number.is_finite() {
            return None;
        }
        let is_date = format.is_some_and(|format| is_likely_date_number_format(&format));
        Some(if is_date {
            FilterNumber::Date(number)
        } else {
            FilterNumber::Number(number)
        })
    }

    /// Writes the number of a filter condition as the user would type it, in the
    /// locale of the workbook.
    ///
    /// [Model::parse_auto_filter_number] reads the result back as the same number.
    pub fn format_auto_filter_number(&self, number: f64) -> String {
        let text = format_number(number, "general", self.locale, self.date_system()).text;
        if self.parse_auto_filter_number(&text) == Some(FilterNumber::Number(number)) {
            return text;
        }
        // All the digits
        let decimal = &self.locale.numbers.symbols.decimal;
        number.to_string().replace('.', decimal)
    }

    /// Writes the date of a filter condition, that is a serial number, as the
    /// user would type it: with the short date format of the locale of the
    /// workbook and the four digits of the year.
    ///
    /// [Model::parse_auto_filter_number] reads the result back as the same date.
    /// A serial number that is not a day (it has a time, or it is out of the
    /// range of the dates) is written as a number.
    pub fn format_auto_filter_date(&self, date: f64) -> String {
        let mut format = self.locale.dates.date_formats.short.clone();
        if !format.contains("yyyy") {
            format = format.replace("yy", "yyyy");
        }
        let text = format_number(date, &format, self.locale, self.date_system()).text;
        if self.parse_auto_filter_number(&text) == Some(FilterNumber::Date(date)) {
            return text;
        }
        self.format_auto_filter_number(date)
    }

    /// The rows that each of the values of the values filters matches, in all
    /// the sheets. With them [Model::auto_filter_retick] keeps the filters
    /// after something changes the formatted text of the cells, like the locale.
    pub(crate) fn auto_filter_ticked_rows(&self) -> Result<Vec<TickedRows>, String> {
        let mut result = Vec::new();
        for (sheet, worksheet) in self.workbook.worksheets.iter().enumerate() {
            let sheet = sheet as u32;
            let auto_filter = match &worksheet.auto_filter {
                Some(auto_filter) => auto_filter,
                None => continue,
            };
            let range = FilterRange::parse(&auto_filter.range)?;
            for FilterColumn { column, filter } in &auto_filter.columns {
                let values = match filter {
                    Filter::Values { values, .. } => values,
                    Filter::Custom { .. } => continue,
                };
                let positions: HashMap<String, usize> = values
                    .iter()
                    .enumerate()
                    .map(|(index, value)| (value.to_lowercase(), index))
                    .collect();
                let mut rows = vec![Vec::new(); values.len()];
                for row in range.first_row + 1..=range.last_row {
                    let text = self
                        .get_formatted_cell_value(sheet, row, range.first_column + column)?
                        .to_lowercase();
                    if let Some(rows) = positions.get(&text).and_then(|i| rows.get_mut(*i)) {
                        rows.push(row);
                    }
                }
                result.push(TickedRows {
                    sheet,
                    column: *column,
                    rows,
                });
            }
        }
        Ok(result)
    }

    /// Changes the values of the values filters to the formatted text that the
    /// rows they matched have now. A value that matched no row stays as it is.
    /// It does not hide or show any row.
    pub(crate) fn auto_filter_retick(&mut self, ticked: Vec<TickedRows>) -> Result<(), String> {
        for TickedRows {
            sheet,
            column,
            rows,
        } in ticked
        {
            let worksheet = self.workbook.worksheet(sheet)?;
            let auto_filter = match &worksheet.auto_filter {
                Some(auto_filter) => auto_filter,
                None => continue,
            };
            let range = FilterRange::parse(&auto_filter.range)?;
            let old_values = match auto_filter.columns.iter().find(|c| c.column == column) {
                Some(FilterColumn {
                    filter: Filter::Values { values, .. },
                    ..
                }) => values,
                _ => continue,
            };
            let mut new_values: Vec<String> = Vec::new();
            let mut seen = HashSet::new();
            for (old_value, rows) in old_values.iter().zip(&rows) {
                let old_key = old_value.to_lowercase();
                if rows.is_empty() && seen.insert(old_key.clone()) {
                    new_values.push(old_value.clone());
                }
                for row in rows {
                    let text =
                        self.get_formatted_cell_value(sheet, *row, range.first_column + column)?;
                    let key = text.to_lowercase();
                    if key.is_empty() || !seen.insert(key.clone()) {
                        continue;
                    }
                    // The text has not changed: the value keeps its case
                    new_values.push(if key == old_key {
                        old_value.clone()
                    } else {
                        text
                    });
                }
            }
            let columns = match &mut self.workbook.worksheet_mut(sheet)?.auto_filter {
                Some(auto_filter) => &mut auto_filter.columns,
                None => continue,
            };
            if let Some(FilterColumn {
                filter: Filter::Values { values, .. },
                ..
            }) = columns.iter_mut().find(|c| c.column == column)
            {
                *values = new_values;
            }
        }
        Ok(())
    }
}
