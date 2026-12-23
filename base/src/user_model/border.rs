use crate::{
    constants::{LAST_COLUMN, LAST_ROW},
    expressions::types::Area,
};

use super::{
    border_utils::is_max_border, common::BorderType, history::Diff, visible_cells::expand_runs,
    BorderArea, UserModel,
};

// The side of a cell
enum Side {
    Top,
    Right,
    Bottom,
    Left,
}

impl<'a> UserModel<'a> {
    // The closest visible row above `row`, if there is one
    fn visible_row_before(&self, sheet: u32, row: i32) -> Result<Option<i32>, String> {
        let hidden = self.hidden_rows(sheet)?;
        Ok((1..row).rev().find(|r| !hidden.contains(r)))
    }

    // The closest visible row below `row`, if there is one
    fn visible_row_after(&self, sheet: u32, row: i32) -> Result<Option<i32>, String> {
        let hidden = self.hidden_rows(sheet)?;
        Ok((row + 1..=LAST_ROW).find(|r| !hidden.contains(r)))
    }

    // The closest visible column to the left of `column`, if there is one
    fn visible_column_before(&self, sheet: u32, column: i32) -> Result<Option<i32>, String> {
        Ok(self
            .visible_columns(sheet, 1, column - 1)?
            .last()
            .map(|&(_, last)| last))
    }

    // The closest visible column to the right of `column`, if there is one
    fn visible_column_after(&self, sheet: u32, column: i32) -> Result<Option<i32>, String> {
        Ok(self
            .visible_columns(sheet, column + 1, LAST_COLUMN)?
            .first()
            .map(|&(first, _)| first))
    }

    fn update_single_cell_border(
        &mut self,
        border_area: &BorderArea,
        cell: (u32, i32, i32),
        range: (i32, i32, i32, i32),
        diff_list: &mut Vec<Diff>,
    ) -> Result<(), String> {
        let (sheet, row, column) = cell;
        let (first_row, first_column, last_row, last_column) = range;

        let old_value = self.model.get_cell_style_or_none(sheet, row, column)?;
        // A cell without a style of its own shows the one of its row or
        // column: the border goes on top of that
        let mut new_value = self.model.get_style_for_cell(sheet, row, column)?;
        match border_area.r#type {
            BorderType::All => {
                new_value.border.top = Some(border_area.item.clone());
                new_value.border.right = Some(border_area.item.clone());
                new_value.border.bottom = Some(border_area.item.clone());
                new_value.border.left = Some(border_area.item.clone());
            }
            BorderType::Inner => {
                if row != first_row {
                    new_value.border.top = Some(border_area.item.clone());
                }
                if row != last_row {
                    new_value.border.bottom = Some(border_area.item.clone());
                }
                if column != first_column {
                    new_value.border.left = Some(border_area.item.clone());
                }
                if column != last_column {
                    new_value.border.right = Some(border_area.item.clone());
                }
            }
            BorderType::Outer => {
                if row == first_row {
                    new_value.border.top = Some(border_area.item.clone());
                }
                if row == last_row {
                    new_value.border.bottom = Some(border_area.item.clone());
                }
                if column == first_column {
                    new_value.border.left = Some(border_area.item.clone());
                }
                if column == last_column {
                    new_value.border.right = Some(border_area.item.clone());
                }
            }
            BorderType::Top => {
                if row == first_row {
                    new_value.border.top = Some(border_area.item.clone());
                }
            }
            BorderType::Right => {
                if column == last_column {
                    new_value.border.right = Some(border_area.item.clone());
                }
            }
            BorderType::Bottom => {
                if row == last_row {
                    new_value.border.bottom = Some(border_area.item.clone());
                }
            }
            BorderType::Left => {
                if column == first_column {
                    new_value.border.left = Some(border_area.item.clone());
                }
            }
            BorderType::CenterH => {
                if row != first_row {
                    new_value.border.top = Some(border_area.item.clone());
                }
                if row != last_row {
                    new_value.border.bottom = Some(border_area.item.clone());
                }
            }
            BorderType::CenterV => {
                if column != first_column {
                    new_value.border.left = Some(border_area.item.clone());
                }
                if column != last_column {
                    new_value.border.right = Some(border_area.item.clone());
                }
            }
            BorderType::None => {
                new_value.border.top = None;
                new_value.border.right = None;
                new_value.border.bottom = None;
                new_value.border.left = None;
            }
        }
        self.model.set_cell_style(sheet, row, column, &new_value)?;
        diff_list.push(Diff::SetCellStyle {
            sheet,
            row,
            column,
            old_value: Box::new(old_value),
            new_value: Box::new(new_value),
        });
        Ok(())
    }

    fn set_rows_with_border(
        &mut self,
        sheet: u32,
        first_row: i32,
        last_row: i32,
        border_area: &BorderArea,
    ) -> Result<(), String> {
        let mut diff_list = Vec::new();
        // The border goes around the visible rows, hidden rows are left as they are
        let rows = expand_runs(&self.visible_rows(sheet, first_row, last_row)?);
        let (first_row, last_row) = match (rows.first(), rows.last()) {
            (Some(&first), Some(&last)) => (first, last),
            _ => return Ok(()),
        };
        let hidden_columns = self.hidden_columns(sheet)?;
        for row in rows {
            let old_value = self.model.get_row_style(sheet, row)?;
            let mut new_value = match &old_value {
                Some(value) => value.clone(),
                None => Default::default(),
            };

            match border_area.r#type {
                BorderType::All => {
                    new_value.border.top = Some(border_area.item.clone());
                    new_value.border.right = Some(border_area.item.clone());
                    new_value.border.bottom = Some(border_area.item.clone());
                    new_value.border.left = Some(border_area.item.clone());
                }
                BorderType::Inner => {
                    if row != first_row {
                        new_value.border.top = Some(border_area.item.clone());
                    }
                    if row != last_row {
                        new_value.border.bottom = Some(border_area.item.clone());
                    }
                }
                BorderType::Outer => {
                    if row == first_row {
                        new_value.border.top = Some(border_area.item.clone());
                    }
                    if row == last_row {
                        new_value.border.bottom = Some(border_area.item.clone());
                    }
                }
                BorderType::Top => {
                    if row == first_row {
                        new_value.border.top = Some(border_area.item.clone());
                    }
                }
                BorderType::Right => {
                    // noop
                }
                BorderType::Bottom => {
                    if row == last_row {
                        new_value.border.bottom = Some(border_area.item.clone());
                    }
                }
                BorderType::Left => {
                    // noop
                }
                BorderType::CenterH => {
                    if row != first_row {
                        new_value.border.top = Some(border_area.item.clone());
                    }
                    if row != last_row {
                        new_value.border.bottom = Some(border_area.item.clone());
                    }
                }
                BorderType::CenterV => {
                    new_value.border.left = Some(border_area.item.clone());
                    new_value.border.right = Some(border_area.item.clone());
                }
                BorderType::None => {
                    new_value.border.top = None;
                    new_value.border.right = None;
                    new_value.border.bottom = None;
                    new_value.border.left = None;
                }
            }

            // We need to go throw each non-empty cell in the row
            let columns: Vec<i32> = self
                .model
                .workbook
                .worksheet(sheet)?
                .sheet_data
                .columns_in_row(row);
            for column in columns {
                if hidden_columns.contains(&column) {
                    continue;
                }
                self.update_single_cell_border(
                    border_area,
                    (sheet, row, column),
                    (first_row, 1, last_row, LAST_COLUMN),
                    &mut diff_list,
                )?;
            }
            // The cells in hidden columns keep their style
            for &column in &hidden_columns {
                self.pin_cell_style(sheet, row, column, &mut diff_list)?;
            }

            self.model.set_row_style(sheet, row, &new_value)?;
            diff_list.push(Diff::SetRowStyle {
                sheet,
                row,
                old_value: Box::new(old_value),
                new_value: Box::new(new_value),
            });
        }
        // TODO: We need to check the rows above and below. also any non empty cell in the rows above and below.
        self.push_diff_list(diff_list);
        Ok(())
    }

    fn set_columns_with_border(
        &mut self,
        sheet: u32,
        first_column: i32,
        last_column: i32,
        border_area: &BorderArea,
    ) -> Result<(), String> {
        let mut diff_list = Vec::new();
        // We need all the rows in the column to update the style
        // NB: This is too much, this is all the rows that have values
        let data_rows: Vec<i32> = self.model.workbook.worksheet(sheet)?.sheet_data.rows();
        let styled_rows = &self.model.workbook.worksheet(sheet)?.rows.clone();
        // The border goes around the visible columns, hidden columns are left as they are
        let columns = expand_runs(&self.visible_columns(sheet, first_column, last_column)?);
        let (first_column, last_column) = match (columns.first(), columns.last()) {
            (Some(&first), Some(&last)) => (first, last),
            _ => return Ok(()),
        };
        for column in columns {
            let old_value = self.model.get_column_style(sheet, column)?;
            let mut new_value = match &old_value {
                Some(value) => value.clone(),
                None => Default::default(),
            };

            match border_area.r#type {
                BorderType::All => {
                    new_value.border.top = Some(border_area.item.clone());
                    new_value.border.right = Some(border_area.item.clone());
                    new_value.border.bottom = Some(border_area.item.clone());
                    new_value.border.left = Some(border_area.item.clone());
                }
                BorderType::Inner => {
                    if column != first_column {
                        new_value.border.left = Some(border_area.item.clone());
                    }
                    if column != last_column {
                        new_value.border.right = Some(border_area.item.clone());
                    }
                }
                BorderType::Outer => {
                    if column == first_column {
                        new_value.border.left = Some(border_area.item.clone());
                    }
                    if column == last_column {
                        new_value.border.right = Some(border_area.item.clone());
                    }
                }
                BorderType::Top => {
                    // noop
                }
                BorderType::Right => {
                    if column == last_column {
                        new_value.border.right = Some(border_area.item.clone());
                    }
                }
                BorderType::Bottom => {
                    // noop
                }
                BorderType::Left => {
                    if column == first_column {
                        new_value.border.left = Some(border_area.item.clone());
                    }
                }
                BorderType::CenterH => {
                    new_value.border.top = Some(border_area.item.clone());
                    new_value.border.bottom = Some(border_area.item.clone());
                }
                BorderType::CenterV => {
                    if column != first_column {
                        new_value.border.left = Some(border_area.item.clone());
                    }
                    if column != last_column {
                        new_value.border.right = Some(border_area.item.clone());
                    }
                }
                BorderType::None => {
                    new_value.border.top = None;
                    new_value.border.right = None;
                    new_value.border.bottom = None;
                    new_value.border.left = None;
                }
            }
            // We need to go through each non empty cell in the column
            for &row in &data_rows {
                if self.model.workbook.worksheet(sheet)?.is_row_hidden(row)? {
                    continue;
                }
                if self
                    .model
                    .workbook
                    .worksheet(sheet)?
                    .cell(row, column)
                    .is_some()
                {
                    self.update_single_cell_border(
                        border_area,
                        (sheet, row, column),
                        (1, first_column, LAST_ROW, last_column),
                        &mut diff_list,
                    )?;
                }
            }

            // We also need to overwrite those that have a row style
            for row_s in styled_rows.iter() {
                let row = row_s.r;
                if row_s.hidden {
                    // The cells in hidden rows keep their style
                    self.pin_cell_style(sheet, row, column, &mut diff_list)?;
                    continue;
                }
                self.update_single_cell_border(
                    border_area,
                    (sheet, row, column),
                    (1, first_column, LAST_ROW, last_column),
                    &mut diff_list,
                )?;
            }

            self.model.set_column_style(sheet, column, &new_value)?;
            diff_list.push(Diff::SetColumnStyle {
                sheet,
                column,
                old_value: Box::new(old_value),
                new_value: Box::new(new_value),
            });
        }
        // We need to check the borders of the column to the left and the column to the right
        // We also need to check every non-empty cell in the columns to the left and right
        self.push_diff_list(diff_list);
        Ok(())
    }

    /// Sets the border in an area of cells.
    /// When setting the border we need to check if the adjacent cells have a "heavier" border
    /// If that is the case we need to change it
    pub fn set_area_with_border(
        &mut self,
        range: &Area,
        border_area: &BorderArea,
    ) -> Result<(), String> {
        let sheet = range.sheet;
        let first_row = range.row;
        let first_column = range.column;
        let last_row = first_row + range.height - 1;
        let last_column = first_column + range.width - 1;
        if first_row == 1 && last_row == LAST_ROW {
            // full columns
            self.set_columns_with_border(sheet, first_column, last_column, border_area)?;
            return Ok(());
        }
        if first_column == 1 && last_column == LAST_COLUMN {
            // full rows
            self.set_rows_with_border(sheet, first_row, last_row, border_area)?;
            return Ok(());
        }
        // The visible cells are bordered as if the hidden ones were not there: the
        // border goes around them and the neighbours are the closest visible cells.
        // Hidden cells are left as they are.
        let rows = expand_runs(&self.visible_rows(sheet, first_row, last_row)?);
        let columns = expand_runs(&self.visible_columns(sheet, first_column, last_column)?);
        let (first_row, last_row, first_column, last_column) =
            match (rows.first(), rows.last(), columns.first(), columns.last()) {
                (Some(&r1), Some(&r2), Some(&c1), Some(&c2)) => (r1, r2, c1, c2),
                _ => return Ok(()),
            };
        let mut diff_list = Vec::new();
        for &row in &rows {
            for &column in &columns {
                self.update_single_cell_border(
                    border_area,
                    (sheet, row, column),
                    (first_row, first_column, last_row, last_column),
                    &mut diff_list,
                )?;
            }
        }

        let border_type = &border_area.r#type;
        let all_sides = [BorderType::All, BorderType::None, BorderType::Outer];
        // The four sides: the neighbour cells and the border of them that touches the area
        let mut neighbours = Vec::new();
        // bottom of the cells above the first
        if all_sides.contains(border_type) || *border_type == BorderType::Top {
            if let Some(row) = self.visible_row_before(sheet, first_row)? {
                neighbours.extend(columns.iter().map(|&column| (row, column, Side::Bottom)));
            }
        }
        // Cells to the right
        if all_sides.contains(border_type) || *border_type == BorderType::Right {
            if let Some(column) = self.visible_column_after(sheet, last_column)? {
                neighbours.extend(rows.iter().map(|&row| (row, column, Side::Left)));
            }
        }
        // Cells below
        if all_sides.contains(border_type) || *border_type == BorderType::Bottom {
            if let Some(row) = self.visible_row_after(sheet, last_row)? {
                neighbours.extend(columns.iter().map(|&column| (row, column, Side::Top)));
            }
        }
        // Cells to the left
        if all_sides.contains(border_type) || *border_type == BorderType::Left {
            if let Some(column) = self.visible_column_before(sheet, first_column)? {
                neighbours.extend(rows.iter().map(|&row| (row, column, Side::Right)));
            }
        }
        for (row, column, side) in neighbours {
            let old_value = self.model.get_style_for_cell(sheet, row, column)?;
            let mut style = old_value.clone();
            let border = match side {
                Side::Top => &mut style.border.top,
                Side::Right => &mut style.border.right,
                Side::Bottom => &mut style.border.bottom,
                Side::Left => &mut style.border.left,
            };
            // If the border in the adjacent cell is "heavier" we change it
            if is_max_border(Some(&border_area.item), border.as_ref()) {
                *border = if border_area.r#type == BorderType::None {
                    None
                } else {
                    Some(border_area.item.clone())
                };
                self.model.set_cell_style(sheet, row, column, &style)?;
                diff_list.push(Diff::SetCellStyle {
                    sheet,
                    row,
                    column,
                    old_value: Box::new(Some(old_value)),
                    new_value: Box::new(style),
                });
            }
        }

        self.push_diff_list(diff_list);
        Ok(())
    }
}
