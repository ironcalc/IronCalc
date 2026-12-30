use serde::Serialize;
use wasm_bindgen::{
    prelude::{wasm_bindgen, JsError},
    JsValue,
};

use ironcalc_base::{
    autofilters::types::AutoFilter,
    cf_types::CfRuleInput,
    colors,
    expressions::{
        lexer::util::get_tokens as tokenizer,
        parser::stringify::to_english_string,
        token::Error,
        types::{Area, CellReferenceRC},
        utils::{
            column_to_number, is_valid_column_number, is_valid_row, number_to_column,
            quote_name as quote_name_ic,
        },
    },
    language::get_default_language,
    types::{Cell, CellType, Color, FormulaValue, Link, SpillValue, Style, StyleIncludes},
    worksheet::NavigationDirection,
    BorderArea, ClipboardData, DefinedNameEntry, NamedFunctionEntry, UserModel as BaseModel,
    COLUMN_WIDTH_FACTOR, DEFAULT_COLUMN_WIDTH, DEFAULT_ROW_HEIGHT, ROW_HEIGHT_FACTOR,
};

fn to_js_error(error: String) -> JsError {
    JsError::new(&error.to_string())
}

/// Return an array with a list of all the tokens from a formula
/// This is used by the UI to color them according to a theme.
#[wasm_bindgen(js_name = "getTokens", unchecked_return_type = "MarkedToken[]")]
pub fn get_tokens(formula: &str) -> Result<JsValue, JsError> {
    let tokens = tokenizer(formula);
    serde_wasm_bindgen::to_value(&tokens).map_err(JsError::from)
}

#[wasm_bindgen(js_name = "columnNameFromNumber")]
pub fn column_name_from_number(column: i32) -> Result<String, JsError> {
    match number_to_column(column) {
        Some(c) => Ok(c),
        None => Err(JsError::new("Invalid column number")),
    }
}

#[wasm_bindgen(js_name = "columnNumberFromName")]
pub fn column_number_from_name(column: &str) -> Result<i32, JsError> {
    match column_to_number(column) {
        Ok(c) => Ok(c),
        Err(_) => Err(JsError::new("Invalid column name")),
    }
}

#[wasm_bindgen(js_name = "quoteName")]
pub fn quote_name(name: &str) -> String {
    quote_name_ic(name)
}

/// Gets all timezones
#[wasm_bindgen(js_name = "getAllTimezones")]
pub fn get_all_timezones() -> Vec<String> {
    ironcalc_base::get_all_timezones()
}

/// Gets all supported locales
#[wasm_bindgen(js_name = "getSupportedLocales")]
pub fn get_supported_locales() -> Vec<String> {
    ironcalc_base::get_supported_locales()
}

/// Returns the list of builtin themes with their color slots.
#[wasm_bindgen(js_name = "getThemeList", unchecked_return_type = "IronCalcTheme[]")]
#[allow(clippy::unwrap_used)]
pub fn get_theme_list() -> JsValue {
    serde_wasm_bindgen::to_value(&ironcalc_base::themes::builtin_themes()).unwrap()
}

/// Tint algorithm
#[wasm_bindgen(js_name = "hexWithTintToRgb")]
pub fn hex_with_tint_to_rgb(hex: &str, tint: f64) -> String {
    colors::hex_with_tint_to_rgb(hex, tint)
}

/// Consecutive rows or columns (`first..=last`, 1-based) sharing a size in
/// pixels. Hidden ones have size 0.
#[derive(Serialize)]
struct SizeRun {
    first: i32,
    last: i32,
    size: f64,
}

/// The sizes along one axis of a sheet: the runs with a non-default size.
/// Everything not covered by a run has the default size.
#[derive(Serialize)]
struct AxisSizes {
    default_size: f64,
    runs: Vec<SizeRun>,
}

/// The cell a workbook focuses on when it is opened.
#[derive(Serialize)]
struct FocusOnOpen {
    sheet: u32,
    row: i32,
    column: i32,
}

#[derive(Serialize)]
struct FmtSettings {
    currency: String,
    currency_format: String,
    short_date: String,
    short_date_example: String,
    long_date: String,
    long_date_example: String,
    number_fmt: String,
    number_example: String,
}

impl From<ironcalc_base::FmtSettings> for FmtSettings {
    fn from(settings: ironcalc_base::FmtSettings) -> Self {
        FmtSettings {
            currency: settings.currency,
            currency_format: settings.currency_format,
            short_date: settings.short_date,
            short_date_example: settings.short_date_example,
            long_date: settings.long_date,
            long_date_example: settings.long_date_example,
            number_fmt: settings.number_fmt,
            number_example: settings.number_example,
        }
    }
}

/// The value of a cell, `CellValue` in types.ts
#[derive(Serialize)]
#[serde(tag = "type", content = "value", rename_all = "lowercase")]
enum CellValue {
    Number(f64),
    Text(String),
    Boolean(bool),
    Error(String),
    Empty,
}

// The code of an error as the "en" language writes it, e.g. "#N/A"
fn error_value(error: &Error) -> CellValue {
    CellValue::Error(error.to_localized_error_string(get_default_language()))
}

impl From<&FormulaValue> for CellValue {
    fn from(value: &FormulaValue) -> Self {
        match value {
            FormulaValue::Number(n) => CellValue::Number(*n),
            FormulaValue::Text(s) => CellValue::Text(s.clone()),
            FormulaValue::Boolean(b) => CellValue::Boolean(*b),
            FormulaValue::Error { ei, .. } => error_value(ei),
            // Not evaluated yet
            FormulaValue::Unevaluated => error_value(&Error::ERROR),
        }
    }
}

fn cell_value(model: &BaseModel, sheet: u32, row: i32, column: i32) -> Result<CellValue, String> {
    let workbook = &model.get_model().workbook;
    let value = match workbook.worksheet(sheet)?.cell(row, column).as_deref() {
        None | Some(Cell::EmptyCell { .. }) => CellValue::Empty,
        Some(Cell::NumberCell { v, .. }) => CellValue::Number(*v),
        Some(Cell::BooleanCell { v, .. }) => CellValue::Boolean(*v),
        Some(Cell::ErrorCell { ei, .. }) => error_value(ei),
        Some(Cell::SharedString { si, .. }) => CellValue::Text(
            workbook
                .shared_strings
                .get(*si as usize)
                .cloned()
                .unwrap_or_default(),
        ),
        Some(Cell::CellFormula { v, .. } | Cell::ArrayFormula { v, .. }) => v.into(),
        Some(Cell::SpillCell { v, .. }) => match v {
            SpillValue::Number(n) => CellValue::Number(*n),
            SpillValue::Text(s) => CellValue::Text(s.clone()),
            SpillValue::Boolean(b) => CellValue::Boolean(*b),
            SpillValue::Error(e) => error_value(e),
        },
    };
    Ok(value)
}

// Checks that the block of `width` x `height` cells at (`row`, `column`) is in the sheet
fn check_block(row: i32, column: i32, width: i32, height: i32) -> Result<(), String> {
    if width < 1 || height < 1 {
        return Err(format!("Invalid block size: {width}x{height}"));
    }
    if !is_valid_row(row)
        || !is_valid_row(row + height - 1)
        || !is_valid_column_number(column)
        || !is_valid_column_number(column + width - 1)
    {
        return Err(format!(
            "Block at ({row}, {column}) of size {width}x{height} is out of the sheet"
        ));
    }
    Ok(())
}

fn leak_str(s: &str) -> &'static str {
    Box::leak(s.to_owned().into_boxed_str())
}

#[wasm_bindgen]
pub struct Model {
    model: BaseModel<'static>,
}

#[wasm_bindgen]
impl Model {
    #[wasm_bindgen(constructor)]
    pub fn new(
        name: &str,
        locale: &str,
        timezone: &str,
        language_id: &str,
    ) -> Result<Model, JsError> {
        let name = leak_str(name);
        let locale = leak_str(locale);
        let timezone = leak_str(timezone);
        let language_id = leak_str(language_id);
        let model =
            BaseModel::new_empty(name, locale, timezone, language_id).map_err(to_js_error)?;
        Ok(Model { model })
    }

    #[wasm_bindgen(js_name = "fromBytes")]
    pub fn from_bytes(bytes: &[u8], language_id: &str) -> Result<Model, JsError> {
        let language_id = leak_str(language_id);
        let model = BaseModel::from_bytes(bytes, language_id).map_err(to_js_error)?;
        Ok(Model { model })
    }

    /// Loads a workbook from the bytes of an xlsx file.
    /// Only available in `@ironcalc/wasm-xlsx`.
    #[cfg(feature = "xlsx")]
    #[wasm_bindgen(js_name = "fromXlsx")]
    pub fn from_xlsx(
        bytes: &[u8],
        name: &str,
        locale: &str,
        timezone: &str,
        language_id: &str,
    ) -> Result<Model, JsError> {
        let language_id = leak_str(language_id);
        let calc_model =
            ironcalc::import::load_from_xlsx_bytes(bytes, name, locale, timezone, language_id)
                .map_err(|e| to_js_error(e.to_string()))?;
        Ok(Model {
            model: BaseModel::from_model(calc_model),
        })
    }

    pub fn undo(&mut self) -> Result<(), JsError> {
        self.model.undo().map_err(to_js_error)
    }

    pub fn redo(&mut self) -> Result<(), JsError> {
        self.model.redo().map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "canUndo")]
    pub fn can_undo(&self) -> bool {
        self.model.can_undo()
    }

    #[wasm_bindgen(js_name = "canRedo")]
    pub fn can_redo(&self) -> bool {
        self.model.can_redo()
    }

    #[wasm_bindgen(js_name = "pauseEvaluation")]
    pub fn pause_evaluation(&mut self) {
        self.model.pause_evaluation()
    }

    #[wasm_bindgen(js_name = "resumeEvaluation")]
    pub fn resume_evaluation(&mut self) {
        self.model.resume_evaluation()
    }

    pub fn evaluate(&mut self) {
        self.model.evaluate();
    }

    #[wasm_bindgen(js_name = "flushSendQueue")]
    pub fn flush_send_queue(&mut self) -> Vec<u8> {
        self.model.flush_send_queue()
    }

    #[wasm_bindgen(js_name = "applyExternalDiffs")]
    pub fn apply_external_diffs(&mut self, diffs: &[u8]) -> Result<(), JsError> {
        self.model.apply_external_diffs(diffs).map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "getCellContent")]
    pub fn get_cell_content(&self, sheet: u32, row: i32, column: i32) -> Result<String, JsError> {
        self.model
            .get_cell_content(sheet, row, column)
            .map_err(to_js_error)
    }

    /// The formula of a cell in English with the "en" locale (`,` between
    /// arguments, `.` for decimals), whatever the language and locale of the
    /// model, or `undefined` if the cell has no formula. A cell a formula spills
    /// into has no formula of its own. `getCellContent` gives the formula as the
    /// user sees it.
    #[wasm_bindgen(js_name = "getCellFormula")]
    pub fn get_cell_formula(
        &self,
        sheet: u32,
        row: i32,
        column: i32,
    ) -> Result<Option<String>, JsError> {
        let model = self.model.get_model();
        let worksheet = model.workbook.worksheet(sheet).map_err(to_js_error)?;
        let Some(index) = worksheet
            .cell(row, column)
            .and_then(|cell| cell.get_formula())
        else {
            return Ok(None);
        };
        let (node, _) = model
            .parsed_formulas
            .get(sheet as usize)
            .and_then(|formulas| formulas.get(index as usize))
            .ok_or_else(|| JsError::new("Missing formula"))?;
        let context = CellReferenceRC {
            sheet: worksheet.get_name(),
            row,
            column,
        };
        Ok(Some(format!("={}", to_english_string(node, &context))))
    }

    /// The value of a cell as the last evaluation left it, unformatted. An error
    /// is given by its code in English, like "#N/A". A cell a formula spills
    /// into gives its spilled value. A formula not evaluated yet gives
    /// "#ERROR!".
    #[wasm_bindgen(js_name = "getCellValue", unchecked_return_type = "CellValue")]
    pub fn get_cell_value(&self, sheet: u32, row: i32, column: i32) -> Result<JsValue, JsError> {
        if !is_valid_row(row) || !is_valid_column_number(column) {
            return Err(JsError::new("Invalid cell"));
        }
        let value = cell_value(&self.model, sheet, row, column).map_err(to_js_error)?;
        serde_wasm_bindgen::to_value(&value).map_err(|e| to_js_error(e.to_string()))
    }

    /// The values of a block of cells, as `getCellValue` gives them, in one
    /// call: one array per row, from the top row down.
    #[wasm_bindgen(
        js_name = "getCellValuesBlock",
        unchecked_return_type = "CellValue[][]"
    )]
    pub fn get_cell_values_block(
        &self,
        sheet: u32,
        row: i32,
        column: i32,
        width: i32,
        height: i32,
    ) -> Result<JsValue, JsError> {
        check_block(row, column, width, height).map_err(to_js_error)?;
        let mut rows = Vec::with_capacity(height as usize);
        for r in row..row + height {
            let mut values = Vec::with_capacity(width as usize);
            for c in column..column + width {
                values.push(cell_value(&self.model, sheet, r, c).map_err(to_js_error)?);
            }
            rows.push(values);
        }
        serde_wasm_bindgen::to_value(&rows).map_err(|e| to_js_error(e.to_string()))
    }

    /// Returns completion information for a formula being edited in a cell.
    /// `formula` is the raw cell input (it may start with `=`) and `cursor` is a
    /// char offset into it.
    #[wasm_bindgen(
        js_name = "getFormulaCompletion",
        unchecked_return_type = "CompletionContext"
    )]
    pub fn get_formula_completion(
        &mut self,
        sheet: u32,
        row: i32,
        column: i32,
        formula: &str,
        cursor: usize,
    ) -> Result<JsValue, JsError> {
        let context = self
            .model
            .formula_completion(sheet, row, column, formula, cursor)
            .map_err(to_js_error)?;
        serde_wasm_bindgen::to_value(&context).map_err(|e| to_js_error(e.to_string()))
    }

    /// Cycles the references touched by the cursor through the four
    /// absolute/relative states, Excel F4 style: A1 -> $A$1 -> A$1 -> $A1 -> A1.
    /// Returns the new text together with the new cursor start and end.
    /// `start` and `end` are char offsets into `value`.
    #[wasm_bindgen(
        js_name = "cycleReference",
        unchecked_return_type = "[string, number, number]"
    )]
    pub fn cycle_reference(
        &self,
        value: &str,
        start: usize,
        end: usize,
    ) -> Result<JsValue, JsError> {
        let result = self
            .model
            .cycle_reference(value, start, end)
            .map_err(to_js_error)?;
        serde_wasm_bindgen::to_value(&result).map_err(|e| to_js_error(e.to_string()))
    }

    #[wasm_bindgen(js_name = "newSheet")]
    pub fn new_sheet(&mut self) -> Result<(), JsError> {
        self.model.new_sheet().map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "deleteSheet")]
    pub fn delete_sheet(&mut self, sheet: u32) -> Result<(), JsError> {
        self.model.delete_sheet(sheet).map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "duplicateSheet")]
    pub fn duplicate_sheet(&mut self, sheet: u32) -> Result<(), JsError> {
        self.model.duplicate_sheet(sheet).map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "hideSheet")]
    pub fn hide_sheet(&mut self, sheet: u32) -> Result<(), JsError> {
        self.model.hide_sheet(sheet).map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "unhideSheet")]
    pub fn unhide_sheet(&mut self, sheet: u32) -> Result<(), JsError> {
        self.model.unhide_sheet(sheet).map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "renameSheet")]
    pub fn rename_sheet(&mut self, sheet: u32, name: &str) -> Result<(), JsError> {
        self.model.rename_sheet(sheet, name).map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "setSheetColor")]
    pub fn set_sheet_color(
        &mut self,
        sheet: u32,
        #[wasm_bindgen(unchecked_param_type = "Color")] color: JsValue,
    ) -> Result<(), JsError> {
        let color: ironcalc_base::types::Color =
            serde_wasm_bindgen::from_value(color).unwrap_or(Color::None);
        self.model
            .set_sheet_color(sheet, &color)
            .map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "rangeClearAll")]
    pub fn range_clear_all(
        &mut self,
        sheet: u32,
        start_row: i32,
        start_column: i32,
        end_row: i32,
        end_column: i32,
    ) -> Result<(), JsError> {
        let range = Area {
            sheet,
            row: start_row,
            column: start_column,
            width: end_column - start_column + 1,
            height: end_row - start_row + 1,
        };
        self.model.range_clear_all(&range).map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "rangeClearContents")]
    pub fn range_clear_contents(
        &mut self,
        sheet: u32,
        start_row: i32,
        start_column: i32,
        end_row: i32,
        end_column: i32,
    ) -> Result<(), JsError> {
        let range = Area {
            sheet,
            row: start_row,
            column: start_column,
            width: end_column - start_column + 1,
            height: end_row - start_row + 1,
        };
        self.model.range_clear_contents(&range).map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "rangeClearFormatting")]
    pub fn range_clear_formatting(
        &mut self,
        sheet: u32,
        start_row: i32,
        start_column: i32,
        end_row: i32,
        end_column: i32,
    ) -> Result<(), JsError> {
        let range = Area {
            sheet,
            row: start_row,
            column: start_column,
            width: end_column - start_column + 1,
            height: end_row - start_row + 1,
        };
        self.model
            .range_clear_formatting(&range)
            .map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "insertRows")]
    pub fn insert_rows(&mut self, sheet: u32, row: i32, row_count: i32) -> Result<(), JsError> {
        self.model
            .insert_rows(sheet, row, row_count)
            .map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "insertColumns")]
    pub fn insert_columns(
        &mut self,
        sheet: u32,
        column: i32,
        column_count: i32,
    ) -> Result<(), JsError> {
        self.model
            .insert_columns(sheet, column, column_count)
            .map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "deleteRows")]
    pub fn delete_rows(&mut self, sheet: u32, row: i32, row_count: i32) -> Result<(), JsError> {
        self.model
            .delete_rows(sheet, row, row_count)
            .map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "deleteColumns")]
    pub fn delete_columns(
        &mut self,
        sheet: u32,
        column: i32,
        column_count: i32,
    ) -> Result<(), JsError> {
        self.model
            .delete_columns(sheet, column, column_count)
            .map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "moveColumns")]
    pub fn move_columns_action(
        &mut self,
        sheet: u32,
        column: i32,
        column_count: i32,
        delta: i32,
    ) -> Result<(), JsError> {
        self.model
            .move_columns_action(sheet, column, column_count, delta)
            .map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "moveRows")]
    pub fn move_rows_action(
        &mut self,
        sheet: u32,
        row: i32,
        row_count: i32,
        delta: i32,
    ) -> Result<(), JsError> {
        self.model
            .move_rows_action(sheet, row, row_count, delta)
            .map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "setRowsHeight")]
    pub fn set_rows_height(
        &mut self,
        sheet: u32,
        row_start: i32,
        row_end: i32,
        height: f64,
    ) -> Result<(), JsError> {
        self.model
            .set_rows_height(sheet, row_start, row_end, height)
            .map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "setColumnsWidth")]
    pub fn set_columns_width(
        &mut self,
        sheet: u32,
        column_start: i32,
        column_end: i32,
        width: f64,
    ) -> Result<(), JsError> {
        self.model
            .set_columns_width(sheet, column_start, column_end, width)
            .map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "setColumnsHidden")]
    pub fn set_columns_hidden(
        &mut self,
        sheet: u32,
        column_start: i32,
        column_end: i32,
        hidden: bool,
    ) -> Result<(), JsError> {
        self.model
            .set_columns_hidden(sheet, column_start, column_end, hidden)
            .map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "setRowsHidden")]
    pub fn set_rows_hidden(
        &mut self,
        sheet: u32,
        row_start: i32,
        row_end: i32,
        hidden: bool,
    ) -> Result<(), JsError> {
        self.model
            .set_rows_hidden(sheet, row_start, row_end, hidden)
            .map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "getRowHeight")]
    pub fn get_row_height(&mut self, sheet: u32, row: i32) -> Result<f64, JsError> {
        self.model.get_row_height(sheet, row).map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "getColumnWidth")]
    pub fn get_column_width(&mut self, sheet: u32, column: i32) -> Result<f64, JsError> {
        self.model
            .get_column_width(sheet, column)
            .map_err(to_js_error)
    }

    /// The `height` by `width` rectangle of cells whose top-left cell is
    /// (`row`, `column`), with the style of every cell and the text of the
    /// non-empty ones, in one call: what a renderer needs to paint the
    /// visible cells, instead of `getCellStyle` and `getFormattedCellValue`
    /// per cell. The styles are those of `getCellStyle`, listed once each and
    /// indexed per cell. The texts are those of `getFormattedCell`, with
    /// the type of `getCellType`. The fills are the cells as runs of one
    /// fill colour along each row, resolved as `resolveColor` resolves them.
    #[wasm_bindgen(js_name = "getCellsBlock", unchecked_return_type = "CellsBlock")]
    pub fn get_cells_block(
        &self,
        sheet: u32,
        row: i32,
        column: i32,
        width: i32,
        height: i32,
    ) -> Result<JsValue, JsError> {
        let block = self
            .model
            .get_cells_block(sheet, row, column, width, height)
            .map_err(to_js_error)?;
        serde_wasm_bindgen::to_value(&block).map_err(|e| to_js_error(e.to_string()))
    }

    /// The row heights of a sheet in pixels, as the runs of rows with a
    /// non-default height (hidden rows have height 0). A UI builds its row
    /// axis from this in one call instead of asking for every row; the
    /// sizes follow `getRowHeight`.
    #[wasm_bindgen(js_name = "getRowSizes", unchecked_return_type = "AxisSizes")]
    pub fn get_row_sizes(&self, sheet: u32) -> Result<JsValue, JsError> {
        let worksheet = self
            .model
            .get_model()
            .workbook
            .worksheet(sheet)
            .map_err(to_js_error)?;
        let runs = worksheet
            .rows
            .iter()
            .map(|row| SizeRun {
                first: row.r,
                last: row.r,
                size: if row.hidden {
                    0.0
                } else {
                    row.height * ROW_HEIGHT_FACTOR
                },
            })
            .collect();
        serde_wasm_bindgen::to_value(&AxisSizes {
            default_size: DEFAULT_ROW_HEIGHT,
            runs,
        })
        .map_err(|e| to_js_error(e.to_string()))
    }

    /// The column widths of a sheet in pixels, as the runs of columns with a
    /// non-default width (hidden columns have width 0). The sizes follow
    /// `getColumnWidth`.
    #[wasm_bindgen(js_name = "getColumnSizes", unchecked_return_type = "AxisSizes")]
    pub fn get_column_sizes(&self, sheet: u32) -> Result<JsValue, JsError> {
        let worksheet = self
            .model
            .get_model()
            .workbook
            .worksheet(sheet)
            .map_err(to_js_error)?;
        let runs = worksheet
            .cols
            .iter()
            .filter(|col| col.hidden || col.custom_width)
            .map(|col| SizeRun {
                first: col.min,
                last: col.max,
                size: if col.hidden {
                    0.0
                } else {
                    col.width * COLUMN_WIDTH_FACTOR
                },
            })
            .collect();
        serde_wasm_bindgen::to_value(&AxisSizes {
            default_size: DEFAULT_COLUMN_WIDTH,
            runs,
        })
        .map_err(|e| to_js_error(e.to_string()))
    }

    #[wasm_bindgen(js_name = "setUserInput")]
    pub fn set_user_input(
        &mut self,
        sheet: u32,
        row: i32,
        column: i32,
        input: &str,
    ) -> Result<(), JsError> {
        self.model
            .set_user_input(sheet, row, column, input)
            .map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "setUserArrayFormula")]
    pub fn set_user_array_formula(
        &mut self,
        sheet: u32,
        row: i32,
        column: i32,
        width: i32,
        height: i32,
        formula: &str,
    ) -> Result<(), JsError> {
        self.model
            .set_user_array_formula(sheet, row, column, width, height, formula)
            .map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "getFormattedCellValue")]
    pub fn get_formatted_cell_value(
        &self,
        sheet: u32,
        row: i32,
        column: i32,
    ) -> Result<String, JsError> {
        self.model
            .get_formatted_cell_value(sheet, row, column)
            .map_err(to_js_error)
    }

    /// The formatted value of a cell with the color its number format gives
    /// it: `{ text, color }`, where `color` is `#RRGGBB`, or missing when the
    /// number format sets no color.
    /// The color of the number format takes precedence over the font color.
    #[wasm_bindgen(js_name = "getFormattedCell", unchecked_return_type = "FormattedCell")]
    pub fn get_formatted_cell(
        &self,
        sheet: u32,
        row: i32,
        column: i32,
    ) -> Result<JsValue, JsError> {
        let formatted = self
            .model
            .get_formatted_cell(sheet, row, column)
            .map_err(to_js_error)?;
        serde_wasm_bindgen::to_value(&formatted).map_err(|e| to_js_error(e.to_string()))
    }

    #[wasm_bindgen(js_name = "getFrozenRowsCount")]
    pub fn get_frozen_rows_count(&self, sheet: u32) -> Result<i32, JsError> {
        self.model.get_frozen_rows_count(sheet).map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "getFrozenColumnsCount")]
    pub fn get_frozen_columns_count(&self, sheet: u32) -> Result<i32, JsError> {
        self.model
            .get_frozen_columns_count(sheet)
            .map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "setFrozenRowsCount")]
    pub fn set_frozen_rows_count(&mut self, sheet: u32, count: i32) -> Result<(), JsError> {
        self.model
            .set_frozen_rows_count(sheet, count)
            .map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "setFrozenColumnsCount")]
    pub fn set_frozen_columns_count(&mut self, sheet: u32, count: i32) -> Result<(), JsError> {
        self.model
            .set_frozen_columns_count(sheet, count)
            .map_err(to_js_error)
    }

    // This two are only used when we want to compute the automatic width of a column or height of a row
    #[wasm_bindgen(js_name = "getRowsWithData")]
    pub fn get_rows_with_data(&self, sheet: u32, column: i32) -> Result<Vec<i32>, JsError> {
        let sheet_data = &self
            .model
            .get_model()
            .workbook
            .worksheet(sheet)
            .map_err(to_js_error)?
            .sheet_data;
        Ok(sheet_data
            .rows()
            .into_iter()
            .filter(|row| sheet_data.cell(*row, column).is_some())
            .collect())
    }

    #[wasm_bindgen(js_name = "getColumnsWithData")]
    pub fn get_columns_with_data(&self, sheet: u32, row: i32) -> Result<Vec<i32>, JsError> {
        Ok(self
            .model
            .get_model()
            .workbook
            .worksheet(sheet)
            .map_err(to_js_error)?
            .sheet_data
            .columns_in_row(row))
    }

    #[wasm_bindgen(js_name = "updateRangeStyle")]
    pub fn update_range_style(
        &mut self,
        #[wasm_bindgen(unchecked_param_type = "Area")] range: JsValue,
        style_path: &str,
        value: &str,
    ) -> Result<(), JsError> {
        let range: Area =
            serde_wasm_bindgen::from_value(range).map_err(|e| to_js_error(e.to_string()))?;
        self.model
            .update_range_style(&range, style_path, value)
            .map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "mergeCells")]
    pub fn merge_cells(
        &mut self,
        #[wasm_bindgen(unchecked_param_type = "Area")] range: JsValue,
    ) -> Result<(), JsError> {
        let range: Area =
            serde_wasm_bindgen::from_value(range).map_err(|e| to_js_error(e.to_string()))?;
        self.model.merge_cells(&range).map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "mergeCellsCenter")]
    pub fn merge_cells_center(
        &mut self,
        #[wasm_bindgen(unchecked_param_type = "Area")] range: JsValue,
    ) -> Result<(), JsError> {
        let range: Area =
            serde_wasm_bindgen::from_value(range).map_err(|e| to_js_error(e.to_string()))?;
        self.model.merge_cells_center(&range).map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "mergeCellsAcross")]
    pub fn merge_cells_across(
        &mut self,
        #[wasm_bindgen(unchecked_param_type = "Area")] range: JsValue,
    ) -> Result<(), JsError> {
        let range: Area =
            serde_wasm_bindgen::from_value(range).map_err(|e| to_js_error(e.to_string()))?;
        self.model.merge_cells_across(&range).map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "mergeCellsDown")]
    pub fn merge_cells_down(
        &mut self,
        #[wasm_bindgen(unchecked_param_type = "Area")] range: JsValue,
    ) -> Result<(), JsError> {
        let range: Area =
            serde_wasm_bindgen::from_value(range).map_err(|e| to_js_error(e.to_string()))?;
        self.model.merge_cells_down(&range).map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "unmergeCells")]
    pub fn unmerge_cells(
        &mut self,
        #[wasm_bindgen(unchecked_param_type = "Area")] range: JsValue,
    ) -> Result<(), JsError> {
        let range: Area =
            serde_wasm_bindgen::from_value(range).map_err(|e| to_js_error(e.to_string()))?;
        self.model.unmerge_cells(&range).map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "getMergedCells", unchecked_return_type = "MergedCell[]")]
    pub fn get_merged_cells(&self, sheet: u32) -> Result<JsValue, JsError> {
        let merged_cells = self.model.get_merged_cells(sheet).map_err(to_js_error)?;
        serde_wasm_bindgen::to_value(&merged_cells).map_err(|e| to_js_error(e.to_string()))
    }

    #[wasm_bindgen(js_name = "getCellStyle", unchecked_return_type = "ExtendedCellStyle")]
    pub fn get_cell_style(
        &mut self,
        sheet: u32,
        row: i32,
        column: i32,
    ) -> Result<JsValue, JsError> {
        let style = self
            .model
            .get_extended_cell_style(sheet, row, column)
            .map_err(to_js_error)?;

        serde_wasm_bindgen::to_value(&style).map_err(|e| to_js_error(e.to_string()))
    }

    #[wasm_bindgen(js_name = "paintFormat")]
    pub fn paint_format(
        &mut self,
        #[wasm_bindgen(unchecked_param_type = "Area")] source_area: JsValue,
    ) -> Result<(), JsError> {
        let area: Area =
            serde_wasm_bindgen::from_value(source_area).map_err(|e| to_js_error(e.to_string()))?;
        self.model.paint_format(&area).map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "getCellType")]
    pub fn get_cell_type(&self, sheet: u32, row: i32, column: i32) -> Result<i32, JsError> {
        Ok(
            match self
                .model
                .get_cell_type(sheet, row, column)
                .map_err(to_js_error)?
            {
                CellType::Number => 1,
                CellType::Text => 2,
                CellType::LogicalValue => 4,
                CellType::ErrorValue => 16,
                CellType::Array => 64,
                CellType::CompoundData => 128,
            },
        )
    }

    // I don't _think_ serializing to JsValue can't fail
    // FIXME: Remove this clippy directive
    #[wasm_bindgen(
        js_name = "getWorksheetsProperties",
        unchecked_return_type = "WorksheetProperties[]"
    )]
    #[allow(clippy::unwrap_used)]
    pub fn get_worksheets_properties(&self) -> JsValue {
        serde_wasm_bindgen::to_value(&self.model.get_worksheets_properties()).unwrap()
    }

    #[wasm_bindgen(js_name = "getSelectedSheet")]
    pub fn get_selected_sheet(&self) -> u32 {
        self.model.get_selected_sheet()
    }

    #[wasm_bindgen(js_name = "getSelectedCell")]
    pub fn get_selected_cell(&self) -> Vec<i32> {
        let (sheet, row, column) = self.model.get_selected_cell();
        vec![sheet as i32, row, column]
    }

    // I don't _think_ serializing to JsValue can't fail
    // FIXME: Remove this clippy directive
    #[wasm_bindgen(js_name = "getSelectedView", unchecked_return_type = "SelectedView")]
    #[allow(clippy::unwrap_used)]
    pub fn get_selected_view(&self) -> JsValue {
        serde_wasm_bindgen::to_value(&self.model.get_selected_view()).unwrap()
    }

    #[wasm_bindgen(js_name = "setSelectedSheet")]
    pub fn set_selected_sheet(&mut self, sheet: u32) -> Result<(), JsError> {
        self.model.set_selected_sheet(sheet).map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "setSelectedCell")]
    pub fn set_selected_cell(&mut self, row: i32, column: i32) -> Result<(), JsError> {
        self.model
            .set_selected_cell(row, column)
            .map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "setSelectedRange")]
    pub fn set_selected_range(
        &mut self,
        start_row: i32,
        start_column: i32,
        end_row: i32,
        end_column: i32,
    ) -> Result<(), JsError> {
        self.model
            .set_selected_range(start_row, start_column, end_row, end_column)
            .map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "setTopLeftVisibleCell")]
    pub fn set_top_left_visible_cell(
        &mut self,
        top_row: i32,
        top_column: i32,
    ) -> Result<(), JsError> {
        self.model
            .set_top_left_visible_cell(top_row, top_column)
            .map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "setShowGridLines")]
    pub fn set_show_grid_lines(
        &mut self,
        sheet: u32,
        show_grid_lines: bool,
    ) -> Result<(), JsError> {
        self.model
            .set_show_grid_lines(sheet, show_grid_lines)
            .map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "getShowGridLines")]
    pub fn get_show_grid_lines(&mut self, sheet: u32) -> Result<bool, JsError> {
        self.model.get_show_grid_lines(sheet).map_err(to_js_error)
    }

    /// Returns the link attached to the cell or undefined if there isn't one.
    #[wasm_bindgen(js_name = "getCellLink", unchecked_return_type = "Link | undefined")]
    pub fn get_cell_link(&self, sheet: u32, row: i32, column: i32) -> Result<JsValue, JsError> {
        let link = self
            .model
            .get_cell_link(sheet, row, column)
            .map_err(to_js_error)?;
        serde_wasm_bindgen::to_value(&link).map_err(|e| to_js_error(e.to_string()))
    }

    /// Attaches a link to a cell, replacing the existing one if there was one.
    /// If `label` is given it becomes the content of the cell (the displayed text).
    /// A new link also applies the link style (underline + theme hyperlink color)
    /// to the cell. The whole operation is a single undo step.
    #[wasm_bindgen(js_name = "setCellLink")]
    pub fn set_cell_link(
        &mut self,
        sheet: u32,
        row: i32,
        column: i32,
        #[wasm_bindgen(unchecked_param_type = "Link")] link: JsValue,
        label: Option<String>,
    ) -> Result<(), JsError> {
        let link: Link =
            serde_wasm_bindgen::from_value(link).map_err(|e| to_js_error(e.to_string()))?;
        self.model
            .set_cell_link(sheet, row, column, link, label.as_deref())
            .map_err(to_js_error)
    }

    /// Removes the link attached to the cell. It is not an error if the cell has no link.
    #[wasm_bindgen(js_name = "deleteCellLink")]
    pub fn delete_cell_link(&mut self, sheet: u32, row: i32, column: i32) -> Result<(), JsError> {
        self.model
            .delete_cell_link(sheet, row, column)
            .map_err(to_js_error)
    }

    /// Returns all the links in the worksheet sorted by (row, column).
    #[wasm_bindgen(js_name = "getLinks", unchecked_return_type = "CellLink[]")]
    pub fn get_links(&self, sheet: u32) -> Result<JsValue, JsError> {
        let links = self.model.get_links_list(sheet).map_err(to_js_error)?;
        // The `CellLink` entries have the link fields flattened, which serde
        // serializes through its map machinery; the json_compatible serializer
        // produces plain JS objects for maps instead of `Map` instances.
        links
            .serialize(&serde_wasm_bindgen::Serializer::json_compatible())
            .map_err(|e| to_js_error(e.to_string()))
    }

    /// Sets the workbook theme.
    #[wasm_bindgen(js_name = "setTheme")]
    pub fn set_theme(
        &mut self,
        #[wasm_bindgen(unchecked_param_type = "IronCalcTheme")] theme: JsValue,
    ) -> Result<(), JsError> {
        let theme: ironcalc_base::types::Theme =
            serde_wasm_bindgen::from_value(theme).map_err(|e| to_js_error(e.to_string()))?;
        self.model.set_theme(theme);
        Ok(())
    }

    /// Returns the current workbook theme.
    #[wasm_bindgen(js_name = "getTheme", unchecked_return_type = "IronCalcTheme")]
    pub fn get_theme(&self) -> Result<JsValue, JsError> {
        serde_wasm_bindgen::to_value(&self.model.get_theme())
            .map_err(|e| to_js_error(e.to_string()))
    }

    /// Resolves a `Color` value to a CSS hex string using the current workbook theme.
    /// Accepts `Color`; returns `""` for absent/None colors.
    #[wasm_bindgen(js_name = "resolveColor")]
    pub fn resolve_color(
        &self,
        #[wasm_bindgen(unchecked_param_type = "Color")] color: JsValue,
    ) -> String {
        let color: ironcalc_base::types::Color =
            serde_wasm_bindgen::from_value(color).unwrap_or(ironcalc_base::types::Color::None);
        self.model.resolve_color(&color)
    }

    #[wasm_bindgen(js_name = "autoFillRows")]
    pub fn auto_fill_rows(
        &mut self,
        #[wasm_bindgen(unchecked_param_type = "Area")] source_area: JsValue,
        to_row: i32,
    ) -> Result<(), JsError> {
        let area: Area =
            serde_wasm_bindgen::from_value(source_area).map_err(|e| to_js_error(e.to_string()))?;
        self.model
            .auto_fill_rows(&area, to_row)
            .map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "autoFillColumns")]
    pub fn auto_fill_columns(
        &mut self,
        #[wasm_bindgen(unchecked_param_type = "Area")] source_area: JsValue,
        to_column: i32,
    ) -> Result<(), JsError> {
        let area: Area =
            serde_wasm_bindgen::from_value(source_area).map_err(|e| to_js_error(e.to_string()))?;
        self.model
            .auto_fill_columns(&area, to_column)
            .map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "onArrowRight")]
    pub fn on_arrow_right(&mut self) -> Result<(), JsError> {
        self.model.on_arrow_right().map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "onArrowLeft")]
    pub fn on_arrow_left(&mut self) -> Result<(), JsError> {
        self.model.on_arrow_left().map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "onArrowUp")]
    pub fn on_arrow_up(&mut self) -> Result<(), JsError> {
        self.model.on_arrow_up().map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "onArrowDown")]
    pub fn on_arrow_down(&mut self) -> Result<(), JsError> {
        self.model.on_arrow_down().map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "onPageDown")]
    pub fn on_page_down(&mut self) -> Result<(), JsError> {
        self.model.on_page_down().map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "onPageUp")]
    pub fn on_page_up(&mut self) -> Result<(), JsError> {
        self.model.on_page_up().map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "onNavigateToEdgeInDirection")]
    pub fn on_navigate_to_edge_in_direction(&mut self, direction: &str) -> Result<(), JsError> {
        let direction = match direction {
            "ArrowLeft" => NavigationDirection::Left,
            "ArrowRight" => NavigationDirection::Right,
            "ArrowUp" => NavigationDirection::Up,
            "ArrowDown" => NavigationDirection::Down,
            _ => return Err(JsError::new(&format!("Invalid direction: {direction}"))),
        };
        self.model
            .on_navigate_to_edge_in_direction(direction)
            .map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "onExpandSelectedRangeToEdge")]
    pub fn on_expand_selected_range_to_edge(&mut self, direction: &str) -> Result<(), JsError> {
        let direction = match direction {
            "ArrowLeft" => NavigationDirection::Left,
            "ArrowRight" => NavigationDirection::Right,
            "ArrowUp" => NavigationDirection::Up,
            "ArrowDown" => NavigationDirection::Down,
            _ => return Err(JsError::new(&format!("Invalid direction: {direction}"))),
        };
        self.model
            .on_expand_selected_range_to_edge(direction)
            .map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "onNavigateToSheetCorner")]
    pub fn on_navigate_to_sheet_corner(&mut self, end: bool, extend: bool) -> Result<(), JsError> {
        self.model
            .on_navigate_to_sheet_corner(end, extend)
            .map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "setWindowWidth")]
    pub fn set_window_width(&mut self, window_width: f64) {
        self.model.set_window_width(window_width);
    }

    #[wasm_bindgen(js_name = "setWindowHeight")]
    pub fn set_window_height(&mut self, window_height: f64) {
        self.model.set_window_height(window_height);
    }

    #[wasm_bindgen(js_name = "getScrollX")]
    pub fn get_scroll_x(&self) -> Result<f64, JsError> {
        self.model.get_scroll_x().map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "getScrollY")]
    pub fn get_scroll_y(&self) -> Result<f64, JsError> {
        self.model.get_scroll_y().map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "onExpandSelectedRange")]
    pub fn on_expand_selected_range(&mut self, key: &str) -> Result<(), JsError> {
        self.model
            .on_expand_selected_range(key)
            .map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "onAreaSelecting")]
    pub fn on_area_selecting(
        &mut self,
        target_row: i32,
        target_column: i32,
    ) -> Result<(), JsError> {
        self.model
            .on_area_selecting(target_row, target_column)
            .map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "setAreaWithBorder")]
    pub fn set_area_with_border(
        &mut self,
        #[wasm_bindgen(unchecked_param_type = "Area")] area: JsValue,
        #[wasm_bindgen(unchecked_param_type = "BorderArea")] border_area: JsValue,
    ) -> Result<(), JsError> {
        let range: Area =
            serde_wasm_bindgen::from_value(area).map_err(|e| to_js_error(e.to_string()))?;
        let border: BorderArea =
            serde_wasm_bindgen::from_value(border_area).map_err(|e| to_js_error(e.to_string()))?;
        self.model
            .set_area_with_border(&range, &border)
            .map_err(|e| to_js_error(e.to_string()))?;
        Ok(())
    }

    #[wasm_bindgen(js_name = "toBytes")]
    pub fn to_bytes(&self) -> Vec<u8> {
        self.model.to_bytes()
    }

    /// Serializes the workbook to xlsx bytes.
    /// Only available in `@ironcalc/wasm-xlsx`.
    #[cfg(feature = "xlsx")]
    #[wasm_bindgen(js_name = "toXlsx")]
    pub fn to_xlsx(&self) -> Result<Vec<u8>, JsError> {
        let writer = std::io::Cursor::new(Vec::new());
        let writer = ironcalc::export::save_xlsx_to_writer(self.model.get_model(), writer)
            .map_err(|e| to_js_error(e.to_string()))?;
        Ok(writer.into_inner())
    }

    #[wasm_bindgen(js_name = "getName")]
    pub fn get_name(&self) -> String {
        self.model.get_name()
    }

    #[wasm_bindgen(js_name = "setName")]
    pub fn set_name(&mut self, name: &str) {
        self.model.set_name(name);
    }

    #[wasm_bindgen(js_name = "copyToClipboard", unchecked_return_type = "Clipboard")]
    pub fn copy_to_clipboard(&self) -> Result<JsValue, JsError> {
        let data = self
            .model
            .copy_to_clipboard()
            .map_err(|e| to_js_error(e.to_string()))?;

        serde_wasm_bindgen::to_value(&data).map_err(|e| to_js_error(e.to_string()))
    }

    #[wasm_bindgen(js_name = "pasteFromClipboard")]
    pub fn paste_from_clipboard(
        &mut self,
        source_sheet: u32,
        #[wasm_bindgen(unchecked_param_type = "[number, number, number, number]")]
        source_range: JsValue,
        #[wasm_bindgen(unchecked_param_type = "ClipboardData")] clipboard: JsValue,
        is_cut: bool,
    ) -> Result<(), JsError> {
        let source_range: (i32, i32, i32, i32) =
            serde_wasm_bindgen::from_value(source_range).map_err(|e| to_js_error(e.to_string()))?;
        let clipboard: ClipboardData =
            serde_wasm_bindgen::from_value(clipboard).map_err(|e| to_js_error(e.to_string()))?;
        self.model
            .paste_from_clipboard(source_sheet, source_range, &clipboard, is_cut)
            .map_err(|e| to_js_error(e.to_string()))
    }

    #[wasm_bindgen(js_name = "pasteCsvText")]
    pub fn paste_csv_string(
        &mut self,
        #[wasm_bindgen(unchecked_param_type = "Area")] area: JsValue,
        csv: &str,
    ) -> Result<(), JsError> {
        let range: Area =
            serde_wasm_bindgen::from_value(area).map_err(|e| to_js_error(e.to_string()))?;
        self.model
            .paste_csv_string(&range, csv)
            .map_err(|e| to_js_error(e.to_string()))
    }

    #[wasm_bindgen(
        js_name = "getDefinedNameList",
        unchecked_return_type = "DefinedName[]"
    )]
    pub fn get_defined_name_list(&self) -> Result<JsValue, JsError> {
        let data = self.model.get_defined_name_list();
        serde_wasm_bindgen::to_value(&data).map_err(|e| to_js_error(e.to_string()))
    }

    /// Creates a new defined name. Only `name` and `formula` are required:
    /// `scope` (a sheet index) defaults to a global name, `hidden` to false
    /// and `comment` to none. A hidden name works like a regular one but is
    /// not shown in the UI. The comment is free text of at most 255 characters.
    #[wasm_bindgen(js_name = "newDefinedName")]
    pub fn new_defined_name(
        &mut self,
        #[wasm_bindgen(unchecked_param_type = "DefinedNameInput")] entry: JsValue,
    ) -> Result<(), JsError> {
        let entry: DefinedNameEntry =
            serde_wasm_bindgen::from_value(entry).map_err(|e| to_js_error(e.to_string()))?;
        self.model
            .new_defined_name(entry)
            .map_err(|e| to_js_error(e.to_string()))
    }

    /// Replaces the defined name `name` with scope `scope` by `entry`: every
    /// field takes the value in `entry`, with the same defaults as `newDefinedName`.
    #[wasm_bindgen(js_name = "updateDefinedName")]
    pub fn update_defined_name(
        &mut self,
        name: &str,
        scope: Option<u32>,
        #[wasm_bindgen(unchecked_param_type = "DefinedNameInput")] entry: JsValue,
    ) -> Result<(), JsError> {
        let entry: DefinedNameEntry =
            serde_wasm_bindgen::from_value(entry).map_err(|e| to_js_error(e.to_string()))?;
        self.model
            .update_defined_name(name, scope, entry)
            .map_err(|e| to_js_error(e.to_string()))
    }

    #[wasm_bindgen(js_name = "deleteDefinedName")]
    pub fn delete_definedname(&mut self, name: &str, scope: Option<u32>) -> Result<(), JsError> {
        self.model
            .delete_defined_name(name, scope)
            .map_err(|e| to_js_error(e.to_string()))
    }

    #[wasm_bindgen(
        js_name = "getNamedFunctionList",
        unchecked_return_type = "NamedFunction[]"
    )]
    pub fn get_named_function_list(&self) -> Result<JsValue, JsError> {
        let data = self.model.get_named_function_list();
        serde_wasm_bindgen::to_value(&data).map_err(|e| to_js_error(e.to_string()))
    }

    /// Creates a new named function. Only `name` and `formula` (the body)
    /// are required: `scope` (a sheet index) defaults to a workbook function,
    /// `hidden` to false, `parameters` to none and `description` to none. A
    /// hidden function works like a regular one but is not shown in the UI.
    #[wasm_bindgen(js_name = "newNamedFunction")]
    pub fn new_named_function(
        &mut self,
        #[wasm_bindgen(unchecked_param_type = "NamedFunctionInput")] entry: JsValue,
    ) -> Result<(), JsError> {
        let entry: NamedFunctionEntry =
            serde_wasm_bindgen::from_value(entry).map_err(|e| to_js_error(e.to_string()))?;
        self.model
            .new_named_function(entry)
            .map_err(|e| to_js_error(e.to_string()))
    }

    /// Replaces the named function `name` with scope `scope` by `entry`: every
    /// field takes the value in `entry`, with the same defaults as
    /// `newNamedFunction`. A renamed function is renamed in every formula that
    /// uses it.
    #[wasm_bindgen(js_name = "updateNamedFunction")]
    pub fn update_named_function(
        &mut self,
        name: &str,
        scope: Option<u32>,
        #[wasm_bindgen(unchecked_param_type = "NamedFunctionInput")] entry: JsValue,
    ) -> Result<(), JsError> {
        let entry: NamedFunctionEntry =
            serde_wasm_bindgen::from_value(entry).map_err(|e| to_js_error(e.to_string()))?;
        self.model
            .update_named_function(name, scope, entry)
            .map_err(|e| to_js_error(e.to_string()))
    }

    /// Deletes a named function. Cells using it evaluate to #NAME?.
    #[wasm_bindgen(js_name = "deleteNamedFunction")]
    pub fn delete_named_function(&mut self, name: &str, scope: Option<u32>) -> Result<(), JsError> {
        self.model
            .delete_named_function(name, scope)
            .map_err(|e| to_js_error(e.to_string()))
    }

    /// Checks a named function being created or, when `currentName` is given,
    /// the one with that name and scope `currentScope` being edited. Returns
    /// the problems found field by field; `isValid` tells if it can be saved.
    #[wasm_bindgen(
        js_name = "checkNamedFunction",
        unchecked_return_type = "NamedFunctionCheck"
    )]
    pub fn check_named_function(
        &mut self,
        #[wasm_bindgen(unchecked_param_type = "NamedFunctionInput")] entry: JsValue,
        current_name: Option<String>,
        current_scope: Option<u32>,
    ) -> Result<JsValue, JsError> {
        let entry: NamedFunctionEntry =
            serde_wasm_bindgen::from_value(entry).map_err(|e| to_js_error(e.to_string()))?;
        let current = current_name
            .as_deref()
            .map(|current_name| (current_name, current_scope));
        let check = self.model.check_named_function(&entry, current);
        serde_wasm_bindgen::to_value(&check).map_err(|e| to_js_error(e.to_string()))
    }

    /// The number of cells whose formula uses the named function
    #[wasm_bindgen(js_name = "namedFunctionUsageCount")]
    pub fn named_function_usage_count(
        &self,
        name: &str,
        scope: Option<u32>,
    ) -> Result<usize, JsError> {
        self.model
            .named_function_usage_count(name, scope)
            .map_err(|e| to_js_error(e.to_string()))
    }

    #[wasm_bindgen(js_name = "getLastNonEmptyInRowBeforeColumn")]
    pub fn get_last_non_empty_in_row_before_column(
        &self,
        sheet: u32,
        row: i32,
        column: i32,
    ) -> Result<Option<i32>, JsError> {
        self.model
            .get_last_non_empty_in_row_before_column(sheet, row, column)
            .map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "getFirstNonEmptyInRowAfterColumn")]
    pub fn get_first_non_empty_in_row_after_column(
        &self,
        sheet: u32,
        row: i32,
        column: i32,
    ) -> Result<Option<i32>, JsError> {
        self.model
            .get_first_non_empty_in_row_after_column(sheet, row, column)
            .map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "isValidDefinedName")]
    pub fn is_valid_defined_name(
        &mut self,
        name: &str,
        scope: Option<u32>,
        formula: &str,
    ) -> Result<(), JsError> {
        match self.model.is_valid_defined_name(name, scope, formula) {
            Ok(_) => Ok(()),
            Err(e) => Err(to_js_error(e.to_string())),
        }
    }

    #[wasm_bindgen(js_name = "setTimezone")]
    pub fn set_timezone(&mut self, timezone: &str) -> Result<(), JsError> {
        self.model
            .set_timezone(timezone)
            .map_err(|e| to_js_error(e.to_string()))
    }

    #[wasm_bindgen(js_name = "setLocale")]
    pub fn set_locale(&mut self, locale: &str) -> Result<(), JsError> {
        self.model
            .set_locale(locale)
            .map_err(|e| to_js_error(e.to_string()))
    }

    /// Returns the cell the workbook focuses on when it is opened, or
    /// undefined if the setting is off (the workbook then opens on A1 of the
    /// first visible sheet).
    #[wasm_bindgen(
        js_name = "getFocusOnOpen",
        unchecked_return_type = "FocusOnOpen | undefined"
    )]
    pub fn get_focus_on_open(&self) -> Result<JsValue, JsError> {
        let focus = self
            .model
            .get_focus_on_open()
            .map(|(sheet, row, column)| FocusOnOpen { sheet, row, column });
        serde_wasm_bindgen::to_value(&focus).map_err(|e| to_js_error(e.to_string()))
    }

    /// Sets the cell the workbook focuses on when it is opened.
    /// It is also the active tab and selected cell of an exported xlsx file.
    #[wasm_bindgen(js_name = "setFocusOnOpen")]
    pub fn set_focus_on_open(&mut self, sheet: u32, row: i32, column: i32) -> Result<(), JsError> {
        self.model
            .set_focus_on_open(Some((sheet, row, column)))
            .map_err(to_js_error)
    }

    /// Turns off the "focus on open" setting: the workbook opens on A1 of the
    /// first visible sheet.
    #[wasm_bindgen(js_name = "clearFocusOnOpen")]
    pub fn clear_focus_on_open(&mut self) -> Result<(), JsError> {
        self.model.set_focus_on_open(None).map_err(to_js_error)
    }

    /// Returns the date system of the workbook: "IronCalc" (the default,
    /// serial 0 is 1899-12-30 and negative serials are dates before it),
    /// "Excel1900" (Excel's default, with its 29 February 1900) or "Excel1904"
    /// (serial 0 is 1904-01-01).
    #[wasm_bindgen(js_name = "getDateSystem", unchecked_return_type = "DateSystem")]
    pub fn get_date_system(&self) -> String {
        self.model.get_date_system().to_string()
    }

    /// Sets the date system of the workbook. The stored values do not change,
    /// so existing dates are read in the new system.
    #[wasm_bindgen(js_name = "setDateSystem")]
    pub fn set_date_system(
        &mut self,
        #[wasm_bindgen(unchecked_param_type = "DateSystem")] date_system: &str,
    ) -> Result<(), JsError> {
        let date_system = date_system.parse().map_err(to_js_error)?;
        self.model.set_date_system(date_system);
        Ok(())
    }

    /// Gets the timezone of the model
    #[wasm_bindgen(js_name = "getTimezone")]
    pub fn get_timezone(&self) -> String {
        self.model.get_timezone()
    }

    /// Gets the locale of the model
    #[wasm_bindgen(js_name = "getLocale")]
    pub fn get_locale(&self) -> String {
        self.model.get_locale()
    }

    /// Gets the language of the model
    #[wasm_bindgen(js_name = "getLanguage")]
    pub fn get_language(&self) -> String {
        self.model.get_language()
    }

    /// Sets the language of the model
    #[wasm_bindgen(js_name = "setLanguage")]
    pub fn set_language(&mut self, language: &str) -> Result<(), JsError> {
        self.model
            .set_language(language)
            .map_err(|e| to_js_error(e.to_string()))
    }

    /// Gets Settings format info
    #[wasm_bindgen(js_name = "getFmtSettings", unchecked_return_type = "FmtSettings")]
    pub fn get_fmt_settings(&self) -> Result<JsValue, JsError> {
        let settings: FmtSettings = self.model.get_fmt_settings().into();
        serde_wasm_bindgen::to_value(&settings).map_err(|e| to_js_error(e.to_string()))
    }

    #[wasm_bindgen(
        js_name = "getCellArrayStructure",
        unchecked_return_type = "CellArrayStructure"
    )]
    pub fn get_cell_array_structure(
        &self,
        sheet: u32,
        row: i32,
        column: i32,
    ) -> Result<JsValue, JsError> {
        let cell_structure = self
            .model
            .get_cell_array_structure(sheet, row, column)
            .map_err(|e| to_js_error(e.to_string()))?;
        serde_wasm_bindgen::to_value(&cell_structure).map_err(JsError::from)
    }

    // -----------------------------------------------------------------------
    // Conditional formatting
    // -----------------------------------------------------------------------

    #[wasm_bindgen(
        js_name = "getConditionalFormattingList",
        unchecked_return_type = "ConditionalFormattingView[]"
    )]
    pub fn get_conditional_formatting_list(&self, sheet: u32) -> Result<JsValue, JsError> {
        let list = self
            .model
            .get_conditional_formatting_list(sheet)
            .map_err(|e| to_js_error(e.to_string()))?;
        serde_wasm_bindgen::to_value(&list).map_err(|e| to_js_error(e.to_string()))
    }

    #[wasm_bindgen(js_name = "addConditionalFormatting")]
    pub fn add_conditional_formatting(
        &mut self,
        sheet: u32,
        range: &str,
        #[wasm_bindgen(unchecked_param_type = "CfRuleInput")] rule: JsValue,
    ) -> Result<(), JsError> {
        let rule: CfRuleInput =
            serde_wasm_bindgen::from_value(rule).map_err(|e| to_js_error(e.to_string()))?;
        self.model
            .add_conditional_formatting(sheet, range, rule)
            .map_err(|e| to_js_error(e.to_string()))
    }

    #[wasm_bindgen(
        js_name = "getDxfForConditionalFormatting",
        unchecked_return_type = "Dxf | null"
    )]
    pub fn get_dxf_for_conditional_formatting(
        &self,
        sheet: u32,
        index: u32,
    ) -> Result<JsValue, JsError> {
        let dxf = self
            .model
            .get_dxf_for_conditional_formatting(sheet, index)
            .map_err(|e| to_js_error(e.to_string()))?;
        serde_wasm_bindgen::to_value(&dxf).map_err(|e| to_js_error(e.to_string()))
    }

    #[wasm_bindgen(js_name = "deleteConditionalFormatting")]
    pub fn delete_conditional_formatting(&mut self, sheet: u32, index: u32) -> Result<(), JsError> {
        self.model
            .delete_conditional_formatting(sheet, index)
            .map_err(|e| to_js_error(e.to_string()))
    }

    #[wasm_bindgen(js_name = "updateConditionalFormatting")]
    pub fn update_conditional_formatting(
        &mut self,
        sheet: u32,
        index: u32,
        new_range: &str,
        #[wasm_bindgen(unchecked_param_type = "CfRuleInput")] new_rule: JsValue,
    ) -> Result<(), JsError> {
        let new_rule: CfRuleInput =
            serde_wasm_bindgen::from_value(new_rule).map_err(|e| to_js_error(e.to_string()))?;
        self.model
            .update_conditional_formatting(sheet, index, new_range, new_rule)
            .map_err(|e| to_js_error(e.to_string()))
    }

    #[wasm_bindgen(js_name = "raiseConditionalFormattingPriority")]
    pub fn raise_conditional_formatting_priority(
        &mut self,
        sheet: u32,
        index: u32,
    ) -> Result<(), JsError> {
        self.model
            .raise_conditional_formatting_priority(sheet, index)
            .map_err(|e| to_js_error(e.to_string()))
    }

    #[wasm_bindgen(js_name = "lowerConditionalFormattingPriority")]
    pub fn lower_conditional_formatting_priority(
        &mut self,
        sheet: u32,
        index: u32,
    ) -> Result<(), JsError> {
        self.model
            .lower_conditional_formatting_priority(sheet, index)
            .map_err(|e| to_js_error(e.to_string()))
    }

    // -----------------------------------------------------------------------
    // Autofilter
    // -----------------------------------------------------------------------

    /// Returns the autofilter of the sheet, or `undefined` if there is none
    #[wasm_bindgen(
        js_name = "getAutoFilter",
        unchecked_return_type = "AutoFilter | undefined"
    )]
    pub fn get_auto_filter(&self, sheet: u32) -> Result<JsValue, JsError> {
        let auto_filter = self.model.get_auto_filter(sheet).map_err(to_js_error)?;
        serde_wasm_bindgen::to_value(&auto_filter).map_err(|e| to_js_error(e.to_string()))
    }

    /// The different values in a column of the autofilter (the first column is
    /// 0), for a values filter
    #[wasm_bindgen(
        js_name = "getAutoFilterColumnValues",
        unchecked_return_type = "FilterValue[]"
    )]
    pub fn get_auto_filter_column_values(
        &self,
        sheet: u32,
        column: i32,
    ) -> Result<JsValue, JsError> {
        let values = self
            .model
            .get_auto_filter_column_values(sheet, column)
            .map_err(to_js_error)?;
        serde_wasm_bindgen::to_value(&values).map_err(|e| to_js_error(e.to_string()))
    }

    /// Reads a text typed by the user as the number or the date of a filter
    /// condition, in the locale of the workbook. A percentage or a currency is
    /// a number and the value of a date is its serial number.
    /// Returns `undefined` if it is none of them.
    #[wasm_bindgen(
        js_name = "parseAutoFilterNumber",
        unchecked_return_type = "FilterNumber | undefined"
    )]
    pub fn parse_auto_filter_number(&self, text: &str) -> Result<JsValue, JsError> {
        let number = self.model.parse_auto_filter_number(text);
        serde_wasm_bindgen::to_value(&number).map_err(|e| to_js_error(e.to_string()))
    }

    /// Writes the number of a filter condition as the user would type it, in the
    /// locale of the workbook
    #[wasm_bindgen(js_name = "formatAutoFilterNumber")]
    pub fn format_auto_filter_number(&self, number: f64) -> String {
        self.model.format_auto_filter_number(number)
    }

    /// Writes the date of a filter condition, that is a serial number, as the
    /// user would type it, in the locale of the workbook
    #[wasm_bindgen(js_name = "formatAutoFilterDate")]
    pub fn format_auto_filter_date(&self, date: f64) -> String {
        self.model.format_auto_filter_date(date)
    }

    /// Sets the autofilter of the sheet, replacing the existing one, and
    /// applies it: sorts the rows if there is a sort condition and then hides
    /// the rows that do not satisfy the filters
    #[wasm_bindgen(js_name = "setAutoFilter")]
    pub fn set_auto_filter(
        &mut self,
        sheet: u32,
        #[wasm_bindgen(unchecked_param_type = "AutoFilter")] auto_filter: JsValue,
    ) -> Result<(), JsError> {
        let auto_filter: AutoFilter =
            serde_wasm_bindgen::from_value(auto_filter).map_err(|e| to_js_error(e.to_string()))?;
        self.model
            .set_auto_filter(sheet, auto_filter)
            .map_err(to_js_error)
    }

    /// Removes the autofilter of the sheet and shows all the rows in its range
    #[wasm_bindgen(js_name = "deleteAutoFilter")]
    pub fn delete_auto_filter(&mut self, sheet: u32) -> Result<(), JsError> {
        self.model.delete_auto_filter(sheet).map_err(to_js_error)
    }

    /// Applies the autofilter of the sheet again, after its cells have changed:
    /// sorts the rows if there is a sort condition and then hides the rows that
    /// do not satisfy the filters
    #[wasm_bindgen(js_name = "applyAutoFilter")]
    pub fn apply_auto_filter(&mut self, sheet: u32) -> Result<(), JsError> {
        self.model.apply_auto_filter(sheet).map_err(to_js_error)
    }

    // Named styles

    #[wasm_bindgen(js_name = "getNamedStyleList", unchecked_return_type = "string[]")]
    pub fn get_named_style_list(&self) -> Vec<String> {
        self.model.get_named_style_list()
    }

    #[wasm_bindgen(js_name = "getNamedStyle", unchecked_return_type = "CellStyle")]
    pub fn get_named_style(&self, name: &str) -> Result<JsValue, JsError> {
        let style = self.model.get_named_style(name).map_err(to_js_error)?;
        serde_wasm_bindgen::to_value(&style).map_err(|e| to_js_error(e.to_string()))
    }

    /// Returns which formatting categories the named style includes.
    #[wasm_bindgen(
        js_name = "getNamedStyleIncludes",
        unchecked_return_type = "StyleIncludes"
    )]
    pub fn get_named_style_includes(&self, name: &str) -> Result<JsValue, JsError> {
        let includes = self
            .model
            .get_named_style_includes(name)
            .map_err(to_js_error)?;
        serde_wasm_bindgen::to_value(&includes).map_err(|e| to_js_error(e.to_string()))
    }

    /// Creates a new named style. `includes` selects which formatting
    /// categories the style carries.
    #[wasm_bindgen(js_name = "createNamedStyle")]
    pub fn create_named_style(
        &mut self,
        name: &str,
        #[wasm_bindgen(unchecked_param_type = "CellStyle")] style: JsValue,
        #[wasm_bindgen(unchecked_param_type = "StyleIncludes")] includes: JsValue,
    ) -> Result<(), JsError> {
        let style: Style =
            serde_wasm_bindgen::from_value(style).map_err(|e| to_js_error(e.to_string()))?;
        let includes: StyleIncludes =
            serde_wasm_bindgen::from_value(includes).map_err(|e| to_js_error(e.to_string()))?;
        self.model
            .create_named_style(name, &style, includes)
            .map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "deleteNamedStyle")]
    pub fn delete_named_style(&mut self, name: &str) -> Result<(), JsError> {
        self.model.delete_named_style(name).map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "updateNamedStyle")]
    pub fn update_named_style(
        &mut self,
        name: &str,
        new_name: &str,
        #[wasm_bindgen(unchecked_param_type = "CellStyle")] style: JsValue,
        #[wasm_bindgen(unchecked_param_type = "StyleIncludes")] includes: JsValue,
    ) -> Result<(), JsError> {
        let style: Style =
            serde_wasm_bindgen::from_value(style).map_err(|e| to_js_error(e.to_string()))?;
        let includes: StyleIncludes =
            serde_wasm_bindgen::from_value(includes).map_err(|e| to_js_error(e.to_string()))?;
        self.model
            .update_named_style(name, new_name, &style, includes)
            .map_err(to_js_error)
    }

    /// Returns all Excel built-in named styles as a `NamedStyle[]`.
    /// These are always available regardless of whether the workbook uses them.
    #[wasm_bindgen(
        js_name = "getBuiltinNamedStyles",
        unchecked_return_type = "NamedStyle[]"
    )]
    pub fn get_builtin_named_styles(&self) -> Result<JsValue, JsError> {
        #[derive(serde::Serialize)]
        struct NamedStyleEntry {
            name: String,
            style: Style,
        }
        let entries: Vec<NamedStyleEntry> = self
            .model
            .get_builtin_named_styles()
            .into_iter()
            .map(|(name, style)| NamedStyleEntry { name, style })
            .collect();
        serde_wasm_bindgen::to_value(&entries).map_err(|e| to_js_error(e.to_string()))
    }

    /// Applies a named style to the current selection.
    /// If the style is a built-in not yet in the workbook, it is added first.
    #[wasm_bindgen(js_name = "onApplyNamedStyle")]
    pub fn on_apply_named_style(&mut self, name: &str) -> Result<(), JsError> {
        self.model.on_apply_named_style(name).map_err(to_js_error)
    }

    #[wasm_bindgen(js_name = "moveSheet")]
    pub fn move_sheet(&mut self, sheet: u32, new_index: u32) -> Result<(), JsError> {
        self.model.move_sheet(sheet, new_index).map_err(to_js_error)
    }
}
