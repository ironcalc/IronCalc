use pyo3::prelude::*;
use pyo3::types::PyDict;

use xlsx::base::types::{Link, SheetState, Style, Theme};
use xlsx::base::{DefinedNameEntry, Model, NamedFunctionEntry};
use xlsx::export::{save_to_icalc, save_to_xlsx, save_xlsx_to_writer};

use crate::types::PyCellType;
use crate::{area, cell_value_to_py, from_python, py_to_color, to_py_err, to_python};

/// A workbook model implementing the "raw" low level API. Nothing is
/// evaluated automatically: you need to call `evaluate` yourself. There is no
/// undo/redo history and no diffs are produced.
#[pyclass(name = "Model")]
pub struct PyModel {
    pub(crate) model: Model<'static>,
}

#[pymethods]
impl PyModel {
    // Persistence

    /// Saves the workbook to an xlsx file
    pub fn save_to_xlsx(&self, file: &str) -> PyResult<()> {
        save_to_xlsx(&self.model, file).map_err(to_py_err)
    }

    /// Saves the workbook to a file in the internal binary ic format
    pub fn save_to_icalc(&self, file: &str) -> PyResult<()> {
        save_to_icalc(&self.model, file).map_err(to_py_err)
    }

    /// Returns the workbook as bytes in the internal binary ic format
    pub fn to_bytes(&self) -> Vec<u8> {
        self.model.to_bytes()
    }

    /// Returns the workbook as bytes in xlsx format
    pub fn to_xlsx(&self) -> PyResult<Vec<u8>> {
        let writer = std::io::Cursor::new(Vec::new());
        let writer = save_xlsx_to_writer(&self.model, writer).map_err(to_py_err)?;
        Ok(writer.into_inner())
    }

    /// Evaluates the workbook
    pub fn evaluate(&mut self) {
        self.model.evaluate()
    }

    // Set values

    /// Sets an input in a cell, parsing it as a user would type it:
    /// "3.5" is a number, "Hello" a string, "=A1*2" a formula
    pub fn set_user_input(
        &mut self,
        sheet: u32,
        row: i32,
        column: i32,
        value: &str,
    ) -> PyResult<()> {
        self.model
            .set_user_input(sheet, row, column, value.to_string())
            .map_err(to_py_err)
    }

    /// Sets an array (spill) formula in the range
    pub fn set_user_array_formula(
        &mut self,
        sheet: u32,
        row: i32,
        column: i32,
        width: i32,
        height: i32,
        formula: &str,
    ) -> PyResult<()> {
        self.model
            .set_user_array_formula(sheet, row, column, width, height, formula)
            .map_err(to_py_err)
    }

    /// Sets a string value in a cell without input parsing
    pub fn update_cell_with_text(
        &mut self,
        sheet: u32,
        row: i32,
        column: i32,
        value: &str,
    ) -> PyResult<()> {
        self.model
            .update_cell_with_text(sheet, row, column, value)
            .map_err(to_py_err)
    }

    /// Sets a number in a cell without input parsing
    pub fn update_cell_with_number(
        &mut self,
        sheet: u32,
        row: i32,
        column: i32,
        value: f64,
    ) -> PyResult<()> {
        self.model
            .update_cell_with_number(sheet, row, column, value)
            .map_err(to_py_err)
    }

    /// Sets a boolean in a cell without input parsing
    pub fn update_cell_with_bool(
        &mut self,
        sheet: u32,
        row: i32,
        column: i32,
        value: bool,
    ) -> PyResult<()> {
        self.model
            .update_cell_with_bool(sheet, row, column, value)
            .map_err(to_py_err)
    }

    /// Sets a formula (i.e. "=A1*2") in a cell
    pub fn update_cell_with_formula(
        &mut self,
        sheet: u32,
        row: i32,
        column: i32,
        formula: &str,
    ) -> PyResult<()> {
        self.model
            .update_cell_with_formula(sheet, row, column, formula.to_string())
            .map_err(to_py_err)
    }

    /// Clears the contents of a single cell, keeping the formatting
    pub fn clear_cell_contents(&mut self, sheet: u32, row: i32, column: i32) -> PyResult<()> {
        self.model
            .range_clear_contents(&area(sheet, row, column, row, column))
            .map_err(to_py_err)
    }

    /// Clears the contents of all cells in the range, keeping the formatting
    pub fn range_clear_contents(
        &mut self,
        sheet: u32,
        start_row: i32,
        start_column: i32,
        end_row: i32,
        end_column: i32,
    ) -> PyResult<()> {
        self.model
            .range_clear_contents(&area(sheet, start_row, start_column, end_row, end_column))
            .map_err(to_py_err)
    }

    /// Clears contents and formatting of all cells in the range
    pub fn range_clear_all(
        &mut self,
        sheet: u32,
        start_row: i32,
        start_column: i32,
        end_row: i32,
        end_column: i32,
    ) -> PyResult<()> {
        self.model
            .range_clear_all(&area(sheet, start_row, start_column, end_row, end_column))
            .map_err(to_py_err)
    }

    // Get values

    /// Returns the content of a cell as the user would see it in the editor:
    /// the formula if there is one or the raw value otherwise
    pub fn get_cell_content(&self, sheet: u32, row: i32, column: i32) -> PyResult<String> {
        self.model
            .get_localized_cell_content(sheet, row, column)
            .map_err(to_py_err)
    }

    /// Returns the formula of a cell, if any
    pub fn get_cell_formula(&self, sheet: u32, row: i32, column: i32) -> PyResult<Option<String>> {
        self.model
            .get_cell_formula(sheet, row, column)
            .map_err(to_py_err)
    }

    /// Returns the value of a cell as a native Python value
    /// (None, str, float or bool)
    pub fn get_cell_value(
        &self,
        py: Python<'_>,
        sheet: u32,
        row: i32,
        column: i32,
    ) -> PyResult<Py<PyAny>> {
        let value = self
            .model
            .get_cell_value_by_index(sheet, row, column)
            .map_err(to_py_err)?;
        cell_value_to_py(py, value)
    }

    /// Returns the value of a cell referenced like "Sheet1!C4" as a native
    /// Python value (None, str, float or bool)
    pub fn get_cell_value_by_ref(&self, py: Python<'_>, cell_ref: &str) -> PyResult<Py<PyAny>> {
        let value = self
            .model
            .get_cell_value_by_ref(cell_ref)
            .map_err(to_py_err)?;
        cell_value_to_py(py, value)
    }

    /// Returns the type of the content of a cell
    pub fn get_cell_type(&self, sheet: u32, row: i32, column: i32) -> PyResult<PyCellType> {
        self.model
            .get_cell_type(sheet, row, column)
            .map(|cell_type| cell_type.into())
            .map_err(to_py_err)
    }

    /// Returns the formatted value of a cell (i.e. "$ 5.75")
    pub fn get_formatted_cell_value(&self, sheet: u32, row: i32, column: i32) -> PyResult<String> {
        self.model
            .get_formatted_cell_value(sheet, row, column)
            .map_err(to_py_err)
    }

    /// Returns the formatted value of a cell with the color its number format
    /// gives it: a dictionary with `text` and `color` (`#RRGGBB`, or None if
    /// the number format sets no color). The color of the number format takes
    /// precedence over the font color of the cell.
    pub fn get_formatted_cell<'py>(
        &self,
        py: Python<'py>,
        sheet: u32,
        row: i32,
        column: i32,
    ) -> PyResult<Bound<'py, PyDict>> {
        let formatted = self
            .model
            .get_formatted_cell(sheet, row, column)
            .map_err(to_py_err)?;
        let dict = PyDict::new(py);
        dict.set_item("text", formatted.text)?;
        dict.set_item("color", formatted.color)?;
        Ok(dict)
    }

    /// Returns True if the cell is empty
    pub fn is_empty_cell(&self, sheet: u32, row: i32, column: i32) -> PyResult<bool> {
        self.model
            .is_empty_cell(sheet, row, column)
            .map_err(to_py_err)
    }

    /// Returns all non-empty cells as a list of (sheet, row, column) tuples
    pub fn get_all_cells(&self) -> Vec<(u32, i32, i32)> {
        self.model
            .get_all_cells()
            .into_iter()
            .map(|c| (c.index, c.row, c.column))
            .collect()
    }

    /// Returns a markdown-like representation of the sheet, useful for debugging
    pub fn get_sheet_markup(&self, sheet: u32) -> PyResult<String> {
        self.model.get_sheet_markup(sheet).map_err(to_py_err)
    }

    /// Cycles the references touched by the cursor through the four
    /// absolute/relative states, Excel F4 style: A1 -> $A$1 -> A$1 -> $A1 -> A1.
    /// `start` and `end` are char offsets of the cursor/selection in `value`.
    /// Returns the new text together with the new cursor start and end:
    /// cycle_reference("=A1", 3, 3) returns ("=$A$1", 5, 5)
    pub fn cycle_reference(
        &self,
        value: &str,
        start: usize,
        end: usize,
    ) -> PyResult<(String, i32, i32)> {
        self.model
            .cycle_reference(value, start, end)
            .map_err(to_py_err)
    }

    // Styles

    /// Sets the style of a cell from a style dictionary
    pub fn set_cell_style(
        &mut self,
        sheet: u32,
        row: i32,
        column: i32,
        style: &Bound<'_, PyAny>,
    ) -> PyResult<()> {
        let style: Style = from_python(style)?;
        self.model
            .set_cell_style(sheet, row, column, &style)
            .map_err(to_py_err)
    }

    /// Returns the style of a cell as a dictionary
    pub fn get_cell_style<'py>(
        &self,
        py: Python<'py>,
        sheet: u32,
        row: i32,
        column: i32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let style = self
            .model
            .get_style_for_cell(sheet, row, column)
            .map_err(to_py_err)?;
        to_python(py, &style)
    }

    /// Sets the default style for a whole column
    pub fn set_column_style(
        &mut self,
        sheet: u32,
        column: i32,
        style: &Bound<'_, PyAny>,
    ) -> PyResult<()> {
        let style: Style = from_python(style)?;
        self.model
            .set_column_style(sheet, column, &style)
            .map_err(to_py_err)
    }

    /// Returns the default style of a column, if any
    pub fn get_column_style<'py>(
        &self,
        py: Python<'py>,
        sheet: u32,
        column: i32,
    ) -> PyResult<Option<Bound<'py, PyAny>>> {
        let style = self
            .model
            .get_column_style(sheet, column)
            .map_err(to_py_err)?;
        match style {
            Some(style) => Ok(Some(to_python(py, &style)?)),
            None => Ok(None),
        }
    }

    pub fn delete_column_style(&mut self, sheet: u32, column: i32) -> PyResult<()> {
        self.model
            .delete_column_style(sheet, column)
            .map_err(to_py_err)
    }

    /// Sets the default style for a whole row
    pub fn set_row_style(
        &mut self,
        sheet: u32,
        row: i32,
        style: &Bound<'_, PyAny>,
    ) -> PyResult<()> {
        let style: Style = from_python(style)?;
        self.model
            .set_row_style(sheet, row, &style)
            .map_err(to_py_err)
    }

    /// Returns the default style of a row, if any
    pub fn get_row_style<'py>(
        &self,
        py: Python<'py>,
        sheet: u32,
        row: i32,
    ) -> PyResult<Option<Bound<'py, PyAny>>> {
        let style = self.model.get_row_style(sheet, row).map_err(to_py_err)?;
        match style {
            Some(style) => Ok(Some(to_python(py, &style)?)),
            None => Ok(None),
        }
    }

    pub fn delete_row_style(&mut self, sheet: u32, row: i32) -> PyResult<()> {
        self.model.delete_row_style(sheet, row).map_err(to_py_err)
    }

    // Rows and columns

    pub fn insert_rows(&mut self, sheet: u32, row: i32, row_count: i32) -> PyResult<()> {
        self.model
            .insert_rows(sheet, row, row_count)
            .map_err(to_py_err)
    }

    pub fn insert_columns(&mut self, sheet: u32, column: i32, column_count: i32) -> PyResult<()> {
        self.model
            .insert_columns(sheet, column, column_count)
            .map_err(to_py_err)
    }

    pub fn delete_rows(&mut self, sheet: u32, row: i32, row_count: i32) -> PyResult<()> {
        self.model
            .delete_rows(sheet, row, row_count)
            .map_err(to_py_err)
    }

    pub fn delete_columns(&mut self, sheet: u32, column: i32, column_count: i32) -> PyResult<()> {
        self.model
            .delete_columns(sheet, column, column_count)
            .map_err(to_py_err)
    }

    pub fn get_column_width(&self, sheet: u32, column: i32) -> PyResult<f64> {
        self.model
            .get_column_width(sheet, column)
            .map_err(to_py_err)
    }

    pub fn get_row_height(&self, sheet: u32, row: i32) -> PyResult<f64> {
        self.model.get_row_height(sheet, row).map_err(to_py_err)
    }

    pub fn set_column_width(&mut self, sheet: u32, column: i32, width: f64) -> PyResult<()> {
        self.model
            .set_column_width(sheet, column, width)
            .map_err(to_py_err)
    }

    pub fn set_row_height(&mut self, sheet: u32, row: i32, height: f64) -> PyResult<()> {
        self.model
            .set_row_height(sheet, row, height)
            .map_err(to_py_err)
    }

    pub fn set_column_hidden(&mut self, sheet: u32, column: i32, hidden: bool) -> PyResult<()> {
        self.model
            .set_column_hidden(sheet, column, hidden)
            .map_err(to_py_err)
    }

    pub fn set_row_hidden(&mut self, sheet: u32, row: i32, hidden: bool) -> PyResult<()> {
        self.model
            .set_row_hidden(sheet, row, hidden)
            .map_err(to_py_err)
    }

    pub fn is_column_hidden(&self, sheet: u32, column: i32) -> PyResult<bool> {
        self.model
            .is_column_hidden(sheet, column)
            .map_err(to_py_err)
    }

    pub fn is_row_hidden(&self, sheet: u32, row: i32) -> PyResult<bool> {
        self.model.is_row_hidden(sheet, row).map_err(to_py_err)
    }

    // Frozen rows/columns

    pub fn get_frozen_columns_count(&self, sheet: u32) -> PyResult<i32> {
        self.model
            .get_frozen_columns_count(sheet)
            .map_err(to_py_err)
    }

    pub fn get_frozen_rows_count(&self, sheet: u32) -> PyResult<i32> {
        self.model.get_frozen_rows_count(sheet).map_err(to_py_err)
    }

    pub fn set_frozen_columns_count(&mut self, sheet: u32, column_count: i32) -> PyResult<()> {
        self.model
            .set_frozen_columns(sheet, column_count)
            .map_err(to_py_err)
    }

    pub fn set_frozen_rows_count(&mut self, sheet: u32, row_count: i32) -> PyResult<()> {
        self.model
            .set_frozen_rows(sheet, row_count)
            .map_err(to_py_err)
    }

    // Sheets

    /// Returns the list of sheets with their properties (name, state, color, ...)
    pub fn get_worksheets_properties<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        to_python(py, &self.model.get_worksheets_properties())
    }

    /// Sets the sheet tab color. Accepts None, "#RRGGBB" or [theme, tint]
    pub fn set_sheet_color(&mut self, sheet: u32, color: &Bound<'_, PyAny>) -> PyResult<()> {
        let color = py_to_color(color)?;
        self.model.set_sheet_color(sheet, &color).map_err(to_py_err)
    }

    /// Sets the sheet visibility state: "visible", "hidden" or "veryHidden"
    pub fn set_sheet_state(&mut self, sheet: u32, state: &str) -> PyResult<()> {
        let state = match state {
            "visible" => SheetState::Visible,
            "hidden" => SheetState::Hidden,
            "veryHidden" => SheetState::VeryHidden,
            _ => return Err(to_py_err(format!("Invalid sheet state: '{state}'"))),
        };
        self.model.set_sheet_state(sheet, state).map_err(to_py_err)
    }

    /// Adds a new sheet with the given name
    pub fn add_sheet(&mut self, sheet_name: &str) -> PyResult<()> {
        self.model.add_sheet(sheet_name).map_err(to_py_err)
    }

    /// Adds a new sheet with an automatically generated name
    pub fn new_sheet(&mut self) {
        self.model.new_sheet();
    }

    pub fn delete_sheet(&mut self, sheet: u32) -> PyResult<()> {
        self.model.delete_sheet(sheet).map_err(to_py_err)
    }

    pub fn rename_sheet(&mut self, sheet: u32, new_name: &str) -> PyResult<()> {
        self.model
            .rename_sheet_by_index(sheet, new_name)
            .map_err(to_py_err)
    }

    /// Returns the bounds of all non-empty cells as (min_row, max_row, min_column, max_column).
    /// For an empty sheet, returns (1, 1, 1, 1).
    pub fn get_sheet_dimensions(&self, sheet: u32) -> PyResult<(i32, i32, i32, i32)> {
        let worksheet = self.model.workbook.worksheet(sheet).map_err(to_py_err)?;
        let dimension = worksheet.dimension();
        Ok((
            dimension.min_row,
            dimension.max_row,
            dimension.min_column,
            dimension.max_column,
        ))
    }

    pub fn set_show_grid_lines(&mut self, sheet: u32, show_grid_lines: bool) -> PyResult<()> {
        self.model
            .set_show_grid_lines(sheet, show_grid_lines)
            .map_err(to_py_err)
    }

    // Links

    /// Returns the link attached to the cell as a dict or None if there isn't one.
    /// External links: {"type": "External", "target": "...", "tooltip": ...}
    /// Internal links: {"type": "Internal", "location": "...", "tooltip": ...}
    pub fn get_cell_link<'py>(
        &self,
        py: Python<'py>,
        sheet: u32,
        row: i32,
        column: i32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let link = self
            .model
            .get_cell_link(sheet, row, column)
            .map_err(to_py_err)?;
        to_python(py, &link)
    }

    /// Attaches a link to a cell, replacing the existing one if there was one.
    /// The link is only metadata: the text displayed in the cell is the cell content.
    pub fn set_cell_link(
        &mut self,
        sheet: u32,
        row: i32,
        column: i32,
        link: &Bound<'_, PyAny>,
    ) -> PyResult<()> {
        let link: Link = from_python(link)?;
        self.model
            .set_cell_link(sheet, row, column, link)
            .map_err(to_py_err)
    }

    /// Removes the link attached to the cell. It is not an error if the cell has no link.
    pub fn delete_cell_link(&mut self, sheet: u32, row: i32, column: i32) -> PyResult<()> {
        self.model
            .delete_cell_link(sheet, row, column)
            .map_err(to_py_err)
    }

    /// Returns all the links in the worksheet sorted by (row, column), each entry
    /// a dict with the cell and the link fields flattened:
    /// {"row": 2, "column": 2, "type": "External", "target": "...", "tooltip": None}
    pub fn get_links<'py>(&self, py: Python<'py>, sheet: u32) -> PyResult<Bound<'py, PyAny>> {
        let links = self.model.get_links_list(sheet).map_err(to_py_err)?;
        to_python(py, &links)
    }

    // Merged cells

    /// Merges the cells of the range into a single merged cell anchored at its
    /// top-left corner. At most one cell of the range may have content: its
    /// content, link and style move to the anchor.
    /// Fails if the range is a single cell, intersects an existing merged cell
    /// or an array formula, or contains more than one cell with content.
    pub fn merge_cells(
        &mut self,
        sheet: u32,
        start_row: i32,
        start_column: i32,
        end_row: i32,
        end_column: i32,
    ) -> PyResult<()> {
        self.model
            .merge_cells(&area(sheet, start_row, start_column, end_row, end_column))
            .map_err(to_py_err)
    }

    /// Same as `merge_cells` but the merged cell is also centered horizontally
    /// ("merge & center")
    pub fn merge_cells_center(
        &mut self,
        sheet: u32,
        start_row: i32,
        start_column: i32,
        end_row: i32,
        end_column: i32,
    ) -> PyResult<()> {
        self.model
            .merge_cells_center(&area(sheet, start_row, start_column, end_row, end_column))
            .map_err(to_py_err)
    }

    /// Merges each row of the range separately into a one-row-tall merged cell
    /// ("merge across"). All-or-nothing: if any row cannot be merged nothing changes.
    pub fn merge_cells_across(
        &mut self,
        sheet: u32,
        start_row: i32,
        start_column: i32,
        end_row: i32,
        end_column: i32,
    ) -> PyResult<()> {
        self.model
            .merge_cells_across(&area(sheet, start_row, start_column, end_row, end_column))
            .map_err(to_py_err)
    }

    /// Merges each column of the range separately into a one-column-wide merged
    /// cell ("merge down"). All-or-nothing: if any column cannot be merged nothing changes.
    pub fn merge_cells_down(
        &mut self,
        sheet: u32,
        start_row: i32,
        start_column: i32,
        end_row: i32,
        end_column: i32,
    ) -> PyResult<()> {
        self.model
            .merge_cells_down(&area(sheet, start_row, start_column, end_row, end_column))
            .map_err(to_py_err)
    }

    /// Removes every merged cell that intersects the range. The content of the
    /// anchors is kept. It is not an error if the range has no merged cells.
    pub fn unmerge_cells(
        &mut self,
        sheet: u32,
        start_row: i32,
        start_column: i32,
        end_row: i32,
        end_column: i32,
    ) -> PyResult<()> {
        self.model
            .unmerge_cells(&area(sheet, start_row, start_column, end_row, end_column))
            .map_err(to_py_err)
    }

    /// Returns the merged cells of the sheet as a list of dictionaries
    /// {"row", "column", "width", "height"} where (row, column) is the anchor
    pub fn get_merged_cells<'py>(
        &self,
        py: Python<'py>,
        sheet: u32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let merged_cells = self.model.get_merged_cells(sheet).map_err(to_py_err)?;
        to_python(py, &merged_cells)
    }

    // Defined names

    /// Returns the list of defined names as [{"name", "scope", "formula", "hidden", "comment"}]
    pub fn get_defined_name_list<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let data = self.model.get_defined_name_list();
        to_python(py, &data)
    }

    /// Creates a new defined name. Only `name` and `formula` are required:
    /// `scope` (a sheet index) defaults to a global name, `hidden` to False and
    /// `comment` to none. A hidden name works like any other but is not shown
    /// in the UI. The comment is free text of at most 255 characters.
    #[pyo3(signature = (name, formula, scope=None, hidden=false, comment=""))]
    pub fn new_defined_name(
        &mut self,
        name: &str,
        formula: &str,
        scope: Option<u32>,
        hidden: bool,
        comment: &str,
    ) -> PyResult<()> {
        self.model
            .new_defined_name(DefinedNameEntry {
                name: name.to_string(),
                scope,
                formula: formula.to_string(),
                hidden,
                comment: comment.to_string(),
            })
            .map_err(to_py_err)
    }

    /// Replaces the defined name `name` with scope `scope`: every field takes
    /// the new value, with the same defaults as `new_defined_name`.
    #[pyo3(signature = (name, scope, new_name, new_formula, new_scope=None, new_hidden=false, new_comment=""))]
    #[allow(clippy::too_many_arguments)]
    pub fn update_defined_name(
        &mut self,
        name: &str,
        scope: Option<u32>,
        new_name: &str,
        new_formula: &str,
        new_scope: Option<u32>,
        new_hidden: bool,
        new_comment: &str,
    ) -> PyResult<()> {
        self.model
            .update_defined_name(
                name,
                scope,
                DefinedNameEntry {
                    name: new_name.to_string(),
                    scope: new_scope,
                    formula: new_formula.to_string(),
                    hidden: new_hidden,
                    comment: new_comment.to_string(),
                },
            )
            .map_err(to_py_err)
    }

    #[pyo3(signature = (name, scope))]
    pub fn delete_defined_name(&mut self, name: &str, scope: Option<u32>) -> PyResult<()> {
        self.model
            .delete_defined_name(name, scope)
            .map_err(to_py_err)
    }

    // Named functions

    /// Returns the list of named functions as
    /// [{"name", "scope", "hidden", "description", "parameters", "formula"}], where each
    /// parameter is {"name", "description", "optional"}
    pub fn get_named_function_list<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let data = self.model.get_named_function_list();
        to_python(py, &data)
    }

    /// Creates a new named function. Only `name` and `formula` (the body) are
    /// required: `parameters` is a list of {"name", "description", "optional"}
    /// dicts where only "name" is required, `scope` (a sheet index) defaults
    /// to a workbook function, `hidden` to False and `description` to none.
    /// A hidden function works like any other but is not shown in the UI.
    #[pyo3(signature = (name, formula, parameters=None, scope=None, hidden=false, description=""))]
    #[allow(clippy::too_many_arguments)]
    pub fn new_named_function(
        &mut self,
        name: &str,
        formula: &str,
        parameters: Option<&Bound<'_, PyAny>>,
        scope: Option<u32>,
        hidden: bool,
        description: &str,
    ) -> PyResult<()> {
        let parameters = match parameters {
            Some(parameters) => from_python(parameters)?,
            None => Vec::new(),
        };
        self.model
            .new_named_function(NamedFunctionEntry {
                name: name.to_string(),
                scope,
                hidden,
                description: description.to_string(),
                parameters,
                formula: formula.to_string(),
            })
            .map_err(to_py_err)
    }

    /// Replaces the named function `name` with scope `scope`: every field
    /// takes the new value, with the same defaults as `new_named_function`.
    /// A renamed function is renamed in every formula that uses it.
    #[pyo3(signature = (name, scope, new_name, new_formula, new_parameters=None, new_scope=None, new_hidden=false, new_description=""))]
    #[allow(clippy::too_many_arguments)]
    pub fn update_named_function(
        &mut self,
        name: &str,
        scope: Option<u32>,
        new_name: &str,
        new_formula: &str,
        new_parameters: Option<&Bound<'_, PyAny>>,
        new_scope: Option<u32>,
        new_hidden: bool,
        new_description: &str,
    ) -> PyResult<()> {
        let parameters = match new_parameters {
            Some(parameters) => from_python(parameters)?,
            None => Vec::new(),
        };
        self.model
            .update_named_function(
                name,
                scope,
                NamedFunctionEntry {
                    name: new_name.to_string(),
                    scope: new_scope,
                    hidden: new_hidden,
                    description: new_description.to_string(),
                    parameters,
                    formula: new_formula.to_string(),
                },
            )
            .map_err(to_py_err)
    }

    /// Deletes a named function. Cells using it evaluate to #NAME?.
    #[pyo3(signature = (name, scope))]
    pub fn delete_named_function(&mut self, name: &str, scope: Option<u32>) -> PyResult<()> {
        self.model
            .delete_named_function(name, scope)
            .map_err(to_py_err)
    }

    /// Checks a named function being created or, when `current_name` is
    /// given, the one with that name and scope `current_scope` being edited.
    /// Returns the problems found field by field as
    /// {"name", "parameters", "formula", "warnings"}. The
    /// function can be saved when "name" is None, every entry of "parameters"
    /// is None and "formula" is empty.
    #[pyo3(signature = (name, formula, parameters=None, scope=None, description="", current_name=None, current_scope=None))]
    #[allow(clippy::too_many_arguments)]
    pub fn check_named_function<'py>(
        &mut self,
        py: Python<'py>,
        name: &str,
        formula: &str,
        parameters: Option<&Bound<'_, PyAny>>,
        scope: Option<u32>,
        description: &str,
        current_name: Option<&str>,
        current_scope: Option<u32>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let parameters = match parameters {
            Some(parameters) => from_python(parameters)?,
            None => Vec::new(),
        };
        let entry = NamedFunctionEntry {
            name: name.to_string(),
            scope,
            hidden: false,
            description: description.to_string(),
            parameters,
            formula: formula.to_string(),
        };
        let current = current_name.map(|current_name| (current_name, current_scope));
        let check = self.model.check_named_function(&entry, current);
        to_python(py, &check)
    }

    /// The number of cells whose formula uses the named function
    #[pyo3(signature = (name, scope))]
    pub fn named_function_usage_count(&self, name: &str, scope: Option<u32>) -> PyResult<usize> {
        self.model
            .named_function_usage_count(name, scope)
            .map_err(to_py_err)
    }

    // Workbook properties

    /// Returns the workbook theme
    pub fn get_theme<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        to_python(py, &self.model.get_theme())
    }

    /// Sets the workbook theme
    pub fn set_theme(&mut self, theme: &Bound<'_, PyAny>) -> PyResult<()> {
        let theme: Theme = from_python(theme)?;
        self.model.set_theme(theme);
        Ok(())
    }

    pub fn get_timezone(&self) -> String {
        self.model.get_timezone()
    }

    pub fn set_timezone(&mut self, timezone: &str) -> PyResult<()> {
        self.model.set_timezone(timezone).map_err(to_py_err)
    }

    pub fn get_locale(&self) -> String {
        self.model.get_locale()
    }

    pub fn set_locale(&mut self, locale: &str) -> PyResult<()> {
        self.model.set_locale(locale).map_err(to_py_err)
    }

    /// Returns the date system of the workbook: "IronCalc" (the default, serial
    /// 0 is 1899-12-30 and negative serials are dates before it), "Excel1900"
    /// (Excel's default, with its 29 February 1900) or "Excel1904" (serial 0 is
    /// 1904-01-01).
    pub fn get_date_system(&self) -> String {
        self.model.get_date_system().to_string()
    }

    /// Sets the date system of the workbook. The stored values do not change,
    /// so existing dates are read in the new system.
    pub fn set_date_system(&mut self, date_system: &str) -> PyResult<()> {
        let date_system = date_system.parse().map_err(to_py_err)?;
        self.model.set_date_system(date_system);
        Ok(())
    }

    pub fn get_language(&self) -> String {
        self.model.get_language()
    }

    pub fn set_language(&mut self, language: &str) -> PyResult<()> {
        self.model.set_language(language).map_err(to_py_err)
    }

    /// Returns locale dependent formatting settings (currency, date formats, ...)
    pub fn get_fmt_settings<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let settings: crate::FmtSettings = self.model.get_fmt_settings().into();
        to_python(py, &settings)
    }

    /// Returns the cell the workbook focuses on when it is opened
    pub fn get_focus_on_open(&self) -> Option<(u32, i32, i32)> {
        self.model.get_focus_on_open()
    }

    /// Sets the cell the workbook focuses on when it is opened
    pub fn set_focus_on_open(&mut self, focus: Option<(u32, i32, i32)>) -> PyResult<()> {
        self.model.set_focus_on_open(focus).map_err(to_py_err)
    }

    #[allow(clippy::panic)]
    pub fn test_panic(&self) -> PyResult<()> {
        panic!("This function panics for testing panic handling");
    }
}
