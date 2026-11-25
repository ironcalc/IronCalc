#![deny(missing_docs)]

//! Pasting cells copied in another application (Excel, Google Sheets, ...).
//!
//! The UI parses whatever the other application put in the system clipboard
//! (normally an HTML table) into an [`ExternalClipboard`]: the displayed text
//! of the cells, the formatting that differs from a plain cell and the merged
//! cells. The engine knows nothing about the clipboard formats themselves.

use std::borrow::Cow;
use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::{
    constants::{LAST_COLUMN, LAST_ROW},
    expressions::types::Area,
    types::{
        Alignment, BorderItem, BorderStyle, CellType, Color, Fill, FontScheme, HorizontalAlignment,
        Link, MergedCell, Style, VerticalAlignment,
    },
    UserModel,
};

use crate::user_model::history::Diff;

const DOES_NOT_FIT_ERROR: &str = "Cannot paste: the data does not fit in the sheet";

/// The font of a pasted cell, as far as it differs from the default font
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
pub struct ExternalFont {
    /// Bold
    #[serde(default)]
    pub b: bool,
    /// Italic
    #[serde(default)]
    pub i: bool,
    /// Underline
    #[serde(default)]
    pub u: bool,
    /// Strike through
    #[serde(default)]
    pub strike: bool,
    /// Size in points
    #[serde(default)]
    pub sz: Option<i32>,
    /// Color as `#RRGGBB`
    #[serde(default)]
    pub color: Option<String>,
    /// Name of the font
    #[serde(default)]
    pub name: Option<String>,
}

/// The fill of a pasted cell
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
pub struct ExternalFill {
    /// Color as `#RRGGBB`
    pub color: String,
}

/// One side of the border of a pasted cell
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct ExternalBorderItem {
    /// Style of the line
    pub style: BorderStyle,
    /// Color as `#RRGGBB`, black if missing
    #[serde(default)]
    pub color: Option<String>,
}

/// The border of a pasted cell
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
pub struct ExternalBorder {
    /// Top side
    #[serde(default)]
    pub top: Option<ExternalBorderItem>,
    /// Right side
    #[serde(default)]
    pub right: Option<ExternalBorderItem>,
    /// Bottom side
    #[serde(default)]
    pub bottom: Option<ExternalBorderItem>,
    /// Left side
    #[serde(default)]
    pub left: Option<ExternalBorderItem>,
}

/// The alignment of a pasted cell
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
pub struct ExternalAlignment {
    /// One of "left", "center", "right", "justify", "distributed", "fill" or
    /// "centerContinuous" (case insensitive). Anything else is ignored.
    #[serde(default)]
    pub horizontal: Option<String>,
    /// One of "top", "center", "bottom", "justify" or "distributed" (case
    /// insensitive). Anything else is ignored.
    #[serde(default)]
    pub vertical: Option<String>,
    /// Whether the text wraps
    #[serde(default)]
    pub wrap_text: bool,
}

/// The formatting of a pasted cell, as far as it differs from a cell without
/// formatting. Everything is optional.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
pub struct ExternalCellStyle {
    /// Font
    #[serde(default)]
    pub font: Option<ExternalFont>,
    /// Fill
    #[serde(default)]
    pub fill: Option<ExternalFill>,
    /// Border
    #[serde(default)]
    pub border: Option<ExternalBorder>,
    /// Alignment
    #[serde(default)]
    pub alignment: Option<ExternalAlignment>,
    /// Number format code, like `#,##0.00`
    #[serde(default)]
    pub num_fmt: Option<String>,
}

/// A cell copied in another application
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
pub struct ExternalClipboardCell {
    /// 0-based row offset from the top left cell of the copied area
    pub row: i32,
    /// 0-based column offset from the top left cell of the copied area
    pub column: i32,
    /// The text of the cell as the other application displays it ("10%").
    /// It is entered in the cell like text typed by the user.
    #[serde(default)]
    pub text: String,
    /// Formatting of the cell
    #[serde(default)]
    pub style: Option<ExternalCellStyle>,
    /// Target of the hyperlink of the cell, if any
    #[serde(default)]
    pub link: Option<String>,
}

/// A rectangle of cells copied in another application
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
pub struct ExternalClipboard {
    /// Number of columns of the copied area
    pub width: i32,
    /// Number of rows of the copied area
    pub height: i32,
    /// The cells with content or formatting. Cells of the area that are not
    /// listed are pasted as empty cells without formatting.
    #[serde(default)]
    pub cells: Vec<ExternalClipboardCell>,
    /// The merged cells of the copied area. `row` and `column` are 0-based
    /// offsets from the top left cell of the area.
    #[serde(default)]
    pub merges: Vec<MergedCell>,
}

fn parse_color(color: &Option<String>) -> Color {
    color
        .as_deref()
        .and_then(|c| Color::from_rgb(c).ok())
        .unwrap_or(Color::None)
}

fn border_item(item: &Option<ExternalBorderItem>) -> Option<BorderItem> {
    item.as_ref().map(|item| BorderItem {
        style: item.style.clone(),
        color: match parse_color(&item.color) {
            Color::None => Color::Rgb("#000000".to_string()),
            color => color,
        },
    })
}

impl ExternalCellStyle {
    // The full style of the cell: a cell without formatting plus the
    // formatting in the clipboard. Values we do not understand are ignored.
    fn to_style(&self) -> Style {
        let mut style = Style::default();
        if let Some(font) = &self.font {
            style.font.b = font.b;
            style.font.i = font.i;
            style.font.u = font.u;
            style.font.strike = font.strike;
            if let Some(sz) = font.sz {
                // the limits of Excel
                style.font.sz = sz.clamp(1, 409);
            }
            style.font.color = parse_color(&font.color);
            if let Some(name) = font.name.as_deref().map(str::trim) {
                if !name.is_empty() {
                    style.font.name = name.to_string();
                    // a font chosen by name does not follow the theme
                    style.font.scheme = FontScheme::None;
                }
            }
        }
        if let Some(fill) = &self.fill {
            if let Ok(color) = Color::from_rgb(&fill.color) {
                style.fill = Fill { color };
            }
        }
        if let Some(border) = &self.border {
            style.border.top = border_item(&border.top);
            style.border.right = border_item(&border.right);
            style.border.bottom = border_item(&border.bottom);
            style.border.left = border_item(&border.left);
        }
        if let Some(alignment) = &self.alignment {
            let horizontal = match alignment
                .horizontal
                .as_deref()
                .map(str::to_ascii_lowercase)
                .as_deref()
            {
                Some("left") => HorizontalAlignment::Left,
                Some("center") => HorizontalAlignment::Center,
                Some("right") => HorizontalAlignment::Right,
                Some("justify") => HorizontalAlignment::Justify,
                Some("distributed") => HorizontalAlignment::Distributed,
                Some("fill") => HorizontalAlignment::Fill,
                Some("centercontinuous") => HorizontalAlignment::CenterContinuous,
                _ => HorizontalAlignment::General,
            };
            let vertical = match alignment
                .vertical
                .as_deref()
                .map(str::to_ascii_lowercase)
                .as_deref()
            {
                Some("top") => VerticalAlignment::Top,
                Some("center") => VerticalAlignment::Center,
                Some("justify") => VerticalAlignment::Justify,
                Some("distributed") => VerticalAlignment::Distributed,
                _ => VerticalAlignment::Bottom,
            };
            let alignment = Alignment {
                horizontal,
                vertical,
                wrap_text: alignment.wrap_text,
            };
            if alignment != Alignment::default() {
                style.alignment = Some(alignment);
            }
        }
        if let Some(num_fmt) = self.num_fmt.as_deref().map(str::trim) {
            if !num_fmt.is_empty() {
                style.num_fmt = num_fmt.to_string();
            }
        }
        style
    }
}

impl<'a> UserModel<'a> {
    // Enters the displayed text of an external cell in a cell that already
    // has `style`, and returns the user input that was used:
    //
    // * A cell with the text format ("@") keeps its text as it is: "007" is
    //   not the number 7.
    // * "(123)" is how accounting formats display negative numbers. As in
    //   Excel, it is read as -123 if that is a number.
    // * Anything else is entered as typed by the user.
    fn enter_external_text(
        &mut self,
        sheet: u32,
        row: i32,
        column: i32,
        text: &str,
        style: &Style,
    ) -> Result<String, String> {
        if style.num_fmt == "@" {
            let input = format!("'{text}");
            self.model
                .set_user_input(sheet, row, column, input.clone())?;
            return Ok(input);
        }
        if let Some(inner) = text
            .strip_prefix('(')
            .and_then(|t| t.strip_suffix(')'))
            .map(str::trim)
        {
            let input = format!("-{inner}");
            // "-inner" is entered as a formula if "inner" is not a number
            if !inner.is_empty() && self.model.formula_without_prefix(&input).is_none() {
                self.model
                    .set_user_input(sheet, row, column, input.clone())?;
                if self.model.get_cell_type(sheet, row, column)? == CellType::Number {
                    return Ok(input);
                }
                // not a number: start again from the clean style
                self.model.set_cell_style(sheet, row, column, style)?;
            }
        }
        self.model
            .set_user_input(sheet, row, column, text.to_string())?;
        Ok(text.to_string())
    }

    /// Pastes cells copied in another application, with their formatting and
    /// merged cells, at the selected cell.
    ///
    /// * The text of each cell is entered like text typed by the user, so
    ///   "10%" or a date become a number with the right format. A number
    ///   format in the clipboard takes precedence over the one deduced from
    ///   the text.
    /// * The pasted area is replaced completely: content, formatting, links
    ///   and merged cells (same rule as [`UserModel::paste_from_clipboard`]:
    ///   a merged cell that is only partially in the area rejects the paste).
    /// * Nothing is changed if the paste is rejected.
    ///
    /// The whole operation is a single entry in the undo/redo history. The
    /// pasted area is selected afterwards.
    pub fn paste_external_clipboard(
        &mut self,
        clipboard: &ExternalClipboard,
    ) -> Result<(), String> {
        let view = self.get_selected_view();
        let sheet = view.sheet;
        let (anchor_row, anchor_column) = (view.row, view.column);
        let (width, height) = (clipboard.width, clipboard.height);
        if width < 1 || height < 1 {
            return Ok(());
        }
        if height > LAST_ROW - anchor_row + 1 || width > LAST_COLUMN - anchor_column + 1 {
            return Err(DOES_NOT_FIT_ERROR.to_string());
        }

        // Everything is validated before the first change
        let mut cells: HashMap<(i32, i32), &ExternalClipboardCell> = HashMap::new();
        for cell in &clipboard.cells {
            if !(0..height).contains(&cell.row) || !(0..width).contains(&cell.column) {
                return Err("Invalid clipboard data: cell out of the copied area".to_string());
            }
            cells.insert((anchor_row + cell.row, anchor_column + cell.column), cell);
        }
        let mut pasted_merges = Vec::new();
        for m in &clipboard.merges {
            if m.row < 0
                || m.column < 0
                || m.width < 1
                || m.height < 1
                || m.width > width - m.column
                || m.height > height - m.row
            {
                return Err(
                    "Invalid clipboard data: merged cell out of the copied area".to_string()
                );
            }
            if m.width > 1 || m.height > 1 {
                pasted_merges.push(MergedCell {
                    row: anchor_row + m.row,
                    column: anchor_column + m.column,
                    width: m.width,
                    height: m.height,
                });
            }
        }
        let target_area = Area {
            sheet,
            row: anchor_row,
            column: anchor_column,
            width,
            height,
        };
        if !self.model.can_clear_range(&target_area)? {
            return Err(
                "Cannot paste: the paste area contains part of an array formula".to_string(),
            );
        }

        let mut diff_list = Vec::new();
        // Merged cells in the target are replaced by the paste (or reject it)
        self.remove_merges_replaced_by_paste(&target_area, &pasted_merges, &mut diff_list)?;

        // Clear the content and the links of the whole area
        let mut old_values = Vec::new();
        let mut old_styles = HashMap::new();
        for row in anchor_row..anchor_row + height {
            let mut old_row = Vec::new();
            for column in anchor_column..anchor_column + width {
                old_row.push(
                    self.model
                        .workbook
                        .worksheet(sheet)?
                        .cell(row, column)
                        .map(Cow::into_owned),
                );
                if let Some(style) = self.model.get_cell_style_or_none(sheet, row, column)? {
                    old_styles.insert((row, column), style);
                }
            }
            old_values.push(old_row);
        }
        diff_list.extend(self.range_link_diffs(&target_area)?);
        self.model.range_clear_contents(&target_area)?;
        diff_list.push(Diff::RangeClearContents {
            sheet,
            row: anchor_row,
            column: anchor_column,
            width,
            height,
            old_value: old_values,
        });

        // Set the styles and the values, in row-major order
        for row in anchor_row..anchor_row + height {
            for column in anchor_column..anchor_column + width {
                let cell = cells.get(&(row, column));
                let old_style = old_styles.remove(&(row, column));
                let external_style = cell.and_then(|c| c.style.as_ref());
                let text = cell.map(|c| c.text.as_str()).unwrap_or_default();
                if old_style.is_none() && external_style.is_none() && text.is_empty() {
                    // an empty cell stays as it is
                    continue;
                }
                let style = external_style.map(|s| s.to_style()).unwrap_or_default();
                self.model.set_cell_style(sheet, row, column, &style)?;

                if !text.is_empty() {
                    // The format of the clipboard goes in before the text.
                    // Entering the text can still change the style: an URL
                    // gets the link style, "10%" a percentage format.
                    let input = self.enter_external_text(sheet, row, column, text, &style)?;
                    diff_list.push(Diff::SetCellValue {
                        sheet,
                        row,
                        column,
                        new_value: input,
                        old_value: Box::new(None),
                    });
                    if style.num_fmt != Style::default().num_fmt {
                        let mut new_style = self.model.get_style_for_cell(sheet, row, column)?;
                        if new_style.num_fmt != style.num_fmt {
                            new_style.num_fmt = style.num_fmt.clone();
                            self.model.set_cell_style(sheet, row, column, &new_style)?;
                        }
                    }
                }

                let new_style = self.model.get_style_for_cell(sheet, row, column)?;
                if old_style.as_ref() != Some(&new_style) {
                    diff_list.push(Diff::SetCellStyle {
                        sheet,
                        row,
                        column,
                        old_value: Box::new(old_style),
                        new_value: Box::new(new_style),
                    });
                }

                // The link of the clipboard wins over the one created
                // automatically for a text that looks like an URL
                if let Some(target) = cell.and_then(|c| c.link.as_ref()) {
                    self.model.set_cell_link(
                        sheet,
                        row,
                        column,
                        Link::External {
                            target: target.clone(),
                            tooltip: None,
                        },
                    )?;
                }
                let new_link = self.model.get_cell_link(sheet, row, column)?;
                if new_link.is_some() {
                    diff_list.push(Diff::SetCellLink {
                        sheet,
                        row,
                        column,
                        old_value: Box::new(None),
                        new_value: Box::new(new_link),
                    });
                }
            }
        }

        // Recreate the merged cells of the copied area
        if !pasted_merges.is_empty() {
            let old_merged_cells = self.model.get_merged_cells(sheet)?.to_vec();
            for m in &pasted_merges {
                let merge_area = Area {
                    sheet,
                    row: m.row,
                    column: m.column,
                    width: m.width,
                    height: m.height,
                };
                // Capture the content and links the merge clears: clipboard
                // data could have content in a covered cell
                let mut merge_diffs = self.covered_cells_clear_diffs(&merge_area)?;
                // Merges that overlap each other are skipped, the rest of the
                // paste still lands. merge_cells_keep_styles: every cell
                // already has the style the clipboard gave it.
                if self.model.merge_cells_keep_styles(&merge_area).is_ok() {
                    diff_list.append(&mut merge_diffs);
                }
            }
            let new_merged_cells = self.model.get_merged_cells(sheet)?.to_vec();
            if old_merged_cells != new_merged_cells {
                diff_list.push(Diff::SetMergedCells {
                    sheet,
                    old_value: old_merged_cells,
                    new_value: new_merged_cells,
                });
            }
        }

        self.push_diff_list(diff_list);
        // select the pasted area
        self.set_selected_range(
            anchor_row,
            anchor_column,
            anchor_row + height - 1,
            anchor_column + width - 1,
        )?;
        self.evaluate_if_not_paused();
        Ok(())
    }
}
