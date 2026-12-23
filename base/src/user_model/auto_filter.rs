use crate::autofilters::types::{AutoFilter, FilterNumber, FilterValue};

use super::{common::UserModel, history::Diff};

impl<'a> UserModel<'a> {
    /// Returns the autofilter of the sheet, if any
    pub fn get_auto_filter(&self, sheet: u32) -> Result<Option<AutoFilter>, String> {
        self.model.get_auto_filter(sheet)
    }

    /// The different values in a column of the autofilter, for a values filter.
    ///
    /// See also:
    /// * [crate::Model::get_auto_filter_column_values]
    pub fn get_auto_filter_column_values(
        &self,
        sheet: u32,
        column: i32,
    ) -> Result<Vec<FilterValue>, String> {
        self.model.get_auto_filter_column_values(sheet, column)
    }

    /// Reads a text typed by the user as the number or the date of a filter
    /// condition, in the locale of the workbook.
    ///
    /// See also:
    /// * [crate::Model::parse_auto_filter_number]
    pub fn parse_auto_filter_number(&self, text: &str) -> Option<FilterNumber> {
        self.model.parse_auto_filter_number(text)
    }

    /// Writes the number of a filter condition as the user would type it, in the
    /// locale of the workbook.
    ///
    /// See also:
    /// * [crate::Model::format_auto_filter_number]
    pub fn format_auto_filter_number(&self, number: f64) -> String {
        self.model.format_auto_filter_number(number)
    }

    /// Writes the date of a filter condition as the user would type it, in the
    /// locale of the workbook.
    ///
    /// See also:
    /// * [crate::Model::format_auto_filter_date]
    pub fn format_auto_filter_date(&self, date: f64) -> String {
        self.model.format_auto_filter_date(date)
    }

    /// Sets the autofilter of the sheet, replacing the existing one if any, and
    /// applies it: rows are sorted, hidden and shown as in
    /// [UserModel::apply_auto_filter]. It is a single action in the history.
    ///
    /// The hidden rows that the previous autofilter had and are not in the range
    /// of the new one are shown.
    ///
    /// If it fails (the rows cannot be sorted, for instance) nothing changes.
    ///
    /// See also:
    /// * [UserModel::delete_auto_filter]
    /// * [crate::Model::set_auto_filter]
    pub fn set_auto_filter(&mut self, sheet: u32, auto_filter: AutoFilter) -> Result<(), String> {
        let old_hidden_rows = self.model.auto_filter_hidden_rows(sheet)?;
        let old_value = self.model.set_auto_filter(sheet, auto_filter)?;
        let new_value = self.model.get_auto_filter(sheet)?;
        let apply_diffs = match self.apply_auto_filter_diffs(sheet) {
            Ok(diffs) => diffs,
            Err(error) => {
                // Sorting fails before it moves anything
                self.model.workbook.worksheet_mut(sheet)?.auto_filter = old_value;
                return Err(error);
            }
        };
        let mut diff_list = vec![Diff::SetAutoFilter {
            sheet,
            old_value: Box::new(old_value),
            new_value: Box::new(new_value),
        }];
        diff_list.extend(apply_diffs);
        // The rows that are still hidden and are not in the new range
        let hidden_rows = self.model.auto_filter_hidden_rows(sheet)?;
        for row in old_hidden_rows {
            if hidden_rows.binary_search(&row).is_err() && self.model.is_row_hidden(sheet, row)? {
                self.model.set_row_hidden(sheet, row, false)?;
                diff_list.push(Diff::SetRowHidden {
                    sheet,
                    row,
                    new_value: false,
                    old_value: true,
                });
            }
        }
        self.push_diff_list(diff_list);
        self.evaluate_if_not_paused();
        Ok(())
    }

    /// Removes the autofilter of the sheet and shows all the rows in its range.
    /// Rows that were sorted stay where they are.
    ///
    /// See also:
    /// * [crate::Model::delete_auto_filter]
    pub fn delete_auto_filter(&mut self, sheet: u32) -> Result<(), String> {
        let mut diff_list: Vec<Diff> = self
            .model
            .auto_filter_hidden_rows(sheet)?
            .into_iter()
            .map(|row| Diff::SetRowHidden {
                sheet,
                row,
                new_value: false,
                old_value: true,
            })
            .collect();
        let old_value = match self.model.delete_auto_filter(sheet)? {
            Some(auto_filter) => auto_filter,
            None => return Ok(()),
        };
        diff_list.push(Diff::SetAutoFilter {
            sheet,
            old_value: Box::new(Some(old_value)),
            new_value: Box::new(None),
        });
        self.push_diff_list(diff_list);
        self.evaluate_if_not_paused();
        Ok(())
    }

    /// Applies the autofilter of the sheet again. The filters are not live: this
    /// is needed after the cells in its range change.
    ///  * If there is a sort condition the rows of the range (all but the header)
    ///    are sorted. Only the cells in the range are moved, like Excel does: cells
    ///    outside of it, row heights and row styles stay where they are.
    ///  * The rows that satisfy the filters of all the columns are shown, the rest
    ///    are hidden. That includes the rows that were hidden by hand.
    ///
    /// See also:
    /// * [crate::Model::apply_auto_filter]
    pub fn apply_auto_filter(&mut self, sheet: u32) -> Result<(), String> {
        let diff_list = self.apply_auto_filter_diffs(sheet)?;
        if !diff_list.is_empty() {
            self.push_diff_list(diff_list);
            self.evaluate_if_not_paused();
        }
        Ok(())
    }

    /// Sorts, hides and shows the rows of the autofilter of the sheet.
    /// Returns the diffs of what it did.
    fn apply_auto_filter_diffs(&mut self, sheet: u32) -> Result<Vec<Diff>, String> {
        let mut diff_list = Vec::new();
        if let Some(sort) = self.model.auto_filter_sort_order(sheet)? {
            self.model.permute_rows(
                sheet,
                sort.first_row,
                sort.first_column,
                sort.last_column,
                &sort.order,
            )?;
            diff_list.push(Diff::SortRows {
                sheet,
                row: sort.first_row,
                first_column: sort.first_column,
                last_column: sort.last_column,
                order: sort.order,
            });
            // The filters are tested against the values after the sort
            self.evaluate_if_not_paused();
        }
        for (row, hidden) in self.model.auto_filter_hidden_changes(sheet)? {
            self.model.set_row_hidden(sheet, row, hidden)?;
            diff_list.push(Diff::SetRowHidden {
                sheet,
                row,
                new_value: hidden,
                old_value: !hidden,
            });
        }
        self.move_selection_to_visible_cell(sheet)?;
        Ok(diff_list)
    }
}
