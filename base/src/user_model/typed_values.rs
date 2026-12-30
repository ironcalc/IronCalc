use std::borrow::Cow;

use crate::{
    expressions::utils::{is_valid_column_number, is_valid_row},
    language::get_default_language,
    locale::get_default_locale,
    model::CellStructure,
    types::{Cell, TypedCellValue},
};

use super::{common::UserModel, history::Diff};

impl<'a> UserModel<'a> {
    /// Sets the text of a cell as it is. Unlike [UserModel::set_user_input] the text is not
    /// parsed, so "001", "=1+1" and "3/4" stay text. The cell keeps its style, except for the
    /// quote prefix, which is added when the text would read as a number, a boolean or a
    /// formula, and removed otherwise.
    ///
    /// This and the other typed setters ([UserModel::set_cell_number],
    /// [UserModel::set_cell_boolean], [UserModel::set_cell_formula] and
    /// [UserModel::set_cells_batch]) are recorded in the undo history and sent to other models
    /// like [UserModel::set_user_input], and evaluate the model unless evaluation is paused.
    /// Like [UserModel::set_user_input] they clear the spill the cell is part of and refuse a
    /// cell covered by a merged cell or inside an array formula.
    pub fn set_cell_text(
        &mut self,
        sheet: u32,
        row: i32,
        column: i32,
        value: &str,
    ) -> Result<(), String> {
        let cells = [(row, column, TypedCellValue::Text(value.to_string()))];
        self.set_typed_values(sheet, &cells)
            .map_err(|(_, error)| error)
    }

    /// Sets a number in a cell, keeping its style. See [UserModel::set_cell_text].
    pub fn set_cell_number(
        &mut self,
        sheet: u32,
        row: i32,
        column: i32,
        value: f64,
    ) -> Result<(), String> {
        let cells = [(row, column, TypedCellValue::Number(value))];
        self.set_typed_values(sheet, &cells)
            .map_err(|(_, error)| error)
    }

    /// Sets a boolean in a cell, keeping its style. See [UserModel::set_cell_text].
    pub fn set_cell_boolean(
        &mut self,
        sheet: u32,
        row: i32,
        column: i32,
        value: bool,
    ) -> Result<(), String> {
        let cells = [(row, column, TypedCellValue::Boolean(value))];
        self.set_typed_values(sheet, &cells)
            .map_err(|(_, error)| error)
    }

    /// Sets a formula, which must start with "=", in a cell, keeping its style. The formula is
    /// read in English with the "en" locale (`,` between arguments, `.` for decimals) whatever
    /// the language and locale of the model, and so is it when the change is redone or applied
    /// on another model. Unlike [UserModel::set_user_input] the number format is not changed to
    /// suit the formula. See [UserModel::set_cell_text].
    pub fn set_cell_formula(
        &mut self,
        sheet: u32,
        row: i32,
        column: i32,
        formula: &str,
    ) -> Result<(), String> {
        let cells = [(row, column, TypedCellValue::Formula(formula.to_string()))];
        self.set_typed_values(sheet, &cells)
            .map_err(|(_, error)| error)
    }

    /// Sets cells of a sheet, each `(row, column, value)` as the typed setter for its value
    /// would set it (see [UserModel::set_cell_text]), as a single change: one undo step,
    /// evaluated once at the end, unless evaluation is paused. The cells are set in order, so
    /// if one appears twice the last value stays.
    ///
    /// All the cells are checked before any is set. If one cannot be set, nothing is changed
    /// and the error starts with "Cell <index>:", `index` being its position in `cells`.
    pub fn set_cells_batch(
        &mut self,
        sheet: u32,
        cells: &[(i32, i32, TypedCellValue)],
    ) -> Result<(), String> {
        self.set_typed_values(sheet, cells)
            .map_err(|(index, error)| format!("Cell {index}: {error}"))
    }

    // Sets the cells as one change. On error, the index of the cell that failed and why.
    fn set_typed_values(
        &mut self,
        sheet: u32,
        cells: &[(i32, i32, TypedCellValue)],
    ) -> Result<(), (usize, String)> {
        for (index, (row, column, value)) in cells.iter().enumerate() {
            self.check_typed_value(sheet, *row, *column, value)
                .map_err(|error| (index, error))?;
        }
        if cells.is_empty() {
            return Ok(());
        }
        let mut diff_list = Vec::with_capacity(cells.len());
        for (index, (row, column, value)) in cells.iter().enumerate() {
            let (row, column) = (*row, *column);
            let old_value = self
                .model
                .workbook
                .worksheet(sheet)
                .map_err(|error| (index, error))?
                .cell(row, column)
                .map(Cow::into_owned);
            let old_value = match old_value {
                // As in `set_user_input`: the value of a spill cell belongs to its anchor
                Some(Cell::SpillCell { .. }) => None,
                Some(cell) => Some(cell),
                // A cell that is not there has the style of its row or column. Writing a text
                // can add the quote prefix to it, which undo must take away.
                None => Some(Cell::EmptyCell {
                    s: self
                        .model
                        .get_cell_style_index(sheet, row, column)
                        .map_err(|error| (index, error))?,
                }),
            };
            let result = self.write_typed_value(sheet, row, column, value);
            diff_list.push(Diff::SetCellTypedValue {
                sheet,
                row,
                column,
                new_value: value.clone(),
                old_value: Box::new(old_value),
            });
            if let Err(error) = result {
                // The cells were checked first, so this is not expected. Put back what was
                // written, this cell included, so that a failed change leaves nothing behind.
                self.apply_undo_diff_list(&diff_list)
                    .map_err(|undo_error| (index, format!("{error} ({undo_error})")))?;
                return Err((index, error));
            }
        }
        self.evaluate_if_not_paused();
        self.push_diff_list(diff_list);
        Ok(())
    }

    // Checks, without changing anything, that `value` can be written to the cell
    fn check_typed_value(
        &self,
        sheet: u32,
        row: i32,
        column: i32,
        value: &TypedCellValue,
    ) -> Result<(), String> {
        if !is_valid_column_number(column) {
            return Err("Invalid column".to_string());
        }
        if !is_valid_row(row) {
            return Err("Invalid row".to_string());
        }
        if let TypedCellValue::Formula(formula) = value {
            if self.model.formula_without_prefix(formula).is_none() {
                return Err(format!("\"{formula}\" is not a valid formula"));
            }
        }
        // The cells `Model::prepare_cell_for_user_input` refuses
        let worksheet = self.model.workbook.worksheet(sheet)?;
        if worksheet.is_covered_cell(row, column) {
            return Err("Cannot edit a cell that is part of a merged cell".to_string());
        }
        match worksheet.get_cell_structure(row, column)? {
            CellStructure::ArrayFormula {
                range: (width, height),
            } if width > 1 || height > 1 => {
                Err("Cannot write in a cell that is part of an array formula".to_string())
            }
            CellStructure::SpillArray { .. } => {
                Err("Cannot write in a cell that is part of an array formula".to_string())
            }
            _ => Ok(()),
        }
    }

    // Writes `value` to the cell, clearing the spill the cell is part of. Used to set a
    // typed value and to redo it.
    pub(super) fn write_typed_value(
        &mut self,
        sheet: u32,
        row: i32,
        column: i32,
        value: &TypedCellValue,
    ) -> Result<(), String> {
        self.model.prepare_cell_for_user_input(sheet, row, column)?;
        match value {
            TypedCellValue::Text(text) => {
                self.model.update_cell_with_text(sheet, row, column, text)
            }
            TypedCellValue::Number(number) => self
                .model
                .update_cell_with_number(sheet, row, column, *number),
            TypedCellValue::Boolean(boolean) => self
                .model
                .update_cell_with_bool(sheet, row, column, *boolean),
            TypedCellValue::Formula(formula) => {
                let locale = self.model.locale;
                let language = self.model.language;
                self.model.parser.set_locale(get_default_locale());
                self.model.parser.set_language(get_default_language());
                let result =
                    self.model
                        .update_cell_with_formula(sheet, row, column, formula.to_string());
                self.model.parser.set_locale(locale);
                self.model.parser.set_language(language);
                result
            }
        }
    }
}
