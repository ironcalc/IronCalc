use bitcode::{Decode, Encode};

use crate::cf_types::{CfRule, Cfvo};
use crate::constants::{LAST_COLUMN, LAST_ROW};
use crate::expressions::parser::displace::{displaced_node, Displacement};
use crate::expressions::parser::static_analysis::{run_static_analysis_on_node, StaticResult};
use crate::expressions::parser::stringify::{
    shrink_range, to_string_displaced, DisplaceData, ShrunkRange,
};
use crate::expressions::parser::Parser as ExprParser;
use crate::expressions::types::CellReferenceRC;
use crate::expressions::utils;
use crate::language::get_default_language;
use crate::locale::get_default_locale;
use crate::model::{CellStructure, Model};
use crate::types::{ArrayKind, Cell, FormulaValue, Link, MergedCell, Worksheet};

/// A formula that was rewritten when rows or columns were deleted: where its
/// cell was before the delete and the shared formula it had there. Undoing
/// the delete puts it back, since re-inserting the lines cannot turn a
/// `#REF!` or a shrunk range back into what it was.
#[derive(Clone, Encode, Decode)]
pub(crate) struct DisplacedFormula {
    pub(crate) sheet: u32,
    pub(crate) row: i32,
    pub(crate) column: i32,
    pub(crate) formula: i32,
}

/// Which cells changed place when rows or columns were inserted or deleted,
/// so that their formulas can be read from where they were written. The
/// `first` row or column is the first one that moved, in its old place.
#[derive(Clone, Copy)]
enum CellsMoved {
    None,
    Rows { sheet: u32, first: i32, delta: i32 },
    Columns { sheet: u32, first: i32, delta: i32 },
}

impl CellsMoved {
    /// Where the cell now at `(row, column)` was before
    fn origin(&self, sheet: u32, row: i32, column: i32) -> (i32, i32) {
        match *self {
            CellsMoved::Rows {
                sheet: moved_sheet,
                first,
                delta,
            } if sheet == moved_sheet && row >= first + delta => (row - delta, column),
            CellsMoved::Columns {
                sheet: moved_sheet,
                first,
                delta,
            } if sheet == moved_sheet && column >= first + delta => (row, column - delta),
            _ => (row, column),
        }
    }

    /// Where the cell that was at `(row, column)` is now
    fn destination(&self, sheet: u32, row: i32, column: i32) -> (i32, i32) {
        match *self {
            CellsMoved::Rows {
                sheet: moved_sheet,
                first,
                delta,
            } if sheet == moved_sheet && row >= first => (row + delta, column),
            CellsMoved::Columns {
                sheet: moved_sheet,
                first,
                delta,
            } if sheet == moved_sheet && column >= first => (row, column + delta),
            _ => (row, column),
        }
    }
}

/// Applies `map` to the (row, column) key of every link in the worksheet, so
/// that links follow their cells when rows or columns are inserted, deleted or
/// moved: `Some((row, column))` moves the link there, `None` removes it.
fn displace_links<F>(worksheet: &mut Worksheet, map: F)
where
    F: Fn(i32, i32) -> Option<(i32, i32)>,
{
    let links = std::mem::take(&mut worksheet.links);
    worksheet.links = links
        .into_iter()
        .filter_map(|((row, column), link)| map(row, column).map(|key| (key, link)))
        .collect();
}

/// Applies `map` to the corners (first row, first column, last row, last column)
/// of every merged cell of the worksheet, so that merged ranges follow their
/// cells when rows or columns are inserted, deleted or moved. `None` removes
/// the merged cell; ranges reduced to a single cell are removed as well.
fn displace_merged_cells<F>(worksheet: &mut Worksheet, map: F)
where
    F: Fn(i32, i32, i32, i32) -> Option<(i32, i32, i32, i32)>,
{
    let merged_cells = std::mem::take(&mut worksheet.merged_cells);
    worksheet.merged_cells = merged_cells
        .into_iter()
        .filter_map(|m| {
            map(m.row, m.column, m.last_row(), m.last_column()).map(
                |(first_row, first_column, last_row, last_column)| MergedCell {
                    row: first_row,
                    column: first_column,
                    width: last_column - first_column + 1,
                    height: last_row - first_row + 1,
                },
            )
        })
        .filter(|m| m.width >= 1 && m.height >= 1 && !(m.width == 1 && m.height == 1))
        .collect();
}

// Interval arithmetic for a move action: the moved group [group_start, group_end]
// jumps by `delta` while the displaced zone shifts in the opposite direction.
// Returns whether the interval [start, end] survives the move without being
// split: it must be fully inside the moved group, fully inside the displaced
// zone or fully outside both.
fn interval_survives_move(
    start: i32,
    end: i32,
    group_start: i32,
    group_end: i32,
    delta: i32,
) -> bool {
    let (displace_start, displace_end) = if delta > 0 {
        (group_end + 1, group_end + delta)
    } else {
        (group_start + delta, group_start - 1)
    };
    let inside = |a: i32, b: i32| start >= a && end <= b;
    let outside = |a: i32, b: i32| end < a || start > b;
    (inside(group_start, group_end) || outside(group_start, group_end))
        && (inside(displace_start, displace_end) || outside(displace_start, displace_end))
}

// Returns the new position of the interval [start, end] after moving the group
// [group_start, group_end] by `delta` (`count` is the size of the group).
// Assumes `interval_survives_move` holds.
fn displace_interval_for_move(
    start: i32,
    end: i32,
    group_start: i32,
    group_end: i32,
    delta: i32,
    count: i32,
) -> (i32, i32) {
    if start >= group_start && end <= group_end {
        (start + delta, end + delta)
    } else if delta > 0 && start > group_end && end <= group_end + delta {
        (start - count, end - count)
    } else if delta < 0 && start >= group_start + delta && end < group_start {
        (start + count, end + count)
    } else {
        (start, end)
    }
}

/// Returns the new row after displacement, or `None` if the row was deleted.
fn displace_cf_row(row: i32, data: &DisplaceData, sheet: u32) -> Option<i32> {
    match data {
        DisplaceData::Row {
            sheet: s,
            row: dr,
            delta,
        } if *s == sheet => {
            if row >= *dr {
                if *delta < 0 && row < *dr - *delta {
                    None
                } else {
                    Some(row + *delta)
                }
            } else {
                Some(row)
            }
        }
        DisplaceData::RowMove {
            sheet: s,
            row: mr,
            delta,
        } if *s == sheet => {
            if row == *mr {
                Some(row + *delta)
            } else if *delta > 0 && row > *mr && row <= *mr + *delta {
                Some(row - 1)
            } else if *delta < 0 && row < *mr && row >= *mr + *delta {
                Some(row + 1)
            } else {
                Some(row)
            }
        }
        _ => Some(row),
    }
}

/// Returns the new column after displacement, or `None` if the column was deleted.
fn displace_cf_col(col: i32, data: &DisplaceData, sheet: u32) -> Option<i32> {
    match data {
        DisplaceData::Column {
            sheet: s,
            column: dc,
            delta,
        } if *s == sheet => {
            if col >= *dc {
                if *delta < 0 && col < *dc - *delta {
                    None
                } else {
                    Some(col + *delta)
                }
            } else {
                Some(col)
            }
        }
        DisplaceData::ColumnMove {
            sheet: s,
            column: mc,
            delta,
        } if *s == sheet => {
            if col == *mc {
                Some(col + *delta)
            } else if *delta > 0 && col > *mc && col <= *mc + *delta {
                Some(col - 1)
            } else if *delta < 0 && col < *mc && col >= *mc + *delta {
                Some(col + 1)
            } else {
                Some(col)
            }
        }
        _ => Some(col),
    }
}

/// A rectangle of cells: `(first row, first column, last row, last column)`.
type CfRect = (i32, i32, i32, i32);

/// Parses a single A1-style sqref part (e.g. "A1" or "A1:B5").
fn parse_cf_rect(part: &str) -> Option<CfRect> {
    let upper = part.to_uppercase();
    let mut segs = upper.split(':');
    let first = utils::parse_reference_a1(segs.next()?)?;
    let second = match segs.next() {
        Some(s) => utils::parse_reference_a1(s)?,
        None => first.clone(),
    };
    if segs.next().is_some() {
        return None;
    }
    Some((
        first.row.min(second.row),
        first.column.min(second.column),
        first.row.max(second.row),
        first.column.max(second.column),
    ))
}

fn cf_rect_to_string(rect: CfRect) -> Option<String> {
    let (r1, c1, r2, c2) = rect;
    let first = format!("{}{r1}", utils::number_to_column(c1)?);
    if (r1, c1) == (r2, c2) {
        return Some(first);
    }
    Some(format!("{first}:{}{r2}", utils::number_to_column(c2)?))
}

/// The ranges `[lo, hi]` of rows (or columns) turns into when the row (or
/// column) `moved` is moved by `delta`. Moving one out of the range splits it,
/// so there can be more than one.
fn move_cf_span(
    lo: i32,
    hi: i32,
    moved: i32,
    delta: i32,
    to: impl Fn(i32) -> i32,
) -> Vec<(i32, i32)> {
    // Everything between two of these cuts is displaced by the same amount
    let mut starts = vec![lo];
    let mut cuts = vec![moved, moved + 1, moved + delta, moved + delta + 1];
    cuts.sort_unstable();
    cuts.dedup();
    starts.extend(cuts.into_iter().filter(|&c| c > lo && c <= hi));
    let mut pieces: Vec<(i32, i32)> = starts
        .iter()
        .enumerate()
        .map(|(i, &start)| {
            let end = starts.get(i + 1).map_or(hi, |next| next - 1);
            (to(start), to(end))
        })
        .collect();
    pieces.sort_unstable();
    let mut spans: Vec<(i32, i32)> = Vec::new();
    for (start, end) in pieces {
        match spans.last_mut() {
            Some(last) if start <= last.1 + 1 => last.1 = last.1.max(end),
            _ => spans.push((start, end)),
        }
    }
    spans
}

/// What is left of a rectangle after the displacement: shrunk when rows or
/// columns of it are deleted, nothing when all of it is, split when a row or
/// column is moved out of it.
fn displace_cf_rect(rect: CfRect, data: &DisplaceData, sheet: u32) -> Vec<CfRect> {
    let (r1, c1, r2, c2) = rect;
    match shrink_range(sheet, (r1, c1), (r2, c2), false, false, data) {
        ShrunkRange::Gone => return vec![],
        ShrunkRange::At((r1, c1), (r2, c2)) => return vec![(r1, c1, r2, c2)],
        ShrunkRange::Corners => {}
    }
    let row = |r: i32| displace_cf_row(r, data, sheet).unwrap_or(r);
    let col = |c: i32| displace_cf_col(c, data, sheet).unwrap_or(c);
    match data {
        DisplaceData::RowMove {
            sheet: s,
            row: moved,
            delta,
        } if *s == sheet => move_cf_span(r1, r2, *moved, *delta, row)
            .into_iter()
            .map(|(a, b)| (a, c1, b, c2))
            .collect(),
        DisplaceData::ColumnMove {
            sheet: s,
            column: moved,
            delta,
        } if *s == sheet => move_cf_span(c1, c2, *moved, *delta, col)
            .into_iter()
            .map(|(a, b)| (r1, a, r2, b))
            .collect(),
        _ => vec![(row(r1), col(c1), row(r2), col(c2))],
    }
}

/// The row and column before the displacement of the cell that is now at
/// `(row, column)`.
fn cf_preimage(row: i32, column: i32, data: &DisplaceData, sheet: u32) -> (i32, i32) {
    match data {
        DisplaceData::Row {
            sheet: s,
            row: first,
            delta,
        } if *s == sheet && row >= *first => (row - *delta, column),
        DisplaceData::Column {
            sheet: s,
            column: first,
            delta,
        } if *s == sheet && column >= *first => (row, column - *delta),
        // Undoing a move is the move the other way
        DisplaceData::RowMove {
            sheet: s,
            row: moved,
            delta,
        } => {
            let back = DisplaceData::RowMove {
                sheet: *s,
                row: *moved + *delta,
                delta: -*delta,
            };
            (displace_cf_row(row, &back, sheet).unwrap_or(row), column)
        }
        DisplaceData::ColumnMove {
            sheet: s,
            column: moved,
            delta,
        } => {
            let back = DisplaceData::ColumnMove {
                sheet: *s,
                column: *moved + *delta,
                delta: -*delta,
            };
            (row, displace_cf_col(column, &back, sheet).unwrap_or(column))
        }
        _ => (row, column),
    }
}

/// The top-left corner of the bounding box of the rectangles, which is what a
/// rule's relative references are relative to.
fn cf_anchor(rects: &[CfRect]) -> Option<(i32, i32)> {
    let row = rects.iter().map(|r| r.0).min()?;
    let column = rects.iter().map(|r| r.1).min()?;
    Some((row, column))
}

/// The two anchors that are needed to displace the formulas of a rule: where
/// they are read from, and where they are written to. The second is the
/// position, before the displacement, of the cell that is the anchor of the
/// rule after it. Writing with it keeps relative references pointing at the
/// same cells relative to the rule's first remaining cell.
struct CfAnchors {
    read: CellReferenceRC,
    write: CellReferenceRC,
}

/// The sqref of a rule after the displacement (empty if none of its cells
/// is left) and the two anchors of its formulas. `None` if it has no valid part.
fn displace_cf_sqref(
    sqref: &str,
    data: &DisplaceData,
    sheet: u32,
    sheet_name: &str,
) -> Option<(String, CfAnchors)> {
    let mut parts = Vec::new();
    let mut old_rects = Vec::new();
    let mut new_rects = Vec::new();
    for part in sqref.split_whitespace() {
        let Some(rect) = parse_cf_rect(part) else {
            parts.push(part.to_string());
            continue;
        };
        old_rects.push(rect);
        let displaced = displace_cf_rect(rect, data, sheet);
        if displaced == [rect] {
            parts.push(part.to_string());
        } else {
            parts.extend(displaced.iter().filter_map(|r| cf_rect_to_string(*r)));
        }
        new_rects.extend(displaced);
    }
    let (row, column) = cf_anchor(&old_rects)?;
    let context = |row, column| CellReferenceRC {
        sheet: sheet_name.to_string(),
        row,
        column,
    };
    let Some((new_row, new_column)) = cf_anchor(&new_rects) else {
        // Every cell of the rule is deleted
        let anchor = context(row, column);
        return Some((
            String::new(),
            CfAnchors {
                read: anchor.clone(),
                write: anchor,
            },
        ));
    };
    let (write_row, write_column) = cf_preimage(new_row, new_column, data, sheet);
    Some((
        parts.join(" "),
        CfAnchors {
            read: context(row, column),
            write: context(write_row, write_column),
        },
    ))
}

/// Displaces a single formula string (with or without leading `=`) using `to_string_displaced`.
/// CF formulas are stored in English (see [Model::user_formula_to_internal]),
/// so the caller must have the parser in the default (English) locale/language.
fn displace_cf_formula_str(
    parser: &mut ExprParser<'_>,
    formula: &str,
    context: &CfAnchors,
    data: &DisplaceData,
) -> String {
    let trimmed = formula.trim();
    let has_eq = trimmed.starts_with('=');
    let body = if has_eq { &trimmed[1..] } else { trimmed };
    let node = parser.parse(body, &context.read);
    let displaced = to_string_displaced(
        &node,
        &context.write,
        data,
        get_default_locale(),
        get_default_language(),
    );
    if has_eq {
        format!("={displaced}")
    } else {
        displaced
    }
}

fn displace_cfvo(
    parser: &mut ExprParser<'_>,
    cfvo: Cfvo,
    context: &CfAnchors,
    data: &DisplaceData,
) -> Cfvo {
    if let Cfvo::Formula(f) = cfvo {
        Cfvo::Formula(displace_cf_formula_str(parser, &f, context, data))
    } else {
        cfvo
    }
}

/// Displaces all formula fields inside a `CfRule`.
fn displace_cf_rule_formulas(
    parser: &mut ExprParser<'_>,
    rule: CfRule,
    context: &CfAnchors,
    data: &DisplaceData,
) -> CfRule {
    match rule {
        CfRule::Formula {
            formula,
            dxf_id,
            stop_if_true,
        } => CfRule::Formula {
            formula: displace_cf_formula_str(parser, &formula, context, data),
            dxf_id,
            stop_if_true,
        },
        CfRule::CellIs {
            operator,
            formula,
            formula2,
            dxf_id,
            stop_if_true,
        } => CfRule::CellIs {
            operator,
            formula: displace_cf_formula_str(parser, &formula, context, data),
            formula2: formula2.map(|f| displace_cf_formula_str(parser, &f, context, data)),
            dxf_id,
            stop_if_true,
        },
        CfRule::ColorScale { thresholds } => CfRule::ColorScale {
            thresholds: thresholds
                .into_iter()
                .map(|mut t| {
                    t.cfvo = displace_cfvo(parser, t.cfvo, context, data);
                    t
                })
                .collect(),
        },
        CfRule::DataBar {
            min,
            max,
            positive_color,
            negative_color,
            is_gradient,
            show_value,
        } => CfRule::DataBar {
            min: min.map(|c| displace_cfvo(parser, c, context, data)),
            max: max.map(|c| displace_cfvo(parser, c, context, data)),
            positive_color,
            negative_color,
            is_gradient,
            show_value,
        },
        CfRule::IconSet {
            thresholds,
            show_value,
        } => CfRule::IconSet {
            thresholds: thresholds
                .into_iter()
                .map(|mut t| {
                    t.cfvo = displace_cfvo(parser, t.cfvo, context, data);
                    t
                })
                .collect(),
            show_value,
        },
        CfRule::IconRating {
            icon,
            color,
            thresholds,
            show_value,
        } => CfRule::IconRating {
            icon,
            color,
            thresholds: thresholds
                .into_iter()
                .map(|(cfvo, strict)| (displace_cfvo(parser, cfvo, context, data), strict))
                .collect(),
            show_value,
        },
        // No formula fields in remaining variants
        other => other,
    }
}

impl<'a> Model<'a> {
    /// Points a formula cell at another of the shared formulas of its sheet.
    /// A plain formula or a dynamic anchor is made again from the formula, as
    /// it is when it is set; the anchor of a CSE array stays what it is.
    fn set_cell_formula_index(
        &mut self,
        sheet: u32,
        row: i32,
        column: i32,
        formula: i32,
        is_dynamic: bool,
    ) -> Result<(), String> {
        let worksheet = self.workbook.worksheet_mut(sheet)?;
        let Some(cell) = worksheet.cell_mut(row, column) else {
            return Ok(());
        };
        match cell {
            Cell::ArrayFormula {
                f,
                kind: ArrayKind::Cse,
                ..
            } => *f = formula,
            Cell::ArrayFormula { s, .. } | Cell::CellFormula { s, .. } => {
                let s = *s;
                *cell = if is_dynamic {
                    Cell::ArrayFormula {
                        f: formula,
                        s,
                        r: (1, 1),
                        kind: ArrayKind::Dynamic,
                        v: FormulaValue::Unevaluated,
                    }
                } else {
                    Cell::new_formula(formula, s)
                };
            }
            _ => {}
        }
        Ok(())
    }

    /// Displaces every formula in the workbook according to `displace_data`,
    /// after the cells described by `moved` have been moved. The formula of a
    /// moved cell is displaced from where the cell was to where it is: a
    /// formula that moved along with everything it reads does not change at
    /// all, which in a large sheet is the usual case, and such a cell is left
    /// alone. The spill cells of a moved array are pointed at their anchor's
    /// new place. Returns the formulas that were rewritten, as they were.
    fn displace_formulas(
        &mut self,
        displace_data: &DisplaceData,
        moved: CellsMoved,
    ) -> Result<Vec<DisplacedFormula>, String> {
        let mut displaced = Vec::new();
        let mut formulas: Vec<(u32, i32, i32, i32)> = Vec::new();
        let mut spills: Vec<(u32, i32, i32, (i32, i32))> = Vec::new();
        for (sheet, worksheet) in self.workbook.worksheets.iter().enumerate() {
            let sheet = sheet as u32;
            for (row, column, cell) in worksheet.sheet_data.cells() {
                match &*cell {
                    Cell::CellFormula { f, .. } | Cell::ArrayFormula { f, .. } => {
                        formulas.push((sheet, row, column, *f));
                    }
                    Cell::SpillCell { a, .. } => {
                        let anchor = moved.destination(sheet, a.0, a.1);
                        if anchor != *a {
                            spills.push((sheet, row, column, anchor));
                        }
                    }
                    _ => {}
                }
            }
        }
        for (sheet, row, column, anchor) in spills {
            if let Some(Cell::SpillCell { a, .. }) =
                self.workbook.worksheet_mut(sheet)?.cell_mut(row, column)
            {
                *a = anchor;
            }
        }
        for (sheet, row, column, formula) in formulas {
            let from = moved.origin(sheet, row, column);
            let displacement = Displacement {
                data: displace_data,
                from,
                to: (row, column),
            };
            let node = &self.parsed_formulas[sheet as usize][formula as usize].0;
            let Some(new_node) = displaced_node(node, &displacement) else {
                continue;
            };
            let static_result = run_static_analysis_on_node(&new_node);
            let is_dynamic = !matches!(static_result, StaticResult::Scalar);
            let new_formula = self.shared_formula_index(sheet, new_node, static_result)?;
            self.set_cell_formula_index(sheet, row, column, new_formula, is_dynamic)?;
            if new_formula != formula {
                displaced.push(DisplacedFormula {
                    sheet,
                    row: from.0,
                    column: from.1,
                    formula,
                });
            }
        }
        Ok(displaced)
    }

    /// Gives the cells back the formulas a delete rewrote, once the deleted
    /// lines are in place again.
    pub(crate) fn restore_displaced_formulas(
        &mut self,
        formulas: &[DisplacedFormula],
    ) -> Result<(), String> {
        for d in formulas {
            let is_dynamic = !matches!(
                self.parsed_formulas[d.sheet as usize][d.formula as usize].1,
                StaticResult::Scalar
            );
            self.set_cell_formula_index(d.sheet, d.row, d.column, d.formula, is_dynamic)?;
        }
        Ok(())
    }

    /// Updates the `range` field and formula fields of every CF rule on `sheet`
    /// according to `displace_data`. A rule is shrunk, split or moved with its
    /// cells and removed when none of them is left.
    fn displace_cf_ranges(&mut self, sheet: u32, displace_data: &DisplaceData) {
        let Some(worksheet) = self.workbook.worksheets.get(sheet as usize) else {
            return;
        };

        // Phase 1: collect (index, new_range, old_rule, anchors) without holding a borrow on self.
        let sheet_name = worksheet.get_name();
        let mut phase1: Vec<(usize, String, CfRule, CfAnchors)> =
            Vec::with_capacity(worksheet.conditional_formatting.len());
        for (idx, cf) in worksheet.conditional_formatting.iter().enumerate() {
            if let Some((new_range, anchors)) =
                displace_cf_sqref(&cf.range, displace_data, sheet, &sheet_name)
            {
                phase1.push((idx, new_range, cf.cf_rule.clone(), anchors));
            }
        }

        // Phase 2: displace formula fields (requires &mut self.parser) then write back.
        // CF formulas are stored in English, so parse them with the default
        // locale/language regardless of the active ones.
        let locale = self.locale;
        let language = self.language;
        self.parser.set_locale(get_default_locale());
        self.parser.set_language(get_default_language());
        let mut removed = Vec::new();
        for (idx, new_range, rule, anchors) in phase1 {
            if new_range.is_empty() {
                removed.push(idx);
                continue;
            }
            let new_rule =
                displace_cf_rule_formulas(&mut self.parser, rule, &anchors, displace_data);
            self.workbook.worksheets[sheet as usize].conditional_formatting[idx].range = new_range;
            self.workbook.worksheets[sheet as usize].conditional_formatting[idx].cf_rule = new_rule;
        }
        for idx in removed.into_iter().rev() {
            self.workbook.worksheets[sheet as usize]
                .conditional_formatting
                .remove(idx);
        }
        self.parser.set_locale(locale);
        self.parser.set_language(language);
    }

    /// Retrieves the column indices for a specific row in a given sheet, sorted in ascending or descending order.
    ///
    /// # Arguments
    ///
    /// * `sheet` - The sheet number to retrieve columns from.
    /// * `row` - The row number to retrieve columns for.
    /// * `descending` - If true, the columns are returned in descending order; otherwise, in ascending order.
    ///
    /// # Returns
    ///
    /// This function returns a `Result` containing either:
    /// - `Ok(Vec<i32>)`: A vector of column indices for the specified row, sorted according to the `descending` flag.
    /// - `Err(String)`: An error message if the sheet cannot be found.
    fn get_columns_for_row(
        &self,
        sheet: u32,
        row: i32,
        descending: bool,
    ) -> Result<Vec<i32>, String> {
        let worksheet = self.workbook.worksheet(sheet)?;
        let mut columns = worksheet.sheet_data.columns_in_row(row);
        if descending {
            columns.reverse();
        }
        Ok(columns)
    }

    /// Moves the contents of cell (source_row, source_column) to (target_row, target_column).
    ///
    /// It assumes that the caller has already checked that the move is valid
    /// (e.g. it does not split an array formula). And that dynamic array spills have been reset.
    ///
    /// # Arguments
    ///
    /// * `sheet` - The sheet number to retrieve columns from.
    /// * `source_row` - The row index of the cell's current location.
    /// * `source_column` - The column index of the cell's current location.
    /// * `target_row` - The row index of the cell's new location.
    /// * `target_column` - The column index of the cell's new location.
    fn move_cell(
        &mut self,
        sheet: u32,
        source_row: i32,
        source_column: i32,
        target_row: i32,
        target_column: i32,
    ) -> Result<(), String> {
        let source_cell = match self
            .workbook
            .worksheet(sheet)?
            .cell(source_row, source_column)
        {
            Some(c) => c.into_owned(),
            None => return Ok(()),
        };
        let style = source_cell.get_style();

        let mut array = None;

        match &source_cell {
            Cell::EmptyCell { .. }
            | Cell::BooleanCell { .. }
            | Cell::NumberCell { .. }
            | Cell::ErrorCell { .. }
            | Cell::SharedString { .. }
            | Cell::CellFormula { .. } => {
                // This is a regular cell, we can just move it.
            }
            Cell::SpillCell { a, .. } => {
                // A cell of a CSE array is moved together with its anchor, whether
                // the anchor has already been relocated (this is then a cell of the
                // array at its new place) or is still to come: leave it alone.
                // Anything else is the stale spill of a dynamic array (those have
                // been reset by the caller): drop it.
                let worksheet = self.workbook.worksheet_mut(sheet)?;
                let live_cse = matches!(
                    worksheet.cell(a.0, a.1).as_deref(),
                    Some(Cell::ArrayFormula { r: (width, height), kind: ArrayKind::Cse, .. })
                        if source_row >= a.0
                            && source_row < a.0 + height
                            && source_column >= a.1
                            && source_column < a.1 + width
                );
                if !live_cse {
                    worksheet.remove_cell(source_row, source_column)?;
                }
                return Ok(());
            }
            Cell::ArrayFormula {
                r,
                kind: ArrayKind::Dynamic,
                ..
            } => {
                // We are moving the anchor of a dynamic formula.
                // We assume the spill has been taken care of by the caller
                debug_assert_eq!(*r, (1, 1));
            }
            Cell::ArrayFormula {
                r,
                kind: ArrayKind::Cse,
                ..
            } => {
                // This is an array formula, we need to move the whole range
                // We rely on the calling function to check that the move is valid and does not split the array formula
                array = Some(*r);
            }
        }
        let formula_or_value = self
            .get_cell_formula(sheet, source_row, source_column)?
            .unwrap_or_else(|| {
                source_cell.get_localized_text(
                    &self.workbook.shared_strings,
                    self.locale,
                    self.language,
                )
            });

        if let Some((width, height)) = array {
            // We are moving an array formula, we need to move the whole range.
            // Its cells are removed first: the new area may overlap the old one,
            // and `set_user_array_formula` refuses to cover an array formula.
            let worksheet = self.workbook.worksheet_mut(sheet)?;
            for r in source_row..source_row + height {
                for c in source_column..source_column + width {
                    if worksheet.cell(r, c).is_some() {
                        worksheet.remove_cell(r, c)?;
                    }
                }
            }
            self.set_user_array_formula(
                sheet,
                target_row,
                target_column,
                width,
                height,
                &formula_or_value,
            )?;
        } else {
            self.set_user_input(sheet, target_row, target_column, formula_or_value)?;
        }

        let worksheet = self.workbook.worksheet_mut(sheet)?;
        // copy style
        worksheet.set_cell_style(target_row, target_column, style)?;

        // delete source cell content and style (an array's cells are gone
        // already, and the source position may now hold a cell of the array
        // at its new place)
        if array.is_none() {
            worksheet.remove_cell(source_row, source_column)?;
        }
        Ok(())
    }

    /// Inserts one or more new columns into the model at the specified index.
    ///
    /// This method shifts existing columns to the right to make space for the new columns.
    ///
    /// # Arguments
    ///
    /// * `sheet` - The sheet number to retrieve columns from.
    /// * `column` - The index at which the new columns should be inserted.
    /// * `column_count` - The number of columns to insert.
    pub fn insert_columns(
        &mut self,
        sheet: u32,
        column: i32,
        column_count: i32,
    ) -> Result<(), String> {
        if column_count <= 0 {
            return Err("Cannot add a negative number of cells :)".to_string());
        }
        if !self.can_insert_columns(sheet, column, column_count)? {
            return Err(
                "Cannot insert columns because that would break an array formula".to_string(),
            );
        }
        // check if it is possible:
        let dimensions = self.workbook.worksheet(sheet)?.dimension();
        let last_column = dimensions.max_column + column_count;
        if last_column > LAST_COLUMN {
            return Err(
                "Cannot shift cells because that would delete cells at the end of a row"
                    .to_string(),
            );
        }
        self.reset_dynamic_array_spills(sheet)?;
        // Move cells
        self.workbook
            .worksheet_mut(sheet)?
            .sheet_data
            .displace_columns(column, column_count);

        // Links move with their cells
        displace_links(self.workbook.worksheet_mut(sheet)?, |r, c| {
            if c >= column {
                Some((r, c + column_count))
            } else {
                Some((r, c))
            }
        });

        // Merged ranges shift right or grow when columns are inserted inside them
        displace_merged_cells(
            self.workbook.worksheet_mut(sheet)?,
            |first_row, first_column, last_row, last_column| {
                let first = if first_column >= column {
                    first_column + column_count
                } else {
                    first_column
                };
                let last = if last_column >= column {
                    last_column + column_count
                } else {
                    last_column
                };
                if first > LAST_COLUMN {
                    return None;
                }
                Some((first_row, first, last_row, last.min(LAST_COLUMN)))
            },
        );

        // Update all formulas in the workbook
        let disp = DisplaceData::Column {
            sheet,
            column,
            delta: column_count,
        };
        self.displace_formulas(
            &disp,
            CellsMoved::Columns {
                sheet,
                first: column,
                delta: column_count,
            },
        )?;
        self.displace_cf_ranges(sheet, &disp);

        // In the list of columns:
        // * Keep all the columns to the left
        // * Displace all the columns to the right

        let worksheet = &mut self.workbook.worksheet_mut(sheet)?;

        let mut new_columns = Vec::new();
        for col in worksheet.cols.iter_mut() {
            // range under study
            let min = col.min;
            let max = col.max;
            if column > max {
                // If the range under study is to our left, this is a noop
            } else if column <= min {
                // If the range under study is to our right, we displace it
                col.min = min + column_count;
                col.max = max + column_count;
            } else {
                // If the range under study is in the middle we augment it
                col.max = max + column_count;
            }
            new_columns.push(col.clone());
        }
        // TODO: If in a row the cell to the right and left have the same style we should copy it

        worksheet.cols = new_columns;

        Ok(())
    }

    /// Deletes one or more columns from the model starting at the specified index.
    ///
    /// # Arguments
    ///
    /// * `sheet` - The sheet number to retrieve columns from.
    /// * `column` - The index of the first column to delete.
    /// * `count` - The number of columns to delete.
    pub fn delete_columns(
        &mut self,
        sheet: u32,
        column: i32,
        column_count: i32,
    ) -> Result<(), String> {
        self.delete_columns_displacing(sheet, column, column_count)
            .map(|_| ())
    }

    /// [`Model::delete_columns`], returning the formulas it rewrote.
    pub(crate) fn delete_columns_displacing(
        &mut self,
        sheet: u32,
        column: i32,
        column_count: i32,
    ) -> Result<Vec<DisplacedFormula>, String> {
        if column_count <= 0 {
            return Err("Please use insert columns instead".to_string());
        }
        if !(1..=LAST_COLUMN).contains(&column) {
            return Err(format!("Column number '{column}' is not valid."));
        }
        if column + column_count - 1 > LAST_COLUMN {
            return Err("Cannot delete columns beyond the last column of the sheet".to_string());
        }
        if !self.can_delete_columns(sheet, column, column_count)? {
            return Err(
                "Cannot delete columns because that would break an array formula".to_string(),
            );
        }

        self.reset_dynamic_array_spills(sheet)?;
        // first column being deleted
        let column_start = column;
        // last column being deleted
        let column_end = column + column_count - 1;

        // Remove the cells of the deleted columns and move the rest
        self.workbook
            .worksheet_mut(sheet)?
            .sheet_data
            .displace_columns(column_end + 1, -column_count);

        // Links move with their cells; the links of the deleted columns are removed
        displace_links(self.workbook.worksheet_mut(sheet)?, |r, c| {
            if c < column_start {
                Some((r, c))
            } else if c <= column_end {
                None
            } else {
                Some((r, c - column_count))
            }
        });

        // Merged ranges shrink or shift left; fully deleted ones are removed
        displace_merged_cells(
            self.workbook.worksheet_mut(sheet)?,
            |first_row, first_column, last_row, last_column| {
                let first = if first_column < column_start {
                    first_column
                } else if first_column <= column_end {
                    column_start
                } else {
                    first_column - column_count
                };
                let last = if last_column < column_start {
                    last_column
                } else if last_column <= column_end {
                    column_start - 1
                } else {
                    last_column - column_count
                };
                if last < first {
                    return None;
                }
                Some((first_row, first, last_row, last))
            },
        );

        // Update all formulas in the workbook
        let disp = DisplaceData::Column {
            sheet,
            column,
            delta: -column_count,
        };
        let displaced = self.displace_formulas(
            &disp,
            CellsMoved::Columns {
                sheet,
                first: column_end + 1,
                delta: -column_count,
            },
        )?;
        self.displace_cf_ranges(sheet, &disp);
        let worksheet = &mut self.workbook.worksheet_mut(sheet)?;

        // deletes all the column styles
        let mut new_columns = Vec::new();
        for col in worksheet.cols.iter_mut() {
            // range under study
            let min = col.min;
            let max = col.max;
            // In the diagram:
            // |xxxxx| range we are studying [min, max]
            // |*****| range we are deleting [column_start, column_end]
            // we are going to split it in three big cases:
            // ----------------|xxxxxxxx|-----------------
            // -----|*****|------------------------------- Case A
            // -------|**********|------------------------ Case B
            // -------------|**************|-------------- Case C
            // ------------------|****|------------------- Case D
            // ---------------------|**********|---------- Case E
            // -----------------------------|*****|------- Case F
            if column_start < min {
                if column_end < min {
                    // Case A
                    // We displace all columns
                    let mut new_column = col.clone();
                    new_column.min = min - column_count;
                    new_column.max = max - column_count;
                    new_columns.push(new_column);
                } else if column_end < max {
                    // Case B
                    // We displace the end
                    let mut new_column = col.clone();
                    new_column.min = column_start;
                    new_column.max = max - column_count;
                    new_columns.push(new_column);
                } else {
                    // Case C
                    // skip this, we are deleting the whole range
                }
            } else if column_start <= max {
                if column_end <= max {
                    // Case D
                    // We displace the end
                    let mut new_column = col.clone();
                    new_column.max = max - column_count;
                    new_columns.push(new_column);
                } else {
                    // Case E
                    let mut new_column = col.clone();
                    new_column.max = column_start - 1;
                    new_columns.push(new_column);
                }
            } else {
                // Case F
                // No action required
                new_columns.push(col.clone());
            }
        }
        worksheet.cols = new_columns;

        Ok(displaced)
    }

    // Returns true if inserting rows at `row` would not split any array formula.
    // Inserting at `row` shifts every row >= `row` down. A formula whose anchor
    // row is strictly above `row` but whose spill extends to `row` or below would
    // be split, so we must reject that.
    fn can_insert_rows(&self, sheet: u32, row: i32, _row_count: i32) -> Result<bool, String> {
        let worksheet = self.workbook.worksheet(sheet)?;
        for (r, _, cell) in worksheet.sheet_data.cells() {
            if let Cell::ArrayFormula {
                r: (_, height),
                kind: ArrayKind::Cse,
                ..
            } = &*cell
            {
                // The formula spans rows [r, r + height - 1].
                // Inserting at `row` splits it when the anchor is above `row`
                // but the spill reaches `row` or beyond.
                if r < row && row < r + height {
                    return Ok(false);
                }
            }
        }
        Ok(true)
    }

    // Returns true if inserting columns at `column` would not split any array formula.
    fn can_insert_columns(
        &self,
        sheet: u32,
        column: i32,
        _column_count: i32,
    ) -> Result<bool, String> {
        let worksheet = self.workbook.worksheet(sheet)?;
        for (_, c, cell) in worksheet.sheet_data.cells() {
            if let Cell::ArrayFormula {
                r: (width, _),
                kind: ArrayKind::Cse,
                ..
            } = &*cell
            {
                if c < column && column < c + width {
                    return Ok(false);
                }
            }
        }
        Ok(true)
    }

    // Returns true if deleting rows [row, row + row_count - 1] would not break any
    // array formula. An array formula must be either fully inside the deleted range
    // or fully outside it; any partial overlap is rejected.
    fn can_delete_rows(&self, sheet: u32, row: i32, row_count: i32) -> Result<bool, String> {
        let row_end = row + row_count; // exclusive upper bound
        let worksheet = self.workbook.worksheet(sheet)?;
        for (r, _, cell) in worksheet.sheet_data.cells() {
            if let Cell::ArrayFormula {
                r: (_, height),
                kind: ArrayKind::Cse,
                ..
            } = &*cell
            {
                // Formula row span: [r, r + height - 1]
                let overlaps = r < row_end && r + height > row;
                let contained = r >= row && r + height <= row_end;
                if overlaps && !contained {
                    return Ok(false);
                }
            }
        }
        Ok(true)
    }

    // Returns true if deleting columns [column, column + column_count - 1] would not
    // break any array formula.
    fn can_delete_columns(
        &self,
        sheet: u32,
        column: i32,
        column_count: i32,
    ) -> Result<bool, String> {
        let col_end = column + column_count; // exclusive upper bound
        let worksheet = self.workbook.worksheet(sheet)?;
        for (_, c, cell) in worksheet.sheet_data.cells() {
            if let Cell::ArrayFormula {
                r: (width, _),
                kind: ArrayKind::Cse,
                ..
            } = &*cell
            {
                // Formula column span: [c, c + width - 1]
                let overlaps = c < col_end && c + width > column;
                let contained = c >= column && c + width <= col_end;
                if overlaps && !contained {
                    return Ok(false);
                }
            }
        }
        Ok(true)
    }

    /// Inserts one or more new rows into the model at the specified index.
    ///
    /// # Arguments
    ///
    /// * `sheet` - The sheet number to retrieve columns from.
    /// * `row` - The index at which the new rows should be inserted.
    /// * `row_count` - The number of rows to insert.
    pub fn insert_rows(&mut self, sheet: u32, row: i32, row_count: i32) -> Result<(), String> {
        if row_count <= 0 {
            return Err("Cannot add a negative number of cells :)".to_string());
        }
        if !self.can_insert_rows(sheet, row, row_count)? {
            return Err("Cannot insert rows because that would break an array formula".to_string());
        }
        // Check if it is possible:
        let dimensions = self.workbook.worksheet(sheet)?.dimension();
        let last_row = dimensions.max_row + row_count;
        if last_row > LAST_ROW {
            return Err(
                "Cannot shift cells because that would delete cells at the end of a column"
                    .to_string(),
            );
        }

        self.reset_dynamic_array_spills(sheet)?;
        // Move cells
        self.workbook
            .worksheet_mut(sheet)?
            .sheet_data
            .displace_rows(row, row_count);
        // In the list of rows styles:
        // * Add all rows above the rows we are inserting unchanged
        // * Shift the ones below
        let rows = &self.workbook.worksheets[sheet as usize].rows;
        let mut new_rows = vec![];
        for r in rows {
            if r.r < row {
                new_rows.push(r.clone());
            } else if r.r >= row {
                let mut new_row = r.clone();
                new_row.r = r.r + row_count;
                new_rows.push(new_row);
            }
        }
        self.workbook.worksheets[sheet as usize].rows = new_rows;

        // Links move with their cells
        displace_links(self.workbook.worksheet_mut(sheet)?, |r, c| {
            if r >= row {
                Some((r + row_count, c))
            } else {
                Some((r, c))
            }
        });

        // Merged ranges shift down or grow when rows are inserted inside them
        displace_merged_cells(
            self.workbook.worksheet_mut(sheet)?,
            |first_row, first_column, last_row, last_column| {
                let first = if first_row >= row {
                    first_row + row_count
                } else {
                    first_row
                };
                let last = if last_row >= row {
                    last_row + row_count
                } else {
                    last_row
                };
                if first > LAST_ROW {
                    return None;
                }
                Some((first, first_column, last.min(LAST_ROW), last_column))
            },
        );

        // Update all formulas in the workbook
        let disp = DisplaceData::Row {
            sheet,
            row,
            delta: row_count,
        };
        self.displace_formulas(
            &disp,
            CellsMoved::Rows {
                sheet,
                first: row,
                delta: row_count,
            },
        )?;
        self.displace_cf_ranges(sheet, &disp);

        Ok(())
    }

    /// Deletes one or more rows from the model starting at the specified index.
    ///
    /// # Arguments
    ///
    /// * `sheet` - The sheet number to retrieve columns from.
    /// * `row` - The index of the first row to delete.
    /// * `row_count` - The number of rows to delete.
    pub fn delete_rows(&mut self, sheet: u32, row: i32, row_count: i32) -> Result<(), String> {
        self.delete_rows_displacing(sheet, row, row_count)
            .map(|_| ())
    }

    /// [`Model::delete_rows`], returning the formulas it rewrote.
    pub(crate) fn delete_rows_displacing(
        &mut self,
        sheet: u32,
        row: i32,
        row_count: i32,
    ) -> Result<Vec<DisplacedFormula>, String> {
        if row_count <= 0 {
            return Err("Please use insert rows instead".to_string());
        }
        if !(1..=LAST_ROW).contains(&row) {
            return Err(format!("Row number '{row}' is not valid."));
        }
        if row + row_count - 1 > LAST_ROW {
            return Err("Cannot delete rows beyond the last row of the sheet".to_string());
        }
        if !self.can_delete_rows(sheet, row, row_count)? {
            return Err("Cannot delete rows because that would break an array formula".to_string());
        }

        self.reset_dynamic_array_spills(sheet)?;
        // Remove the deleted rows and move up the ones below
        self.workbook
            .worksheet_mut(sheet)?
            .sheet_data
            .displace_rows(row + row_count, -row_count);
        // In the list of rows styles:
        // * Add all rows above the rows we are deleting unchanged
        // * Skip all those we are deleting
        // * Shift the ones below
        let rows = &self.workbook.worksheets[sheet as usize].rows;
        let mut new_rows = vec![];
        for r in rows {
            if r.r < row {
                new_rows.push(r.clone());
            } else if r.r >= row + row_count {
                let mut new_row = r.clone();
                new_row.r = r.r - row_count;
                new_rows.push(new_row);
            }
        }
        self.workbook.worksheets[sheet as usize].rows = new_rows;

        // Links move with their cells; the links of the deleted rows are removed
        displace_links(self.workbook.worksheet_mut(sheet)?, |r, c| {
            if r < row {
                Some((r, c))
            } else if r < row + row_count {
                None
            } else {
                Some((r - row_count, c))
            }
        });

        // Merged ranges shrink or shift up; fully deleted ones are removed
        displace_merged_cells(
            self.workbook.worksheet_mut(sheet)?,
            |first_row, first_column, last_row, last_column| {
                let first = if first_row < row {
                    first_row
                } else if first_row < row + row_count {
                    row
                } else {
                    first_row - row_count
                };
                let last = if last_row < row {
                    last_row
                } else if last_row < row + row_count {
                    row - 1
                } else {
                    last_row - row_count
                };
                if last < first {
                    return None;
                }
                Some((first, first_column, last, last_column))
            },
        );

        let disp = DisplaceData::Row {
            sheet,
            row,
            delta: -row_count,
        };
        let displaced = self.displace_formulas(
            &disp,
            CellsMoved::Rows {
                sheet,
                first: row + row_count,
                delta: -row_count,
            },
        )?;
        self.displace_cf_ranges(sheet, &disp);
        Ok(displaced)
    }

    // Inner column move: no boundary/can check, no spill reset.
    // Caller must have validated and reset spills before calling this.
    fn move_column_unchecked(&mut self, sheet: u32, column: i32, delta: i32) -> Result<(), String> {
        let target_column = column + delta;

        // Links move with their cells: take the moved column's links out and
        // shift the links of the columns in between. The moved links are
        // re-attached at the end, after the cells have been rebuilt (rebuilding
        // goes through `set_user_input`, which could auto-link URL-like values).
        let worksheet = self.workbook.worksheet_mut(sheet)?;
        let moved_links: Vec<(i32, Link)> = worksheet
            .links
            .iter()
            .filter(|(&(_, c), _)| c == column)
            .map(|(&(r, _), link)| (r, link.clone()))
            .collect();
        displace_links(worksheet, |r, c| {
            if c == column {
                None
            } else if delta > 0 && c > column && c <= target_column {
                Some((r, c - 1))
            } else if delta < 0 && c >= target_column && c < column {
                Some((r, c + 1))
            } else {
                Some((r, c))
            }
        });

        let original_refs = self
            .workbook
            .worksheet(sheet)?
            .column_cell_references(column)?;
        let mut original_cells = Vec::new();
        for r in &original_refs {
            let cell = self
                .workbook
                .worksheet(sheet)?
                .cell(r.row, column)
                .ok_or("Expected Cell to exist")?
                .into_owned();
            let style_idx = cell.get_style();
            let formula_or_value =
                self.get_cell_formula(sheet, r.row, column)?
                    .unwrap_or_else(|| {
                        cell.get_localized_text(
                            &self.workbook.shared_strings,
                            self.locale,
                            self.language,
                        )
                    });

            let mut array = None;

            match &cell {
                Cell::EmptyCell { .. }
                | Cell::BooleanCell { .. }
                | Cell::NumberCell { .. }
                | Cell::ErrorCell { .. }
                | Cell::SharedString { .. }
                | Cell::CellFormula { .. } => {
                    // This is a regular cell, we can just move it.
                }
                Cell::SpillCell { .. } => {
                    // This the spill of an array formula. Because dynamic arrays spills have been deleted
                    // We delete the spill
                    let worksheet = self.workbook.worksheet_mut(sheet)?;
                    worksheet.remove_cell(r.row, column)?;
                    continue;
                }
                Cell::ArrayFormula {
                    r,
                    kind: ArrayKind::Dynamic,
                    ..
                } => {
                    // We are moving the anchor of a dynamic formula.
                    // We assume the spill has been taken care of by the caller
                    debug_assert_eq!(*r, (1, 1));
                }
                Cell::ArrayFormula {
                    r,
                    kind: ArrayKind::Cse,
                    ..
                } => {
                    // This is an array formula, we need to move the whole range
                    // We rely on the calling function to check that the move is valid and does not split the array formula
                    array = Some(*r);
                }
            }

            original_cells.push((r.row, formula_or_value, style_idx, array));
            let ws = self.workbook.worksheet_mut(sheet)?;
            ws.remove_cell(r.row, column)?;
        }
        let width = self
            .workbook
            .worksheet(sheet)?
            .get_actual_column_width(column)?;
        let style = self.workbook.worksheet(sheet)?.get_column_style(column)?;
        let hidden = self.workbook.worksheet(sheet)?.is_column_hidden(column)?;
        if delta > 0 {
            for c in column + 1..=target_column {
                let refs = self.workbook.worksheet(sheet)?.column_cell_references(c)?;
                for r in refs {
                    self.move_cell(sheet, r.row, c, r.row, c - 1)?;
                }
                let w = self.workbook.worksheet(sheet)?.get_actual_column_width(c)?;
                let s = self.workbook.worksheet(sheet)?.get_column_style(c)?;
                let h = self.workbook.worksheet(sheet)?.is_column_hidden(c)?;
                self.workbook
                    .worksheet_mut(sheet)?
                    .set_column_width_and_style(c - 1, w, h, s)?;
            }
        } else {
            for c in (target_column..=column - 1).rev() {
                let refs = self.workbook.worksheet(sheet)?.column_cell_references(c)?;
                for r in refs {
                    self.move_cell(sheet, r.row, c, r.row, c + 1)?;
                }
                let w = self.workbook.worksheet(sheet)?.get_actual_column_width(c)?;
                let s = self.workbook.worksheet(sheet)?.get_column_style(c)?;
                let h = self.workbook.worksheet(sheet)?.is_column_hidden(c)?;
                self.workbook
                    .worksheet_mut(sheet)?
                    .set_column_width_and_style(c + 1, w, h, s)?;
            }
        }
        for (r, value, style_idx, array) in original_cells {
            if let Some(a) = array {
                self.set_user_array_formula(sheet, r, target_column, a.0, a.1, &value)?;
            } else {
                self.set_user_input(sheet, r, target_column, value)?;
            }
            self.workbook
                .worksheet_mut(sheet)?
                .set_cell_style(r, target_column, style_idx)?;
        }
        self.workbook
            .worksheet_mut(sheet)?
            .set_column_width_and_style(target_column, width, hidden, style)?;

        // Re-attach the moved links, discarding any link the rebuild auto-created
        let worksheet = self.workbook.worksheet_mut(sheet)?;
        worksheet.links.retain(|&(_, c), _| c != target_column);
        for (r, link) in moved_links {
            worksheet.links.insert((r, target_column), link);
        }

        let disp = DisplaceData::ColumnMove {
            sheet,
            column,
            delta,
        };
        self.displace_formulas(&disp, CellsMoved::None)?;
        self.displace_cf_ranges(sheet, &disp);
        Ok(())
    }

    // Inner row move: no boundary/can check, no spill reset.
    fn move_row_unchecked(&mut self, sheet: u32, row: i32, delta: i32) -> Result<(), String> {
        let target_row = row + delta;

        // Links move with their cells: take the moved row's links out and shift
        // the links of the rows in between. The moved links are re-attached at
        // the end, after the cells have been rebuilt (rebuilding goes through
        // `set_user_input`, which could auto-link URL-like values).
        let worksheet = self.workbook.worksheet_mut(sheet)?;
        let moved_links: Vec<(i32, Link)> = worksheet
            .links
            .iter()
            .filter(|(&(r, _), _)| r == row)
            .map(|(&(_, c), link)| (c, link.clone()))
            .collect();
        displace_links(worksheet, |r, c| {
            if r == row {
                None
            } else if delta > 0 && r > row && r <= target_row {
                Some((r - 1, c))
            } else if delta < 0 && r >= target_row && r < row {
                Some((r + 1, c))
            } else {
                Some((r, c))
            }
        });

        let original_cols = self.get_columns_for_row(sheet, row, false)?;
        let mut original_cells = Vec::new();
        for c in &original_cols {
            let cell = self
                .workbook
                .worksheet(sheet)?
                .cell(row, *c)
                .ok_or("Expected Cell to exist")?
                .into_owned();
            let style_idx = cell.get_style();
            let formula_or_value = self.get_cell_formula(sheet, row, *c)?.unwrap_or_else(|| {
                cell.get_localized_text(&self.workbook.shared_strings, self.locale, self.language)
            });
            let mut array = None;

            match &cell {
                Cell::EmptyCell { .. }
                | Cell::BooleanCell { .. }
                | Cell::NumberCell { .. }
                | Cell::ErrorCell { .. }
                | Cell::SharedString { .. }
                | Cell::CellFormula { .. } => {
                    // This is a regular cell, we can just move it.
                }
                Cell::SpillCell { .. } => {
                    // This the spill of an array formula. Because dynamic arrays spills have been deleted
                    // We delete the spill
                    let worksheet = self.workbook.worksheet_mut(sheet)?;
                    worksheet.remove_cell(row, *c)?;
                    continue;
                }
                Cell::ArrayFormula {
                    r,
                    kind: ArrayKind::Dynamic,
                    ..
                } => {
                    // We are moving the anchor of a dynamic formula.
                    // We assume the spill has been taken care of by the caller
                    debug_assert_eq!(*r, (1, 1));
                }
                Cell::ArrayFormula {
                    r,
                    kind: ArrayKind::Cse,
                    ..
                } => {
                    // This is an array formula, we need to move the whole range
                    // We rely on the calling function to check that the move is valid and does not split the array formula
                    array = Some(*r);
                }
            }
            original_cells.push((*c, formula_or_value, style_idx, array));
            let ws = self.workbook.worksheet_mut(sheet)?;
            ws.remove_cell(row, *c)?;
        }
        if delta > 0 {
            for r in row + 1..=target_row {
                let cols = self.get_columns_for_row(sheet, r, false)?;
                for c in cols {
                    self.move_cell(sheet, r, c, r - 1, c)?;
                }
            }
        } else {
            for r in (target_row..=row - 1).rev() {
                let cols = self.get_columns_for_row(sheet, r, false)?;
                for c in cols {
                    self.move_cell(sheet, r, c, r + 1, c)?;
                }
            }
        }
        for (c, value, style_idx, array) in original_cells {
            if let Some(array_range) = array {
                self.set_user_array_formula(
                    sheet,
                    target_row,
                    c,
                    array_range.0,
                    array_range.1,
                    &value,
                )?;
            } else {
                self.set_user_input(sheet, target_row, c, value)?;
            }
            self.workbook
                .worksheet_mut(sheet)?
                .set_cell_style(target_row, c, style_idx)?;
        }
        let worksheet = &mut self.workbook.worksheet_mut(sheet)?;
        let mut new_rows = Vec::new();
        for r in worksheet.rows.iter() {
            if r.r == row {
                let mut nr = r.clone();
                nr.r = target_row;
                new_rows.push(nr);
            } else if delta > 0 && r.r > row && r.r <= target_row {
                let mut nr = r.clone();
                nr.r -= 1;
                new_rows.push(nr);
            } else if delta < 0 && r.r < row && r.r >= target_row {
                let mut nr = r.clone();
                nr.r += 1;
                new_rows.push(nr);
            } else {
                new_rows.push(r.clone());
            }
        }
        worksheet.rows = new_rows;

        // Re-attach the moved links, discarding any link the rebuild auto-created
        let worksheet = self.workbook.worksheet_mut(sheet)?;
        worksheet.links.retain(|&(r, _), _| r != target_row);
        for (c, link) in moved_links {
            worksheet.links.insert((target_row, c), link);
        }

        let disp = DisplaceData::RowMove { sheet, row, delta };
        self.displace_formulas(&disp, CellsMoved::None)?;
        self.displace_cf_ranges(sheet, &disp);
        Ok(())
    }

    // Returns true if moving columns [column, column+column_count-1] by delta would not
    // split any CSE array formula. A formula is OK if its column span is fully within
    // the moved group, fully within the displaced zone, or fully outside both.
    fn can_move_columns_action(
        &self,
        sheet: u32,
        column: i32,
        column_count: i32,
        delta: i32,
    ) -> Result<bool, String> {
        if delta == 0 {
            return Ok(true);
        }

        let group_start = column;
        let group_end = column + column_count - 1;

        let (displace_start, displace_end) = if delta > 0 {
            (group_end + 1, group_end + delta)
        } else {
            (group_start + delta, group_start - 1)
        };

        let overlaps = |a_start: i32, a_end: i32, b_start: i32, b_end: i32| {
            a_start <= b_end && b_start <= a_end
        };

        let contains = |a_start: i32, a_end: i32, b_start: i32, b_end: i32| {
            a_start <= b_start && b_end <= a_end
        };

        let interval_is_safe = |array_start: i32, array_end: i32| {
            let safe_for = |start: i32, end: i32| {
                !overlaps(start, end, array_start, array_end)
                    || contains(start, end, array_start, array_end)
            };
            safe_for(group_start, group_end) && safe_for(displace_start, displace_end)
        };

        let cell_coords: Vec<(i32, i32)> = {
            let worksheet = self.workbook.worksheet(sheet)?;
            worksheet
                .sheet_data
                .cells()
                .map(|(r, c, _)| (r, c))
                .collect()
        };

        for (r, c) in cell_coords {
            match self.get_cell_structure(sheet, r, c)? {
                CellStructure::ArrayFormula { range } => {
                    let (width, _) = range;
                    let array_start_col = c;
                    let array_end_col = c + width - 1;

                    if !interval_is_safe(array_start_col, array_end_col) {
                        return Ok(false);
                    }
                }
                CellStructure::SpillArray { anchor, range } => {
                    let (width, _) = range;
                    let (_, array_start_col) = anchor;
                    let array_end_col = array_start_col + width - 1;

                    if !interval_is_safe(array_start_col, array_end_col) {
                        return Ok(false);
                    }
                }
                _ => {}
            }
        }

        Ok(true)
    }

    // Returns true if moving rows [row, row+row_count-1] by delta would not
    // split any CSE array formula.
    // That could happen because:
    // * rows are moved in the middle of an array formula
    // * we move part of an array
    fn can_move_rows_action(
        &self,
        sheet: u32,
        row: i32,
        row_count: i32,
        delta: i32,
    ) -> Result<bool, String> {
        if delta == 0 {
            return Ok(true);
        }

        let group_start = row;
        let group_end = row + row_count - 1;

        let (displace_start, displace_end) = if delta > 0 {
            (group_end + 1, group_end + delta)
        } else {
            (group_start + delta, group_start - 1)
        };

        let overlaps = |a_start: i32, a_end: i32, b_start: i32, b_end: i32| {
            a_start <= b_end && b_start <= a_end
        };

        let contains = |a_start: i32, a_end: i32, b_start: i32, b_end: i32| {
            a_start <= b_start && b_end <= a_end
        };

        let interval_is_safe = |array_start: i32, array_end: i32| {
            let safe_for = |start: i32, end: i32| {
                !overlaps(start, end, array_start, array_end)
                    || contains(start, end, array_start, array_end)
            };

            safe_for(group_start, group_end) && safe_for(displace_start, displace_end)
        };

        // list of all the cells in the sheet
        let cell_coords: Vec<(i32, i32)> = {
            let worksheet = self.workbook.worksheet(sheet)?;
            worksheet
                .sheet_data
                .cells()
                .map(|(r, c, _)| (r, c))
                .collect()
        };

        for (r, c) in cell_coords {
            match self.get_cell_structure(sheet, r, c)? {
                CellStructure::ArrayFormula { range } => {
                    let (_, height) = range;
                    let array_start_row = r;
                    let array_end_row = r + height - 1;

                    if !interval_is_safe(array_start_row, array_end_row) {
                        return Ok(false);
                    }
                }
                CellStructure::SpillArray { anchor, range } => {
                    let (_, height) = range;
                    let (array_start_row, _) = anchor;
                    let array_end_row = array_start_row + height - 1;

                    if !interval_is_safe(array_start_row, array_end_row) {
                        return Ok(false);
                    }
                }
                _ => {}
            }
        }

        Ok(true)
    }

    /// Moves a group of columns [column, column+column_count-1] by delta positions.
    /// CSE array formulas fully within the moved group are preserved as arrays.
    /// Displaces cells due to a move column action
    /// from initial_column to target_column = initial_column + column_delta
    /// References will be updated following:
    /// Cell references:
    ///    * All cell references to initial_column will go to target_column
    ///    * All cell references to columns in between (initial_column, target_column] will be displaced one to the left
    ///    * All other cell references are left unchanged
    ///      Ranges. This is the tricky bit:
    ///    * Column is one of the extremes of the range. The new extreme would be target_column.
    ///      Range is then normalized
    ///    * Any other case, range is left unchanged.
    ///      NOTE: This moves the data and column styles along with the formulas
    pub fn move_columns_action(
        &mut self,
        sheet: u32,
        column: i32,
        column_count: i32,
        delta: i32,
    ) -> Result<(), String> {
        if column_count <= 0 || delta == 0 {
            return Ok(());
        }
        let target_first = column + delta;
        let target_last = column + column_count - 1 + delta;
        if !(1..=LAST_COLUMN).contains(&target_first) || !(1..=LAST_COLUMN).contains(&target_last) {
            return Err("Target column out of boundaries".to_string());
        }
        if !(1..=LAST_COLUMN).contains(&column)
            || !(1..=LAST_COLUMN).contains(&(column + column_count - 1))
        {
            return Err("Initial column out of boundaries".to_string());
        }
        if !self.can_move_columns_action(sheet, column, column_count, delta)? {
            return Err(
                "Cannot move columns because that would split an array formula".to_string(),
            );
        }
        let group_end = column + column_count - 1;
        if self
            .workbook
            .worksheet(sheet)?
            .merged_cells
            .iter()
            .any(|m| !interval_survives_move(m.column, m.last_column(), column, group_end, delta))
        {
            return Err("Cannot move columns because that would split a merged cell".to_string());
        }
        self.reset_dynamic_array_spills(sheet)?;

        // Merged ranges are remapped wholesale at the end; take them out so the
        // per-column rebuild (which goes through `set_user_input`) does not trip
        // over the covered-cell guard.
        let merged_cells = std::mem::take(&mut self.workbook.worksheet_mut(sheet)?.merged_cells);

        // Move columns in the correct order
        if delta > 0 {
            for col in (column..column + column_count).rev() {
                self.move_column_unchecked(sheet, col, delta)?;
            }
        } else {
            for col in column..column + column_count {
                self.move_column_unchecked(sheet, col, delta)?;
            }
        }

        self.workbook.worksheet_mut(sheet)?.merged_cells = merged_cells
            .into_iter()
            .map(|mut m| {
                let (first, last) = displace_interval_for_move(
                    m.column,
                    m.last_column(),
                    column,
                    group_end,
                    delta,
                    column_count,
                );
                m.column = first;
                m.width = last - first + 1;
                m
            })
            .collect();

        Ok(())
    }

    /// Displaces cells due to a move row action
    /// from initial_row to target_row = initial_row + row_delta
    /// References will be updated following the same rules as move_column_action
    /// NOTE: This moves the data and row styles along with the formulas
    /// Moves a group of rows [row, row+row_count-1] by delta positions.
    /// CSE array formulas fully within the moved group are preserved as arrays.
    pub fn move_rows_action(
        &mut self,
        sheet: u32,
        row: i32,
        row_count: i32,
        delta: i32,
    ) -> Result<(), String> {
        if row_count <= 0 || delta == 0 {
            return Ok(());
        }
        let target_first = row + delta;
        let target_last = row + row_count - 1 + delta;
        if !(1..=LAST_ROW).contains(&target_first) || !(1..=LAST_ROW).contains(&target_last) {
            return Err("Target row out of boundaries".to_string());
        }
        if !(1..=LAST_ROW).contains(&row) || !(1..=LAST_ROW).contains(&(row + row_count - 1)) {
            return Err("Initial row out of boundaries".to_string());
        }
        if !self.can_move_rows_action(sheet, row, row_count, delta)? {
            return Err("Cannot move rows because that would split an array formula".to_string());
        }
        let group_end = row + row_count - 1;
        if self
            .workbook
            .worksheet(sheet)?
            .merged_cells
            .iter()
            .any(|m| !interval_survives_move(m.row, m.last_row(), row, group_end, delta))
        {
            return Err("Cannot move rows because that would split a merged cell".to_string());
        }
        self.reset_dynamic_array_spills(sheet)?;

        // Merged ranges are remapped wholesale at the end; take them out so the
        // per-row rebuild (which goes through `set_user_input`) does not trip
        // over the covered-cell guard.
        let merged_cells = std::mem::take(&mut self.workbook.worksheet_mut(sheet)?.merged_cells);

        // Move rows in the correct order
        if delta > 0 {
            for r in (row..row + row_count).rev() {
                self.move_row_unchecked(sheet, r, delta)?;
            }
        } else {
            for r in row..row + row_count {
                self.move_row_unchecked(sheet, r, delta)?;
            }
        }

        self.workbook.worksheet_mut(sheet)?.merged_cells = merged_cells
            .into_iter()
            .map(|mut m| {
                let (first, last) = displace_interval_for_move(
                    m.row,
                    m.last_row(),
                    row,
                    group_end,
                    delta,
                    row_count,
                );
                m.row = first;
                m.height = last - first + 1;
                m
            })
            .collect();

        Ok(())
    }
}
