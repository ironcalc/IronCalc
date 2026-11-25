use crate::filter_types::AutoFilter;

use super::{common::UserModel, history::Diff};

impl<'a> UserModel<'a> {
    /// Returns the autofilter of the sheet, if any
    pub fn get_auto_filter(&self, sheet: u32) -> Result<Option<AutoFilter>, String> {
        self.model.get_auto_filter(sheet)
    }

    /// Sets the autofilter of the sheet, replacing the existing one if any.
    ///
    /// Note that this only stores the criteria, it does not hide or sort any row.
    ///
    /// See also:
    /// * [UserModel::apply_auto_filter]
    /// * [UserModel::delete_auto_filter]
    /// * [crate::Model::set_auto_filter]
    pub fn set_auto_filter(&mut self, sheet: u32, auto_filter: AutoFilter) -> Result<(), String> {
        let old_value = self.model.set_auto_filter(sheet, auto_filter)?;
        let new_value = self.model.get_auto_filter(sheet)?;
        self.push_diff_list(vec![Diff::SetAutoFilter {
            sheet,
            old_value: Box::new(old_value),
            new_value: Box::new(new_value),
        }]);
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

    /// Applies the autofilter of the sheet:
    ///  * If there is a sort condition the rows of the range (all but the header)
    ///    are sorted. Only the cells in the range are moved, like Excel does: cells
    ///    outside of it, row heights and row styles stay where they are.
    ///  * The rows that satisfy the filters of all the columns are shown, the rest are hidden.
    ///
    /// See also:
    /// * [crate::Model::apply_auto_filter]
    pub fn apply_auto_filter(&mut self, sheet: u32) -> Result<(), String> {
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
        if !diff_list.is_empty() {
            self.push_diff_list(diff_list);
            self.evaluate_if_not_paused();
        }
        Ok(())
    }
}
