#![deny(missing_docs)]

use std::borrow::Cow;
use std::{
    collections::{HashMap, HashSet},
    io::Cursor,
};

use csv::{ReaderBuilder, WriterBuilder};
use serde::{Deserialize, Serialize};

use crate::{
    cf_types::ConditionalFormatting,
    expressions::types::{Area, CellReferenceIndex},
    model::{CellStructure, DefinedNameEntry},
    types::{ArrayKind, Cell, Link, MergedCell, Style},
    UserModel,
};

use crate::constants::{LAST_COLUMN, LAST_ROW};
use crate::user_model::history::Diff;
use crate::user_model::visible_cells::{expand_runs, group_runs};

const PARTIAL_MERGE_PASTE_ERROR: &str =
    "Cannot paste: a merged cell partially overlaps the paste area";

/// Data for the clipboard
pub type ClipboardData = HashMap<i32, HashMap<i32, ClipboardCell>>;

pub type ClipboardTuple = (i32, i32, i32, i32);

#[derive(Serialize, Deserialize, Clone)]
pub struct ClipboardCell {
    text: String,
    is_spill: bool,
    style: Style,
    // the link attached to the cell, if any (`default` keeps older clipboard
    // payloads without the field deserializable)
    #[serde(default)]
    link: Option<Link>,
    // the named style the cell is based on (an empty or unknown name stands
    // for the default one)
    #[serde(default)]
    named_style: String,
}

#[derive(Serialize, Deserialize)]
pub struct Clipboard {
    pub(crate) csv: String,
    pub(crate) data: ClipboardData,
    pub(crate) sheet: u32,
    pub(crate) range: (i32, i32, i32, i32),
}

// A block of copied cells that is pasted as a block: consecutive rows and
// columns of the source that land in consecutive rows and columns of the target.
// If there are no hidden cells, in the source or in the target, all the copied
// cells are a single block. Hidden rows and columns split them in several, because
// hidden cells are not copied and the paste skips the hidden cells of the target.
// A cut is always a single block: it moves the whole range, hidden cells included.
#[derive(Clone, Copy)]
struct PasteBlock {
    // first cell in the source
    row: i32,
    column: i32,
    width: i32,
    height: i32,
    // first cell in the target
    target_row: i32,
    target_column: i32,
}

impl PasteBlock {
    fn contains(&self, row: i32, column: i32) -> bool {
        row >= self.row
            && row < self.row + self.height
            && column >= self.column
            && column < self.column + self.width
    }

    fn source_area(&self, sheet: u32) -> Area {
        Area {
            sheet,
            row: self.row,
            column: self.column,
            width: self.width,
            height: self.height,
        }
    }

    fn target_area(&self, sheet: u32) -> Area {
        Area {
            sheet,
            row: self.target_row,
            column: self.target_column,
            width: self.width,
            height: self.height,
        }
    }
}

// The `source` indexes (rows or columns) land in the `target` indexes, both sorted.
// Returns the runs that are consecutive in both: (first in source, first in target, length)
fn paste_runs(source: &[i32], target: &[i32]) -> Vec<(i32, i32, i32)> {
    let mut runs: Vec<(i32, i32, i32)> = Vec::new();
    for (&s, &t) in source.iter().zip(target) {
        match runs.last_mut() {
            Some((first_s, first_t, length))
                if *first_s + *length == s && *first_t + *length == t =>
            {
                *length += 1
            }
            _ => runs.push((s, t, 1)),
        }
    }
    runs
}

impl<'a> UserModel<'a> {
    // Applies the merge containment rule to a paste into `target_areas`
    // (the top-left cell of the first is the paste anchor). They are several
    // if the paste skips hidden cells. The paste footprint is the
    // target rectangle plus `pasted_merges`, the translated merges of the
    // copied area it will recreate — they can stick out of the target
    // because the copied range is clamped to the sheet dimension while a
    // merge always travels whole.
    //
    // * a merged cell fully contained in the footprint is removed — the
    //   paste replaces it. The removal diff is pushed before the cell diffs
    //   so a forward replay writes on unmerged cells; the merges the paste
    //   creates get their own diff afterwards, so an undo unmerges them
    //   first.
    // * a single-cell paste into the anchor of a merged cell keeps the
    //   merge (only the anchor is written);
    // * any other overlap rejects the paste, before anything changed.
    fn remove_merges_replaced_by_paste(
        &mut self,
        target_areas: &[Area],
        pasted_merges: &[MergedCell],
        diff_list: &mut Vec<Diff>,
    ) -> Result<(), String> {
        let anchor = match target_areas.first() {
            Some(area) => area,
            None => return Ok(()),
        };
        let sheet = anchor.sheet;
        let old_merged_cells = self.model.get_merged_cells(sheet)?.to_vec();
        let single_cell_target = target_areas.len() == 1 && anchor.width == 1 && anchor.height == 1;
        let cell_in_footprint = |row: i32, column: i32| -> bool {
            target_areas.iter().any(|target_area| {
                row >= target_area.row
                    && row < target_area.row + target_area.height
                    && column >= target_area.column
                    && column < target_area.column + target_area.width
            }) || pasted_merges.iter().any(|p| {
                row >= p.row
                    && row < p.row + p.height
                    && column >= p.column
                    && column < p.column + p.width
            })
        };
        let mut merged_cells_after_removal = Vec::new();
        let mut removed_any = false;
        for m in &old_merged_cells {
            let intersects_footprint = target_areas.iter().any(|target_area| {
                m.intersects(
                    target_area.row,
                    target_area.column,
                    target_area.width,
                    target_area.height,
                )
            }) || pasted_merges
                .iter()
                .any(|p| m.intersects(p.row, p.column, p.width, p.height));
            if !intersects_footprint {
                merged_cells_after_removal.push(*m);
                continue;
            }
            let mut contained = true;
            'cells: for row in m.row..m.row + m.height {
                for column in m.column..m.column + m.width {
                    if !cell_in_footprint(row, column) {
                        contained = false;
                        break 'cells;
                    }
                }
            }
            if contained {
                // replaced by the paste
                removed_any = true;
            } else if single_cell_target && (m.row, m.column) == (anchor.row, anchor.column) {
                // pasting a single cell into a merged cell writes its anchor
                merged_cells_after_removal.push(*m);
            } else {
                return Err(PARTIAL_MERGE_PASTE_ERROR.to_string());
            }
        }
        if removed_any {
            self.model.workbook.worksheet_mut(sheet)?.merged_cells =
                merged_cells_after_removal.clone();
            diff_list.push(Diff::SetMergedCells {
                sheet,
                old_value: old_merged_cells,
                new_value: merged_cells_after_removal,
            });
        }
        Ok(())
    }

    // What the clipboard keeps of a cell
    fn clipboard_cell(&self, sheet: u32, row: i32, column: i32) -> Result<ClipboardCell, String> {
        let is_spill = matches!(
            self.model.get_cell_structure(sheet, row, column)?,
            CellStructure::SpillArray { .. } | CellStructure::SpillDynamic { .. }
        );
        Ok(ClipboardCell {
            text: self.get_cell_content(sheet, row, column)?,
            is_spill,
            style: self.model.get_style_for_cell(sheet, row, column)?,
            link: self.model.get_cell_link(sheet, row, column)?,
            named_style: self.model.get_cell_named_style(sheet, row, column)?,
        })
    }

    // The cells that a cut of `source_range` moves: all of them, also the hidden
    // cells, that are not in the clipboard. Those are read from the sheet.
    fn cells_to_cut(
        &self,
        sheet: u32,
        source_range: ClipboardTuple,
        clipboard: &ClipboardData,
    ) -> Result<ClipboardData, String> {
        let (first_row, first_column, last_row, last_column) = source_range;
        // There is nothing in the sheet past its dimension
        let dimension = self.model.workbook.worksheet(sheet)?.dimension();
        let last_row = last_row.min(dimension.max_row);
        let last_column = last_column.min(dimension.max_column);
        let mut data = HashMap::new();
        for row in first_row..=last_row {
            let copied_row = clipboard.get(&row);
            let mut data_row = HashMap::new();
            for column in first_column..=last_column {
                let cell = match copied_row.and_then(|data_row| data_row.get(&column)) {
                    Some(cell) => cell.clone(),
                    None => self.clipboard_cell(sheet, row, column)?,
                };
                data_row.insert(column, cell);
            }
            data.insert(row, data_row);
        }
        Ok(data)
    }

    /// Returns a copy of the selected area.
    /// Hidden cells are not copied.
    pub fn copy_to_clipboard(&self) -> Result<Clipboard, String> {
        let selected_area = self.get_selected_view();
        let sheet = selected_area.sheet;
        let mut wtr = WriterBuilder::new().delimiter(b'\t').from_writer(vec![]);

        let mut data = HashMap::new();
        let [row_start, column_start, row_end, column_end] = selected_area.range;
        let dimension = self.model.workbook.worksheet(sheet)?.dimension();
        let row_end = row_end.min(dimension.max_row).max(row_start);
        let column_end = column_end.min(dimension.max_column).max(column_start);
        // Hidden cells are not copied. The range is the whole selection though:
        // a cut moves all of it.
        let rows = expand_runs(&self.visible_rows(sheet, row_start, row_end)?);
        let columns = expand_runs(&self.visible_columns(sheet, column_start, column_end)?);
        let range = (row_start, column_start, row_end, column_end);
        for row in rows {
            if columns.is_empty() {
                break;
            }
            let mut data_row = HashMap::new();
            let mut text_row = Vec::new();
            for &column in &columns {
                let text = self.get_formatted_cell_value(sheet, row, column)?;
                data_row.insert(column, self.clipboard_cell(sheet, row, column)?);
                text_row.push(text);
            }
            wtr.write_record(text_row)
                .map_err(|e| format!("Error while processing csv: {e}"))?;
            data.insert(row, data_row);
        }

        let csv = String::from_utf8(
            wtr.into_inner()
                .map_err(|e| format!("Processing error: '{e}'"))?,
        )
        .map_err(|e| format!("Error converting from utf8: '{e}'"))?;

        Ok(Clipboard {
            csv: csv.trim().to_string(),
            data,
            sheet,
            range,
        })
    }

    /// Paste text that we copied.
    ///
    /// A copy skips the hidden cells of the target. A cut (`is_cut`) moves the
    /// whole `source_range`, hidden cells included, to a range of the same shape.
    pub fn paste_from_clipboard(
        &mut self,
        source_sheet: u32,
        source_range: ClipboardTuple,
        clipboard: &ClipboardData,
        is_cut: bool,
    ) -> Result<(), String> {
        let mut diff_list = Vec::new();
        let view = self.get_selected_view();
        let (source_first_row, source_first_column, source_last_row, source_last_column) =
            source_range;
        let sheet = view.sheet;
        // Paste is anchored at the selected cell (the range is normalized, so
        // its start corner is not necessarily where the selection began)
        let (selected_row, selected_column) = (view.row, view.column);
        let mut max_row = selected_row;
        let mut max_column = selected_column;

        // A cut moves the whole range, hidden cells too, and those are not in
        // the clipboard
        let cut_data;
        let clipboard = if is_cut {
            cut_data = self.cells_to_cut(source_sheet, source_range, clipboard)?;
            &cut_data
        } else {
            clipboard
        };
        let (source_rows, source_columns, target_rows, target_columns) = if is_cut {
            let height = source_last_row - source_first_row + 1;
            let width = source_last_column - source_first_column + 1;
            if height < 1 || width < 1 {
                // nothing was cut
                return Ok(());
            }
            if selected_row + height - 1 > LAST_ROW {
                return Err("Cannot paste: There are not enough rows".to_string());
            }
            if selected_column + width - 1 > LAST_COLUMN {
                return Err("Cannot paste: There are not enough columns".to_string());
            }
            // The range lands as it is, also on the hidden cells of the target
            (
                (source_first_row..=source_last_row).collect::<Vec<i32>>(),
                (source_first_column..=source_last_column).collect::<Vec<i32>>(),
                (selected_row..selected_row + height).collect::<Vec<i32>>(),
                (selected_column..selected_column + width).collect::<Vec<i32>>(),
            )
        } else {
            // The cells to paste are the ones in the clipboard, that might not be all
            // the cells of the source range: hidden cells are not copied.
            let mut source_rows: Vec<i32> = clipboard.keys().copied().collect();
            source_rows.sort_unstable();
            let mut source_columns: Vec<i32> = clipboard
                .values()
                .flat_map(|data_row| data_row.keys().copied())
                .collect();
            source_columns.sort_unstable();
            source_columns.dedup();
            let (last_copied_row, last_copied_column) =
                match (source_rows.last(), source_columns.last()) {
                    (Some(&row), Some(&column)) => (row, column),
                    // nothing was copied
                    _ => return Ok(()),
                };
            // The clipboard does not have the cells past the last cell with data in the
            // sheet. Those at the end of the source range are empty cells that are pasted
            // too: they clear their target and carry merged cells and conditional formats.
            source_rows.extend(expand_runs(&self.visible_rows(
                source_sheet,
                last_copied_row + 1,
                source_last_row,
            )?));
            source_columns.extend(expand_runs(&self.visible_columns(
                source_sheet,
                last_copied_column + 1,
                source_last_column,
            )?));
            // The paste skips the hidden cells of the target: the n-th copied row
            // lands in the n-th visible row from the anchor, and the same for columns.
            let target_rows = self
                .visible_rows_from(sheet, selected_row, source_rows.len())
                .map_err(|e| format!("Cannot paste: {e}"))?;
            let target_columns = self
                .visible_columns_from(sheet, selected_column, source_columns.len())
                .map_err(|e| format!("Cannot paste: {e}"))?;
            (source_rows, source_columns, target_rows, target_columns)
        };
        let row_map: HashMap<i32, i32> = source_rows
            .iter()
            .copied()
            .zip(target_rows.iter().copied())
            .collect();
        let column_map: HashMap<i32, i32> = source_columns
            .iter()
            .copied()
            .zip(target_columns.iter().copied())
            .collect();
        let target_of = |row: i32, column: i32| -> Result<(i32, i32), String> {
            match (row_map.get(&row), column_map.get(&column)) {
                (Some(&target_row), Some(&target_column)) => Ok((target_row, target_column)),
                _ => Err("Invalid clipboard".to_string()),
            }
        };
        // Each block moves as a whole. There is only one if there are no hidden cells
        // and in a cut
        let mut blocks: Vec<PasteBlock> = Vec::new();
        for &(row, target_row, height) in &paste_runs(&source_rows, &target_rows) {
            for &(column, target_column, width) in &paste_runs(&source_columns, &target_columns) {
                blocks.push(PasteBlock {
                    row,
                    column,
                    width,
                    height,
                    target_row,
                    target_column,
                });
            }
        }
        let block_of = |row: i32, column: i32| -> Result<PasteBlock, String> {
            blocks
                .iter()
                .find(|block| block.contains(row, column))
                .copied()
                .ok_or_else(|| "Invalid clipboard".to_string())
        };
        let target_areas: Vec<Area> = blocks.iter().map(|b| b.target_area(sheet)).collect();
        for target_area in &target_areas {
            if !self.model.can_clear_range(target_area)? {
                return Err("Cannot clear the range because it contains array formulas".to_string());
            }
        }

        // The merges of the copied area, captured before the containment
        // step below can remove target merges: when the paste overlaps its
        // own source, a source merge can also be a replaced target merge and
        // must still be recreated.
        // Each merge travels with a block. If there is only one block the merge
        // can stick out of it, but it can not be across several: that is a merge
        // with hidden cells in the source or one that would land on hidden cells.
        let mut source_merges: Vec<(MergedCell, PasteBlock)> = Vec::new();
        for m in self.model.get_merged_cells(source_sheet)? {
            let touched: Vec<&PasteBlock> = blocks
                .iter()
                .filter(|b| m.intersects(b.row, b.column, b.width, b.height))
                .collect();
            let block = match touched[..] {
                [] => continue,
                [block] => block,
                _ => return Err(PARTIAL_MERGE_PASTE_ERROR.to_string()),
            };
            let inside = block.contains(m.row, m.column)
                && block.contains(m.row + m.height - 1, m.column + m.width - 1);
            if blocks.len() > 1 && !inside {
                return Err(PARTIAL_MERGE_PASTE_ERROR.to_string());
            }
            source_merges.push((*m, *block));
        }

        // Merged cells in the target are replaced by the paste (or reject it)
        let pasted_merges: Vec<MergedCell> = source_merges
            .iter()
            .map(|(m, block)| MergedCell {
                row: m.row + block.target_row - block.row,
                column: m.column + block.target_column - block.column,
                width: m.width,
                height: m.height,
            })
            .collect();
        self.remove_merges_replaced_by_paste(&target_areas, &pasted_merges, &mut diff_list)?;

        let mut seen_cells = HashSet::new();
        // Compute all changes
        let mut changes = Vec::new();
        for (source_row, data_row) in clipboard {
            for (source_column, value) in data_row {
                let (target_row, target_column) = target_of(*source_row, *source_column)?;
                max_row = max_row.max(target_row);
                max_column = max_column.max(target_column);

                if value.is_spill {
                    // Spill cells carry no formula/value, but their style should still be copied.
                    let old_style =
                        self.model
                            .get_cell_style_or_none(sheet, target_row, target_column)?;
                    changes.push((
                        target_row,
                        target_column,
                        None,
                        old_style,
                        None,
                        value.style.clone(),
                        &value.named_style,
                    ));
                    seen_cells.insert((target_row, target_column));
                    continue;
                }

                // We are copying the value in
                // (source_row, source_column) to (target_row , target_column)
                // References in formulas are displaced

                // remain in the copied area
                let source = &CellReferenceIndex {
                    // A cut formula still refers to the sheet it comes from, a
                    // copied one refers to the sheet it is pasted in
                    sheet: if is_cut { source_sheet } else { sheet },
                    column: *source_column,
                    row: *source_row,
                };
                let target = &CellReferenceIndex {
                    sheet,
                    column: target_column,
                    row: target_row,
                };
                let new_value = if is_cut {
                    // References to cells in the same block move with it
                    let area = &block_of(*source_row, *source_column)?.source_area(source_sheet);
                    self.model
                        .move_cell_value_to_area(&value.text, source, target, area)?
                } else {
                    self.model
                        .extend_copied_value(&value.text, source, target)?
                };

                let old_value = self
                    .model
                    .workbook
                    .worksheet(sheet)?
                    .cell(target_row, target_column)
                    .map(Cow::into_owned);

                let old_style =
                    self.model
                        .get_cell_style_or_none(sheet, target_row, target_column)?;
                changes.push((
                    target_row,
                    target_column,
                    old_value.clone(),
                    old_style.clone(),
                    Some(new_value.clone()),
                    value.style.clone(),
                    &value.named_style,
                ));
                seen_cells.insert((target_row, target_column));
            }
        }
        // Clearing the target area also removes its links: capture them for undo
        for target_area in &target_areas {
            diff_list.extend(self.range_link_diffs(target_area)?);
            // clear the whole area (this resets array formulas)
            self.model.range_clear_contents(target_area)?;
        }
        // set the new values and styles
        for (target_row, target_column, old_value, old_style, new_value, style, named_style) in
            changes
        {
            if let Some(ref v) = new_value {
                self.model
                    .set_user_input(sheet, target_row, target_column, v.clone())?;
                diff_list.push(Diff::SetCellValue {
                    sheet,
                    row: target_row,
                    column: target_column,
                    new_value: v.clone(),
                    old_value: Box::new(old_value),
                });
            }
            self.model
                .set_cell_style(sheet, target_row, target_column, &style)?;

            diff_list.push(Diff::SetCellStyle {
                sheet,
                row: target_row,
                column: target_column,
                old_value: Box::new(old_style),
                new_value: Box::new(style),
            });
            self.set_cell_named_style(
                sheet,
                target_row,
                target_column,
                named_style,
                &mut diff_list,
            )?;
        }
        // Paste the links of the copied cells. This runs after the values are
        // set so that it also overrides any link auto-created by an URL value.
        for (source_row, data_row) in clipboard {
            for (source_column, value) in data_row {
                let (target_row, target_column) = target_of(*source_row, *source_column)?;
                let old_link = self.model.get_cell_link(sheet, target_row, target_column)?;
                if old_link == value.link {
                    continue;
                }
                match &value.link {
                    Some(link) => {
                        self.model
                            .set_cell_link(sheet, target_row, target_column, link.clone())?
                    }
                    None => self
                        .model
                        .delete_cell_link(sheet, target_row, target_column)?,
                }
                diff_list.push(Diff::SetCellLink {
                    sheet,
                    row: target_row,
                    column: target_column,
                    old_value: Box::new(old_link),
                    new_value: Box::new(value.link.clone()),
                });
            }
        }
        if is_cut {
            // A cut moves the merged cells of the source area to the target:
            // they are removed from the source and recreated, translated by
            // the paste offset. A merge is matched by intersection: it can
            // stick out of the cut range when its covered cells are empty (the
            // copied range is clamped to the sheet dimension), and it moves
            // whole.
            let old_source_merged_cells = self.model.get_merged_cells(source_sheet)?.to_vec();
            let old_target_merged_cells = self.model.get_merged_cells(sheet)?.to_vec();
            for block in &blocks {
                self.model.unmerge_cells(&block.source_area(source_sheet))?;
            }
            for (m, block) in source_merges {
                let merge_area = Area {
                    sheet,
                    row: m.row + block.target_row - block.row,
                    column: m.column + block.target_column - block.column,
                    width: m.width,
                    height: m.height,
                };
                // Capture the content and links the merge will clear: a merge
                // sticking out of the pasted block can swallow cells that were
                // not part of the paste
                let mut merge_diffs = self.covered_cells_clear_diffs(&merge_area)?;
                // A translated merge can conflict outside the checked target
                // area (another merge, an array formula) or fall off the
                // sheet: those are dropped, the rest of the cut still lands
                // merge_cells_keep_styles: the pasted cells already carry the
                // merged style pattern of the source; stamping the anchor's
                // style would drop the perimeter borders of non-anchor cells
                if self.model.merge_cells_keep_styles(&merge_area).is_ok() {
                    diff_list.append(&mut merge_diffs);
                }
            }
            // One snapshot per touched sheet (source and target coincide on a
            // same-sheet cut)
            let mut snapshot_sheets = vec![source_sheet];
            if sheet != source_sheet {
                snapshot_sheets.push(sheet);
            }
            for (snapshot_sheet, old_value) in snapshot_sheets
                .into_iter()
                .zip([old_source_merged_cells, old_target_merged_cells])
            {
                let new_value = self.model.get_merged_cells(snapshot_sheet)?.to_vec();
                if old_value != new_value {
                    diff_list.push(Diff::SetMergedCells {
                        sheet: snapshot_sheet,
                        old_value,
                        new_value,
                    });
                }
            }
            // The cells that were cut, the hidden ones too
            let cut_cells: Vec<(i32, i32)> = blocks
                .iter()
                .flat_map(|b| {
                    (b.row..b.row + b.height).flat_map(move |row| {
                        (b.column..b.column + b.width).map(move |column| (row, column))
                    })
                })
                .collect();
            for (row, column) in cut_cells {
                if (source_sheet == sheet) && seen_cells.contains(&(row, column)) {
                    continue;
                }
                let old_value = self
                    .model
                    .workbook
                    .worksheet(source_sheet)?
                    .cell(row, column)
                    .map(Cow::into_owned);

                diff_list.push(Diff::RangeClearContents {
                    sheet: source_sheet,
                    row,
                    column,
                    width: 1,
                    height: 1,
                    old_value: vec![vec![old_value.clone()]],
                });

                // a cut also moves the link away from the source cell
                let old_link = self.model.get_cell_link(source_sheet, row, column)?;
                if let Some(old_link) = old_link {
                    self.model.delete_cell_link(source_sheet, row, column)?;
                    diff_list.push(Diff::SetCellLink {
                        sheet: source_sheet,
                        row,
                        column,
                        old_value: Box::new(Some(old_link)),
                        new_value: Box::new(None),
                    });
                }

                // If the source is a dynamic formula anchor, range_clear_contents
                // would erase its entire spill — including cells that were just
                // written to by this paste.  Clear the anchor and its spill cells
                // individually instead, skipping any paste-target cells.
                let spill_dims = match &old_value {
                    Some(Cell::ArrayFormula {
                        kind: ArrayKind::Dynamic,
                        r,
                        ..
                    }) => Some(*r),
                    _ => None,
                };
                if let Some((spill_w, spill_h)) = spill_dims {
                    let ws = self.model.workbook.worksheet_mut(source_sheet)?;
                    for sr in row..row + spill_h {
                        for sc in column..column + spill_w {
                            if (source_sheet == sheet) && seen_cells.contains(&(sr, sc)) {
                                continue;
                            }
                            let _ = ws.cell_clear_contents(sr, sc);
                        }
                    }
                } else {
                    let area = Area {
                        sheet: source_sheet,
                        row,
                        column,
                        width: 1,
                        height: 1,
                    };
                    self.model.range_clear_contents(&area)?;
                }
                let old_style = self
                    .model
                    .get_cell_style_or_none(source_sheet, row, column)?;
                let default_style = Style::default();
                self.model
                    .set_cell_style(source_sheet, row, column, &default_style)?;
                diff_list.push(Diff::SetCellStyle {
                    sheet: source_sheet,
                    row,
                    column,
                    old_value: Box::new(old_style),
                    new_value: Box::new(default_style),
                });
                // the cell goes back to the default named style
                self.set_cell_named_style(source_sheet, row, column, "", &mut diff_list)?;
            }
            // Each block is an area that moves
            for block in &blocks {
                // Update external formulas that reference cells in the moved area.
                // source_sheet is used here (not `sheet`) so cross-sheet paste works.
                let ext_area = block.source_area(source_sheet);
                let ext_updates = self.model.get_external_formula_updates_for_cut(
                    &ext_area,
                    sheet,
                    block.target_row,
                    block.target_column,
                )?;
                for (ext_sheet, ext_row, ext_col, new_formula) in ext_updates {
                    let old_cell = self
                        .model
                        .workbook
                        .worksheet(ext_sheet)?
                        .cell(ext_row, ext_col)
                        .map(Cow::into_owned);
                    // A CSE array formula must stay an array formula over the same
                    // range: it cannot be rewritten as a plain cell input.
                    if let Some(Cell::ArrayFormula {
                        kind: ArrayKind::Cse,
                        r: (width, height),
                        ..
                    }) = old_cell
                    {
                        let mut old_values = Vec::new();
                        for r in ext_row..ext_row + height {
                            let mut row_values = Vec::new();
                            for c in ext_col..ext_col + width {
                                let cell = self
                                    .model
                                    .workbook
                                    .worksheet(ext_sheet)?
                                    .cell(r, c)
                                    .map(Cow::into_owned);
                                // Spill cells are restored by re-evaluation
                                row_values.push(match cell {
                                    Some(Cell::SpillCell { .. }) => None,
                                    cell => cell,
                                });
                            }
                            old_values.push(row_values);
                        }
                        self.model.set_user_array_formula(
                            ext_sheet,
                            ext_row,
                            ext_col,
                            width,
                            height,
                            &new_formula,
                        )?;
                        diff_list.push(Diff::SetArrayValue {
                            sheet: ext_sheet,
                            row: ext_row,
                            column: ext_col,
                            width,
                            height,
                            new_value: new_formula,
                            old_values,
                        });
                        continue;
                    }
                    self.model
                        .set_user_input(ext_sheet, ext_row, ext_col, new_formula.clone())?;
                    diff_list.push(Diff::SetCellValue {
                        sheet: ext_sheet,
                        row: ext_row,
                        column: ext_col,
                        new_value: new_formula,
                        old_value: Box::new(old_cell),
                    });
                }
                // Update defined names whose references land inside the moved area.
                let dn_updates = self.model.get_defined_name_updates_for_cut(
                    &ext_area,
                    sheet,
                    block.target_row,
                    block.target_column,
                );
                for (dn_name, dn_scope, old_formula, new_formula) in dn_updates {
                    let defined_name = self.model.get_defined_name(&dn_name, dn_scope)?;
                    let hidden = defined_name.hidden;
                    let comment = defined_name.comment.clone();
                    diff_list.push(Diff::UpdateDefinedName {
                        name: dn_name.clone(),
                        scope: dn_scope,
                        old_formula: old_formula.clone(),
                        old_hidden: hidden,
                        old_comment: comment.clone(),
                        new_name: dn_name.clone(),
                        new_scope: dn_scope,
                        new_formula: new_formula.clone(),
                        new_hidden: hidden,
                        new_comment: comment.clone(),
                    });
                    self.model.update_defined_name(
                        &dn_name,
                        dn_scope,
                        DefinedNameEntry {
                            name: dn_name.clone(),
                            scope: dn_scope,
                            formula: new_formula.clone(),
                            hidden,
                            comment: comment.clone(),
                        },
                    )?;
                }
                // Update conditional formatting ranges and formula references.
                let cf_updates = self.model.get_conditional_formatting_updates_for_cut(
                    &ext_area,
                    sheet,
                    block.target_row,
                    block.target_column,
                )?;
                for (cf_sheet, cf_idx, new_range, new_rule) in cf_updates {
                    let old_cf = self
                        .model
                        .workbook
                        .worksheet(cf_sheet)?
                        .conditional_formatting
                        .get(cf_idx)
                        .ok_or_else(|| format!("CF index {cf_idx} not found"))?
                        .clone();
                    {
                        let ws = self.model.workbook.worksheet_mut(cf_sheet)?;
                        ws.conditional_formatting[cf_idx].range = new_range.clone();
                        ws.conditional_formatting[cf_idx].cf_rule = new_rule.clone();
                    }
                    diff_list.push(Diff::UpdateConditionalFormatting {
                        sheet: cf_sheet,
                        index: cf_idx as u32,
                        old_range: old_cf.range,
                        old_rule: Box::new(old_cf.cf_rule),
                        old_priority: old_cf.priority,
                        new_range,
                        new_rule: Box::new(new_rule),
                    });
                }
            }
        } else {
            // Copy-paste recreates the merged cells of the copied area at the
            // target. A merge is matched by intersection: it can stick out of
            // the copied range when its covered cells are empty (the copied
            // range is clamped to the sheet dimension), and is recreated whole.
            if !source_merges.is_empty() {
                let old_merged_cells = self.model.get_merged_cells(sheet)?.to_vec();
                for (m, block) in source_merges {
                    let merge_area = Area {
                        sheet,
                        row: m.row + block.target_row - block.row,
                        column: m.column + block.target_column - block.column,
                        width: m.width,
                        height: m.height,
                    };
                    // Capture the content and links the merge will clear: a
                    // merge sticking out of the pasted block can swallow cells
                    // that were not part of the paste
                    let mut merge_diffs = self.covered_cells_clear_diffs(&merge_area)?;
                    // A translated merge can conflict outside the checked
                    // target area (another merge, an array formula) or fall
                    // off the sheet: those are skipped, the rest still paste
                    // merge_cells_keep_styles: the pasted cells already carry
                    // the merged style pattern of the source; stamping the
                    // anchor's style would drop the perimeter borders of
                    // non-anchor cells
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

            // Copy-paste: duplicate CF rules from the source area to the target.
            let mut cf_copies = Vec::new();
            for block in &blocks {
                cf_copies.extend(self.model.get_cf_rules_to_copy(
                    source_sheet,
                    block.row,
                    block.column,
                    block.row + block.height - 1,
                    block.column + block.width - 1,
                    block.target_row,
                    block.target_column,
                ));
            }
            for (new_range, new_rule) in cf_copies {
                let priority = self
                    .model
                    .workbook
                    .worksheet(sheet)?
                    .conditional_formatting
                    .iter()
                    .map(|cf| cf.priority)
                    .max()
                    .map(|m| m + 1)
                    .unwrap_or(1);
                self.model
                    .workbook
                    .worksheet_mut(sheet)?
                    .conditional_formatting
                    .push(ConditionalFormatting {
                        range: new_range.clone(),
                        cf_rule: new_rule.clone(),
                        priority,
                    });
                diff_list.push(Diff::AddConditionalFormatting {
                    sheet,
                    range: new_range,
                    rule: Box::new(new_rule),
                    priority,
                });
            }
        }
        self.push_diff_list(diff_list);
        // select the pasted area
        self.set_selected_range(selected_row, selected_column, max_row, max_column)?;
        self.evaluate_if_not_paused();
        Ok(())
    }

    /// Paste a csv-string into the model
    pub fn paste_csv_string(&mut self, area: &Area, csv: &str) -> Result<(), String> {
        let sheet = area.sheet;

        // First pass: parse all records so we know the full extent before touching any cells.
        let mut records: Vec<Vec<String>> = Vec::new();
        let mut max_width: i32 = 0;
        let csv_reader = Cursor::new(csv);
        let mut reader = ReaderBuilder::new()
            .delimiter(b'\t')
            .has_headers(false)
            .from_reader(csv_reader);
        for r in reader.records().flatten() {
            let row_data: Vec<String> = r.iter().map(|v| v.to_string()).collect();
            max_width = max_width.max(row_data.len() as i32);
            records.push(row_data);
        }
        if records.is_empty() {
            return Ok(());
        }

        // The paste skips hidden cells: the n-th record goes to the n-th visible
        // row from the anchor, and the same for columns.
        let target_rows = self
            .visible_rows_from(sheet, area.row, records.len())
            .map_err(|e| format!("Cannot paste: {e}"))?;
        let target_columns = self
            .visible_columns_from(sheet, area.column, max_width as usize)
            .map_err(|e| format!("Cannot paste: {e}"))?;
        // The areas of visible cells we paste in. Only one if there are no hidden cells.
        let mut paste_areas = Vec::new();
        for &(first_row, last_row) in &group_runs(&target_rows) {
            for &(first_column, last_column) in &group_runs(&target_columns) {
                paste_areas.push(Area {
                    sheet,
                    row: first_row,
                    column: first_column,
                    width: last_column - first_column + 1,
                    height: last_row - first_row + 1,
                });
            }
        }
        // Check whether any static array formula would be partially overwritten.
        for paste_area in &paste_areas {
            if !self.model.can_clear_range(paste_area)? {
                return Err("Cannot clear the range because it contains array formulas".to_string());
            }
        }

        // Merged cells in the target are replaced by the paste (or reject
        // it); plain text carries no merges, so contained ones just go
        let mut diff_list = Vec::new();
        self.remove_merges_replaced_by_paste(&paste_areas, &[], &mut diff_list)?;

        // Capture old values BEFORE clearing so undo can restore them correctly.
        let mut old_values: HashMap<(i32, i32), Option<Cell>> = HashMap::new();
        {
            let ws = self.model.workbook.worksheet(sheet)?;
            for &r in &target_rows {
                for &c in &target_columns {
                    old_values.insert((r, c), ws.cell(r, c).map(Cow::into_owned));
                }
            }
        }

        for paste_area in &paste_areas {
            // Clearing the target area also removes its links: capture them for undo
            diff_list.extend(self.range_link_diffs(paste_area)?);
            self.model.range_clear_contents(paste_area)?;
        }

        // Second pass: write values and build diff list.
        let mut last_row = area.row;
        let mut last_column = area.column;
        for (row_data, &row) in records.iter().zip(&target_rows) {
            for (value, &column) in row_data.iter().zip(&target_columns) {
                let old_value = old_values.remove(&(row, column)).unwrap_or(None);
                diff_list.push(Diff::SetCellValue {
                    sheet,
                    row,
                    column,
                    new_value: value.to_string(),
                    old_value: Box::new(old_value),
                });
                // pasted URLs are auto-linked: capture the link and style diffs too
                self.set_user_input_with_link_diffs(
                    sheet,
                    row,
                    column,
                    value.to_string(),
                    &mut diff_list,
                )?;
                last_column = last_column.max(column);
            }
            last_row = last_row.max(row);
        }
        self.push_diff_list(diff_list);
        // select the pasted area
        self.set_selected_range(area.row, area.column, last_row, last_column)?;
        self.evaluate_if_not_paused();
        Ok(())
    }
}
