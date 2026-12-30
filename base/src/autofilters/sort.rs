use std::cmp::Ordering;

use crate::{
    autofilters::range::FilterRange,
    cell::CellValue,
    constants::{LAST_COLUMN, LAST_ROW},
    functions::collation::compare_texts,
    types::{ArrayKind, Cell, CellType},
    Model,
};

/// How the sort condition of an autofilter wants its data rows, see
/// [Model::permute_rows].
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RowSort {
    pub(crate) first_row: i32,
    pub(crate) first_column: i32,
    pub(crate) last_column: i32,
    pub(crate) order: Vec<i32>,
}

/// What a cell holds, in the order Excel sorts it: numbers, then text, then
/// booleans and then errors. Blanks always go last.
enum SortKey {
    Number(f64),
    Text(String),
    Boolean(bool),
    Error,
    Blank,
}

impl SortKey {
    fn rank(&self) -> u8 {
        match self {
            SortKey::Number(_) => 0,
            SortKey::Text(_) => 1,
            SortKey::Boolean(_) => 2,
            SortKey::Error => 3,
            SortKey::Blank => 4,
        }
    }

    fn compare(&self, other: &SortKey, descending: bool) -> Ordering {
        let ordering = match (self, other) {
            // Blanks are last, also in descending order
            (SortKey::Blank, SortKey::Blank) => return Ordering::Equal,
            (SortKey::Blank, _) => return Ordering::Greater,
            (_, SortKey::Blank) => return Ordering::Less,
            (SortKey::Number(a), SortKey::Number(b)) => a.total_cmp(b),
            (SortKey::Text(a), SortKey::Text(b)) => compare_texts(a, b),
            (SortKey::Boolean(a), SortKey::Boolean(b)) => a.cmp(b),
            (a, b) => a.rank().cmp(&b.rank()),
        };
        if descending {
            ordering.reverse()
        } else {
            ordering
        }
    }
}

/// The inverse of a row order (see [Model::permute_rows]): applying one after the
/// other leaves the rows where they were.
pub(crate) fn inverse_row_order(order: &[i32]) -> Vec<i32> {
    let mut inverse = vec![0; order.len()];
    for (index, offset) in order.iter().enumerate() {
        if let Some(i) = inverse.get_mut(*offset as usize) {
            *i = index as i32;
        }
    }
    inverse
}

impl<'a> Model<'a> {
    /// The order in which the sort condition of the autofilter wants the data rows.
    /// It is what [Model::permute_rows] needs.
    /// Returns `None` if there is nothing to move.
    pub(crate) fn auto_filter_sort_order(&self, sheet: u32) -> Result<Option<RowSort>, String> {
        let worksheet = self.workbook.worksheet(sheet)?;
        let auto_filter = match &worksheet.auto_filter {
            Some(auto_filter) => auto_filter,
            None => return Ok(None),
        };
        let sort = match &auto_filter.sort {
            Some(sort) => sort,
            None => return Ok(None),
        };
        let range = FilterRange::parse(&auto_filter.range)?;
        let first_row = range.first_row + 1;
        let column = range.first_column + sort.column;
        let keys: Vec<SortKey> = (first_row..=range.last_row)
            .map(|row| match worksheet.cell(row, column) {
                Some(cell) => {
                    if cell.get_type() == CellType::ErrorValue {
                        return SortKey::Error;
                    }
                    match cell.value(&self.workbook.shared_strings, self.language) {
                        CellValue::None => SortKey::Blank,
                        CellValue::Number(v) => SortKey::Number(v),
                        CellValue::Boolean(v) => SortKey::Boolean(v),
                        CellValue::String(v) => SortKey::Text(v),
                    }
                }
                None => SortKey::Blank,
            })
            .collect();
        let mut order: Vec<i32> = (0..range.data_row_count()).collect();
        // The sort is stable: rows with the same value keep their order
        order.sort_by(|a, b| keys[*a as usize].compare(&keys[*b as usize], sort.descending));
        if order.iter().enumerate().all(|(i, o)| i as i32 == *o) {
            return Ok(None);
        }
        Ok(Some(RowSort {
            first_row,
            first_column: range.first_column,
            last_column: range.last_column,
            order,
        }))
    }

    /// Reorders the rows of a range, as sorting does: the cells in columns
    /// `first_column` to `last_column` that were in row `first_row + order[i]` end
    /// up in row `first_row + i`. `order` must be a permutation of `0..order.len()`.
    ///
    /// Only the cells in those columns move, with their styles, formulas and links.
    /// Cells in other columns and the height, style and hidden state of the rows
    /// stay where they are. Formulas behave like in a copy: relative references keep
    /// pointing to the same relative position and formulas in other cells keep
    /// pointing to the same position, not to the same content.
    ///
    /// Fails if a merged cell or an array (a CSE array formula or a dynamic array
    /// that spills) has cells in the range.
    pub(crate) fn permute_rows(
        &mut self,
        sheet: u32,
        first_row: i32,
        first_column: i32,
        last_column: i32,
        order: &[i32],
    ) -> Result<(), String> {
        let count = order.len() as i32;
        if count == 0 {
            return Ok(());
        }
        let last_row = first_row + count - 1;
        if first_row < 1 || last_row > LAST_ROW {
            return Err("Rows out of boundaries".to_string());
        }
        if first_column < 1 || last_column > LAST_COLUMN || first_column > last_column {
            return Err("Columns out of boundaries".to_string());
        }
        // `position[j]` is where the row at `first_row + j` goes
        let mut position = vec![-1; order.len()];
        for (index, offset) in order.iter().enumerate() {
            match position.get_mut(*offset as usize) {
                Some(p) if *p == -1 && *offset >= 0 => *p = index as i32,
                _ => return Err("Invalid row order".to_string()),
            }
        }

        let worksheet = self.workbook.worksheet(sheet)?;
        if worksheet.merged_cells.iter().any(|m| {
            m.row <= last_row
                && m.last_row() >= first_row
                && m.column <= last_column
                && m.last_column() >= first_column
        }) {
            return Err("Cannot sort rows with merged cells".to_string());
        }
        for row in first_row..=last_row {
            for (_, cell) in
                worksheet
                    .sheet_data
                    .cells_in_row_between(row, first_column, last_column)
            {
                // Sorting would move part of an array, Excel does not do it either.
                // A dynamic array formula that does not spill is a normal cell.
                let in_array = match &*cell {
                    Cell::ArrayFormula { kind, r, .. } => *kind == ArrayKind::Cse || *r != (1, 1),
                    Cell::SpillCell { .. } => true,
                    _ => false,
                };
                if in_array {
                    return Err("Cannot sort rows: you cannot change part of an array".to_string());
                }
            }
        }

        // The dynamic arrays of the sheet might spill differently in the next evaluation
        self.reset_dynamic_array_spills(sheet)?;

        let new_row = |row: i32| {
            if row >= first_row && row <= last_row {
                first_row + position[(row - first_row) as usize]
            } else {
                row
            }
        };
        let worksheet = self.workbook.worksheet_mut(sheet)?;
        worksheet
            .sheet_data
            .permute_rows(first_row, first_column, last_column, order);
        let links = std::mem::take(&mut worksheet.links);
        worksheet.links = links
            .into_iter()
            .map(|((row, column), link)| {
                if column >= first_column && column <= last_column {
                    ((new_row(row), column), link)
                } else {
                    ((row, column), link)
                }
            })
            .collect();
        Ok(())
    }
}
