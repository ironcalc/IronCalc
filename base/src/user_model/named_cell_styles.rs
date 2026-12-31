use std::collections::{BTreeSet, HashSet};

use crate::{
    constants::{LAST_COLUMN, LAST_ROW},
    types::{Style, StyleIncludes},
    user_model::history::Diff,
    UserModel,
};

impl<'a> UserModel<'a> {
    /// Returns the list of all named style names.
    pub fn get_named_style_list(&self) -> Vec<String> {
        self.model.get_named_style_list()
    }

    /// Returns the `Style` associated with the named style.
    pub fn get_named_style(&self, name: &str) -> Result<Style, String> {
        self.model.get_named_style(name)
    }

    /// Creates a new named style. `includes` selects which formatting
    /// categories the style carries (Excel's "Style Includes" checkboxes);
    /// use `StyleIncludes::default()` for a full style.
    /// Fails if a style with that name already exists.
    pub fn create_named_style(
        &mut self,
        name: &str,
        style: &Style,
        includes: StyleIncludes,
    ) -> Result<(), String> {
        self.model.create_named_style(name, style, includes)?;
        self.push_diff_list(vec![Diff::CreateNamedStyle {
            name: name.to_string(),
            style: Box::new(style.clone()),
            includes,
        }]);
        Ok(())
    }

    /// Deletes a named style. Fails if the style does not exist or is built-in.
    /// Cells that used this style keep their formatting.
    pub fn delete_named_style(&mut self, name: &str) -> Result<(), String> {
        let old_xf_id = self.model.workbook.styles.get_xf_id_by_name(name)?;
        if self.model.workbook.styles.is_builtin_style(name) {
            return Err(format!("Cannot delete built-in style '{name}'"));
        }
        // The cells, rows and columns based on the named style go to the
        // default one (the empty name stands for it), keeping their
        // formatting. They go first, so that undoing brings the named style
        // back before it bases them on it again.
        let mut diff_list = Vec::new();
        let style_indices: HashSet<i32> = (0..)
            .zip(&self.model.workbook.styles.cell_xfs)
            .filter(|(_, cell_xf)| cell_xf.xf_id == old_xf_id)
            .map(|(index, _)| index)
            .collect();
        for sheet in 0..self.model.workbook.worksheets.len() as u32 {
            let worksheet = self.model.workbook.worksheet(sheet)?;
            let columns: Vec<i32> = worksheet
                .cols
                .iter()
                .filter(|col| col.style.is_some_and(|s| style_indices.contains(&s)))
                .flat_map(|col| col.min..=col.max)
                .collect();
            let rows: Vec<i32> = worksheet
                .rows
                .iter()
                .filter(|r| style_indices.contains(&r.s))
                .map(|r| r.r)
                .collect();
            let mut cells = Vec::new();
            for row in worksheet.sheet_data.rows() {
                for (column, cell) in worksheet.sheet_data.cells_in_row(row) {
                    if style_indices.contains(&cell.get_style()) {
                        cells.push((row, column));
                    }
                }
            }
            for column in columns {
                self.model.set_column_named_style(sheet, column, "")?;
                self.push_column_named_style_diff(sheet, column, name.to_string(), &mut diff_list)?;
            }
            for row in rows {
                self.model.set_row_named_style(sheet, row, "")?;
                self.push_row_named_style_diff(sheet, row, name.to_string(), &mut diff_list)?;
            }
            for (row, column) in cells {
                self.set_cell_named_style(sheet, row, column, "", &mut diff_list)?;
            }
        }
        self.model.delete_named_style(name)?;
        diff_list.push(Diff::DeleteNamedStyle {
            name: name.to_string(),
            old_xf_id,
        });
        self.push_diff_list(diff_list);
        Ok(())
    }

    /// Updates the formatting, the included categories and optionally the
    /// name of a named style.
    /// All cells, rows, and columns using the style pick up the new formatting.
    /// Fails if the style does not exist, is built-in, or if `new_name` is already taken.
    pub fn update_named_style(
        &mut self,
        name: &str,
        new_name: &str,
        style: &Style,
        includes: StyleIncludes,
    ) -> Result<(), String> {
        let old_style = self.model.get_named_style(name)?;
        let old_includes = self.model.get_named_style_includes(name)?;
        self.model
            .update_named_style(name, new_name, style, includes)?;
        self.push_diff_list(vec![Diff::UpdateNamedStyle {
            name: name.to_string(),
            new_name: new_name.to_string(),
            old_style: Box::new(old_style),
            new_style: Box::new(style.clone()),
            old_includes,
            new_includes: includes,
        }]);
        Ok(())
    }

    /// Returns which formatting categories the named style includes.
    pub fn get_named_style_includes(&self, name: &str) -> Result<StyleIncludes, String> {
        self.model.get_named_style_includes(name)
    }

    /// Returns all Excel built-in named styles as `(name, Style)` pairs.
    /// These are static definitions that are not stored in the workbook until a user applies one.
    pub fn get_builtin_named_styles(&self) -> Vec<(String, Style)> {
        crate::builtin_styles::builtin_named_styles()
            .into_iter()
            .map(|(name, style, _)| (name, style))
            .collect()
    }

    /// Applies a named style (custom or built-in) to the current selection.
    ///
    /// If the style is not in the model but is a known built-in, it is first added to the
    /// model's style table, then applied to every cell in the selection with undo support.
    pub fn on_apply_named_style(&mut self, name: &str) -> Result<(), String> {
        let mut diff_list = Vec::new();

        // Ensure the style exists in the model, adding it from builtins if needed.
        // Only fall back to the builtins when the name is genuinely absent;
        // errors on an existing style (e.g. an invalid xf id in a malformed
        // workbook) must surface as-is.
        if self.model.workbook.styles.get_xf_id_by_name(name).is_err() {
            let (style, includes) = crate::builtin_styles::get_builtin_style(name)
                .ok_or_else(|| format!("Named style '{name}' not found"))?;
            self.model
                .workbook
                .styles
                .create_named_style(name, &style, includes)?;
            diff_list.push(Diff::CreateNamedStyle {
                name: name.to_string(),
                style: Box::new(style),
                includes,
            });
        }

        // Resolve the selection range.
        let sheet = self.view.sheet;
        let range = self.sheet_view(sheet)?.range;

        let [row_start, column_start, row_end, column_end] = range;
        if row_start == 1 && row_end == LAST_ROW {
            // Full columns
            for column in column_start..=column_end {
                self.apply_named_style_to_column(sheet, column, name, &mut diff_list)?;
            }
        } else if column_start == 1 && column_end == LAST_COLUMN {
            // Full rows
            for row in row_start..=row_end {
                self.apply_named_style_to_row(sheet, row, name, &mut diff_list)?;
            }
        } else {
            for row in row_start..=row_end {
                for column in column_start..=column_end {
                    self.apply_named_style_to_cell(sheet, row, column, name, &mut diff_list)?;
                }
            }
        }
        self.push_diff_list(diff_list);
        Ok(())
    }

    // Applies the named style to the cell: only the categories the style
    // includes are stamped, the rest of the cell's formatting is kept.
    fn apply_named_style_to_cell(
        &mut self,
        sheet: u32,
        row: i32,
        column: i32,
        name: &str,
        diff_list: &mut Vec<Diff>,
    ) -> Result<(), String> {
        let old_value = self.model.get_cell_style_or_none(sheet, row, column)?;
        let old_name = self.model.get_cell_named_style(sheet, row, column)?;
        self.model
            .set_cell_style_by_name(sheet, row, column, name)?;
        diff_list.push(Diff::ApplyNamedStyle {
            sheet,
            row,
            column,
            old_value: Box::new(old_value),
            name: name.to_string(),
        });
        self.push_named_style_diff(sheet, row, column, old_name, diff_list)
    }

    // Applies the named style to the column and to the cells in it that have
    // a style of their own
    fn apply_named_style_to_column(
        &mut self,
        sheet: u32,
        column: i32,
        name: &str,
        diff_list: &mut Vec<Diff>,
    ) -> Result<(), String> {
        // The cells with a style of their own: those that exist and those
        // in a row with a style, that takes precedence over the column's
        let worksheet = self.model.workbook.worksheet(sheet)?;
        let mut rows: BTreeSet<i32> = worksheet
            .rows
            .iter()
            .filter(|r| r.custom_format)
            .map(|r| r.r)
            .collect();
        for row in worksheet.sheet_data.rows() {
            if worksheet.cell(row, column).is_some() {
                rows.insert(row);
            }
        }
        for row in rows {
            self.apply_named_style_to_cell(sheet, row, column, name, diff_list)?;
        }

        let old_value = self.model.get_column_style(sheet, column)?;
        let old_name = self.model.get_column_named_style(sheet, column)?;
        self.model.set_sheet_column_style(sheet, column, name)?;
        let new_value = self
            .model
            .get_column_style(sheet, column)?
            .unwrap_or_default();
        diff_list.push(Diff::SetColumnStyle {
            sheet,
            column,
            old_value: Box::new(old_value),
            new_value: Box::new(new_value),
        });
        self.push_column_named_style_diff(sheet, column, old_name, diff_list)
    }

    // Applies the named style to the row and to the cells in it that have a
    // style of their own
    fn apply_named_style_to_row(
        &mut self,
        sheet: u32,
        row: i32,
        name: &str,
        diff_list: &mut Vec<Diff>,
    ) -> Result<(), String> {
        // The cells with a style of their own: those that exist and those
        // in a column with a style, that the style of the row would hide.
        // They go first, while they still show the style of their column.
        let worksheet = self.model.workbook.worksheet(sheet)?;
        let mut columns: BTreeSet<i32> = worksheet
            .sheet_data
            .columns_in_row(row)
            .into_iter()
            .collect();
        for col in worksheet.cols.iter().filter(|col| col.style.is_some()) {
            columns.extend(col.min..=col.max);
        }
        for column in columns {
            self.apply_named_style_to_cell(sheet, row, column, name, diff_list)?;
        }

        let old_value = self.model.get_row_style(sheet, row)?;
        let old_name = self.model.get_row_named_style(sheet, row)?;
        self.model.set_sheet_row_style(sheet, row, name)?;
        let new_value = self.model.get_row_style(sheet, row)?.unwrap_or_default();
        diff_list.push(Diff::SetRowStyle {
            sheet,
            row,
            old_value: Box::new(old_value),
            new_value: Box::new(new_value),
        });
        self.push_row_named_style_diff(sheet, row, old_name, diff_list)
    }

    // Records that the named style of the column changed, if it is no
    // longer `old_value`
    pub(crate) fn push_column_named_style_diff(
        &self,
        sheet: u32,
        column: i32,
        old_value: String,
        diff_list: &mut Vec<Diff>,
    ) -> Result<(), String> {
        let new_value = self.model.get_column_named_style(sheet, column)?;
        if new_value != old_value {
            diff_list.push(Diff::SetColumnNamedStyle {
                sheet,
                column,
                old_value,
                new_value,
            });
        }
        Ok(())
    }

    // Records that the named style of the row changed, if it is no longer
    // `old_value`
    pub(crate) fn push_row_named_style_diff(
        &self,
        sheet: u32,
        row: i32,
        old_value: String,
        diff_list: &mut Vec<Diff>,
    ) -> Result<(), String> {
        let new_value = self.model.get_row_named_style(sheet, row)?;
        if new_value != old_value {
            diff_list.push(Diff::SetRowNamedStyle {
                sheet,
                row,
                old_value,
                new_value,
            });
        }
        Ok(())
    }

    // Bases the cell on the named style `name`, keeping its formatting (see
    // [Model::set_cell_named_style]), and records the change if there is one
    pub(crate) fn set_cell_named_style(
        &mut self,
        sheet: u32,
        row: i32,
        column: i32,
        name: &str,
        diff_list: &mut Vec<Diff>,
    ) -> Result<(), String> {
        let old_value = self.model.get_cell_named_style(sheet, row, column)?;
        self.model.set_cell_named_style(sheet, row, column, name)?;
        self.push_named_style_diff(sheet, row, column, old_value, diff_list)
    }

    // Records that the named style of the cell changed, if it is no longer
    // `old_value`
    pub(crate) fn push_named_style_diff(
        &self,
        sheet: u32,
        row: i32,
        column: i32,
        old_value: String,
        diff_list: &mut Vec<Diff>,
    ) -> Result<(), String> {
        let new_value = self.model.get_cell_named_style(sheet, row, column)?;
        if new_value != old_value {
            diff_list.push(Diff::SetCellNamedStyle {
                sheet,
                row,
                column,
                old_value,
                new_value,
            });
        }
        Ok(())
    }
}
