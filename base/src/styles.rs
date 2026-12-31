use crate::{
    model::Model,
    number_format::{get_default_num_fmt_id, get_new_num_fmt_index, get_num_fmt},
    types::{
        Alignment, Border, CellStyleXfs, CellStyles, CellXfs, Dxf, Fill, Font, NumFmt, Style,
        StyleIncludes, Styles,
    },
};

impl Styles {
    fn get_font_index(&self, font: &Font) -> Option<i32> {
        for (font_index, item) in self.fonts.iter().enumerate() {
            if item == font {
                return Some(font_index as i32);
            }
        }
        None
    }
    fn get_fill_index(&self, fill: &Fill) -> Option<i32> {
        for (fill_index, item) in self.fills.iter().enumerate() {
            if item == fill {
                return Some(fill_index as i32);
            }
        }
        None
    }
    fn get_border_index(&self, border: &Border) -> Option<i32> {
        for (border_index, item) in self.borders.iter().enumerate() {
            if item == border {
                return Some(border_index as i32);
            }
        }
        None
    }
    fn get_num_fmt_index(&self, format_code: &str) -> Option<i32> {
        if let Some(index) = get_default_num_fmt_id(format_code) {
            return Some(index);
        }
        for item in self.num_fmts.iter() {
            if item.format_code == format_code {
                return Some(item.num_fmt_id);
            }
        }
        None
    }

    // Returns `(num_fmt_id, font_id, fill_id, border_id)` for the style,
    // adding any missing components to the pools.
    fn get_or_create_component_ids(&mut self, style: &Style) -> (i32, i32, i32, i32) {
        let font = &style.font;
        let font_id = if let Some(index) = self.get_font_index(font) {
            index
        } else {
            self.fonts.push(font.clone());
            self.fonts.len() as i32 - 1
        };
        let fill = &style.fill;
        let fill_id = if let Some(index) = self.get_fill_index(fill) {
            index
        } else {
            self.fills.push(fill.clone());
            self.fills.len() as i32 - 1
        };
        let border = &style.border;
        let border_id = if let Some(index) = self.get_border_index(border) {
            index
        } else {
            self.borders.push(border.clone());
            self.borders.len() as i32 - 1
        };
        let num_fmt = &style.num_fmt;
        let num_fmt_id;
        if let Some(index) = self.get_num_fmt_index(num_fmt) {
            num_fmt_id = index;
        } else {
            num_fmt_id = get_new_num_fmt_index(&self.num_fmts);
            self.num_fmts.push(NumFmt {
                format_code: num_fmt.to_string(),
                num_fmt_id,
            });
        }
        (num_fmt_id, font_id, fill_id, border_id)
    }

    // Creates the base record of a named style: a new entry in `cell_style_xfs`
    // together with its "plain representative" in `cell_xfs` (the xf cells get
    // when the style is applied to them). Returns the new `xf_id`.
    fn create_base_style(&mut self, style: &Style, includes: StyleIncludes) -> i32 {
        let (num_fmt_id, font_id, fill_id, border_id) = self.get_or_create_component_ids(style);
        // The apply* flags on a cellStyleXfs record mark which formatting
        // categories the style includes.
        self.cell_style_xfs.push(CellStyleXfs {
            num_fmt_id,
            font_id,
            fill_id,
            border_id,
            apply_number_format: includes.number_format,
            apply_font: includes.font,
            apply_fill: includes.fill,
            apply_border: includes.border,
            apply_alignment: includes.alignment,
            apply_protection: includes.protection,
        });
        let xf_id = self.cell_style_xfs.len() as i32 - 1;
        self.cell_xfs.push(CellXfs {
            xf_id,
            num_fmt_id,
            font_id,
            fill_id,
            border_id,
            apply_number_format: false,
            apply_border: false,
            apply_alignment: false,
            apply_protection: false,
            apply_font: false,
            apply_fill: false,
            // A quote prefix marks a cell's own apostrophe-escaped content;
            // it is not a named-style category in Excel and is normalized out.
            quote_prefix: false,
            alignment: style.alignment.clone(),
        });
        xf_id
    }

    // Returns the index in `cell_xfs` for `style` based on `base_index`.
    // An existing identical xf is reused, otherwise one is created.
    pub(crate) fn get_or_create_style_index_based_on(
        &mut self,
        base_index: i32,
        style: &Style,
    ) -> Result<i32, String> {
        let xf_id = self
            .cell_xfs
            .get(base_index as usize)
            .ok_or("Invalid index provided".to_string())?
            .xf_id;
        Ok(self.get_or_create_style_index_with_xf_id(xf_id, style))
    }

    // Returns the name of the named style the format at `index` is based on.
    // A format based on a deleted named style counts as based on the default one.
    pub(crate) fn get_named_style_of_index(&self, index: i32) -> Result<String, String> {
        let xf_id = self
            .cell_xfs
            .get(index as usize)
            .ok_or("Invalid index provided".to_string())?
            .xf_id;
        let name_of = |xf_id: i32| self.cell_styles.iter().find(|cs| cs.xf_id == xf_id);
        Ok(name_of(xf_id)
            .or_else(|| name_of(0))
            .map(|cs| cs.name.clone())
            .unwrap_or_default())
    }

    // Returns the index in `cell_xfs` of the format that looks like the one at
    // `index` and is based on the named style `style_name`.
    // An unknown name stands for the default named style.
    pub(crate) fn get_or_create_style_index_with_named_style(
        &mut self,
        index: i32,
        style_name: &str,
    ) -> Result<i32, String> {
        let style = self.get_style(index)?;
        let xf_id = self.get_xf_id_by_name(style_name).unwrap_or(0);
        Ok(self.get_or_create_style_index_with_xf_id(xf_id, &style))
    }

    // Returns the index in `cell_xfs` for `style` based on the named style
    // with the given `xf_id`.
    // A category (number format, font, fill, border, alignment) is the format's
    // own (`apply_* = true`) if the named style does not include it or if it
    // differs from the named style's; otherwise it follows the named style.
    // An existing identical xf is reused, otherwise one is created.
    fn get_or_create_style_index_with_xf_id(&mut self, xf_id: i32, style: &Style) -> i32 {
        let record = self
            .cell_style_xfs
            .get(xf_id as usize)
            .cloned()
            .unwrap_or_default();
        let (num_fmt_id, font_id, fill_id, border_id) = self.get_or_create_component_ids(style);

        let differs_num_fmt = get_num_fmt(record.num_fmt_id, &self.num_fmts) != style.num_fmt;
        let differs_font = self.fonts.get(record.font_id as usize) != Some(&style.font);
        let differs_fill = self.fills.get(record.fill_id as usize) != Some(&style.fill);
        let differs_border = self.borders.get(record.border_id as usize) != Some(&style.border);
        let differs_alignment = self.get_base_style_alignment(xf_id, &record) != style.alignment;

        let new_xf = CellXfs {
            xf_id,
            num_fmt_id,
            font_id,
            fill_id,
            border_id,
            apply_number_format: !record.apply_number_format || differs_num_fmt,
            apply_font: !record.apply_font || differs_font,
            apply_fill: !record.apply_fill || differs_fill,
            apply_border: !record.apply_border || differs_border,
            apply_alignment: !record.apply_alignment || differs_alignment,
            apply_protection: !record.apply_protection,
            quote_prefix: style.quote_prefix,
            alignment: style.alignment.clone(),
        };
        self.get_or_create_cell_xf(new_xf)
    }

    // The alignment of a named style lives on its "plain representative": the
    // xf based on it that has the style's own components and no overrides.
    fn get_base_style_alignment(&self, xf_id: i32, record: &CellStyleXfs) -> Option<Alignment> {
        self.cell_xfs
            .iter()
            .find(|xf| {
                xf.xf_id == xf_id
                    && !Self::cell_xf_has_overrides(xf)
                    && xf.num_fmt_id == record.num_fmt_id
                    && xf.font_id == record.font_id
                    && xf.fill_id == record.fill_id
                    && xf.border_id == record.border_id
            })
            .and_then(|xf| xf.alignment.clone())
    }

    fn get_or_create_cell_xf(&mut self, cell_xf: CellXfs) -> i32 {
        if let Some(index) = self.cell_xfs.iter().position(|xf| xf == &cell_xf) {
            return index as i32;
        }
        self.cell_xfs.push(cell_xf);
        self.cell_xfs.len() as i32 - 1
    }

    /// Adds a named cell style pointing to an existing `cell_style_xfs` record.
    /// Fails if the named style already exists or if `xf_id` is not a valid index.
    pub(crate) fn add_named_cell_style(
        &mut self,
        style_name: &str,
        xf_id: i32,
    ) -> Result<(), String> {
        if self.get_xf_id_by_name(style_name).is_ok() {
            return Err("A style with that name already exists".to_string());
        }
        if xf_id < 0 || xf_id as usize >= self.cell_style_xfs.len() {
            return Err("There is no cell style xf with that index".to_string());
        }
        let cell_style = CellStyles {
            name: style_name.to_string(),
            xf_id,
            builtin_id: None,
        };
        self.cell_styles.push(cell_style);
        Ok(())
    }

    // Returns the `xf_id` (index into `cell_style_xfs`) of the named style or fails.
    // NB: this method is case sensitive
    pub(crate) fn get_xf_id_by_name(&self, style_name: &str) -> Result<i32, String> {
        for cell_style in &self.cell_styles {
            if cell_style.name == style_name {
                return Ok(cell_style.xf_id);
            }
        }
        Err(format!("Style '{style_name}' not found"))
    }

    // Returns the index in `cell_xfs` of the "plain representative" of the named
    // style: an xf parented to the style's `xf_id` carrying no local overrides.
    // This is the index cells get when the style is applied to them.
    // NB: this method is case sensitive
    pub fn get_style_index_by_name(&self, style_name: &str) -> Result<i32, String> {
        let xf_id = self.get_xf_id_by_name(style_name)?;
        for (index, cell_xf) in self.cell_xfs.iter().enumerate() {
            if cell_xf.xf_id == xf_id && !Self::cell_xf_has_overrides(cell_xf) {
                return Ok(index as i32);
            }
        }
        Err(format!("Style '{style_name}' has no plain cell xf"))
    }

    fn cell_xf_has_overrides(cell_xf: &CellXfs) -> bool {
        cell_xf.apply_number_format
            || cell_xf.apply_font
            || cell_xf.apply_fill
            || cell_xf.apply_border
            || cell_xf.apply_alignment
            || cell_xf.apply_protection
            // A quote prefix is a cell's own apostrophe-escaped state, never
            // part of a named style, so such an xf is not a plain representative.
            || cell_xf.quote_prefix
    }

    // Same as `get_style_index_by_name` but creates the plain representative if
    // the workbook lacks one (e.g. an imported named style applied to no cell).
    pub(crate) fn get_or_create_style_index_by_name(
        &mut self,
        style_name: &str,
    ) -> Result<i32, String> {
        if let Ok(index) = self.get_style_index_by_name(style_name) {
            return Ok(index);
        }
        let xf_id = self.get_xf_id_by_name(style_name)?;
        let style_xf = self
            .cell_style_xfs
            .get(xf_id as usize)
            .ok_or_else(|| format!("Style '{style_name}' points to an invalid xf id"))?;
        self.cell_xfs.push(CellXfs {
            xf_id,
            num_fmt_id: style_xf.num_fmt_id,
            font_id: style_xf.font_id,
            fill_id: style_xf.fill_id,
            border_id: style_xf.border_id,
            apply_number_format: false,
            apply_border: false,
            apply_alignment: false,
            apply_protection: false,
            apply_font: false,
            apply_fill: false,
            quote_prefix: false,
            alignment: None,
        });
        Ok(self.cell_xfs.len() as i32 - 1)
    }

    // Returns the index in `cell_xfs` that results from applying the named
    // style on top of the format at `current_index` (Excel semantics):
    // * categories the style includes take the style's components and stay
    //   inherited (`apply_* = false`);
    // * the rest keep the current format's components, marked as the cell's
    //   own (`apply_* = true`);
    // * the current quote prefix is always kept — it belongs to the cell's
    //   content, not to the style.
    // An existing identical xf is reused, otherwise one is created.
    pub(crate) fn get_style_index_for_applied_style(
        &mut self,
        style_name: &str,
        current_index: i32,
    ) -> Result<i32, String> {
        let xf_id = self.get_xf_id_by_name(style_name)?;
        let record = self
            .cell_style_xfs
            .get(xf_id as usize)
            .ok_or_else(|| format!("Style '{style_name}' points to an invalid xf id"))?
            .clone();
        let current = self
            .cell_xfs
            .get(current_index as usize)
            .ok_or("Invalid index provided".to_string())?
            .clone();
        // The style's alignment lives on its plain representative.
        let style_alignment = self
            .get_style_index_by_name(style_name)
            .ok()
            .and_then(|index| self.cell_xfs[index as usize].alignment.clone());

        let new_xf = CellXfs {
            xf_id,
            num_fmt_id: if record.apply_number_format {
                record.num_fmt_id
            } else {
                current.num_fmt_id
            },
            font_id: if record.apply_font {
                record.font_id
            } else {
                current.font_id
            },
            fill_id: if record.apply_fill {
                record.fill_id
            } else {
                current.fill_id
            },
            border_id: if record.apply_border {
                record.border_id
            } else {
                current.border_id
            },
            alignment: if record.apply_alignment {
                style_alignment
            } else {
                current.alignment.clone()
            },
            apply_number_format: !record.apply_number_format,
            apply_font: !record.apply_font,
            apply_fill: !record.apply_fill,
            apply_border: !record.apply_border,
            apply_alignment: !record.apply_alignment,
            apply_protection: !record.apply_protection,
            quote_prefix: current.quote_prefix,
        };
        Ok(self.get_or_create_cell_xf(new_xf))
    }

    /// Returns which formatting categories the named style includes
    /// (the `apply*` flags of its `cellStyleXfs` record).
    pub fn get_style_includes(&self, style_name: &str) -> Result<StyleIncludes, String> {
        let xf_id = self.get_xf_id_by_name(style_name)?;
        let record = self
            .cell_style_xfs
            .get(xf_id as usize)
            .ok_or_else(|| format!("Style '{style_name}' points to an invalid xf id"))?;
        Ok(StyleIncludes {
            number_format: record.apply_number_format,
            font: record.apply_font,
            fill: record.apply_fill,
            border: record.apply_border,
            alignment: record.apply_alignment,
            protection: record.apply_protection,
        })
    }

    // Returns the `Style` of a named style. Reads the plain representative in
    // `cell_xfs` when there is one (it also carries alignment); otherwise the
    // style is reconstructed from its `cell_style_xfs` record.
    pub(crate) fn get_style_by_name(&self, style_name: &str) -> Result<Style, String> {
        if let Ok(index) = self.get_style_index_by_name(style_name) {
            return self.get_style(index);
        }
        let xf_id = self.get_xf_id_by_name(style_name)?;
        let style_xf = self
            .cell_style_xfs
            .get(xf_id as usize)
            .ok_or_else(|| format!("Style '{style_name}' points to an invalid xf id"))?;
        Ok(Style {
            alignment: None,
            num_fmt: get_num_fmt(style_xf.num_fmt_id, &self.num_fmts),
            fill: self.fills[style_xf.fill_id as usize].clone(),
            font: self.fonts[style_xf.font_id as usize].clone(),
            border: self.borders[style_xf.border_id as usize].clone(),
            quote_prefix: false,
        })
    }

    /// Creates a named style. `includes` selects which formatting categories
    /// the style carries (Excel's "Style Includes" checkboxes); use
    /// `StyleIncludes::default()` for a full style. `style.quote_prefix` is
    /// ignored: a quote prefix belongs to a cell's content, not to a named style.
    pub fn create_named_style(
        &mut self,
        style_name: &str,
        style: &Style,
        includes: StyleIncludes,
    ) -> Result<(), String> {
        if self.get_xf_id_by_name(style_name).is_ok() {
            return Err("A style with that name already exists".to_string());
        }
        let xf_id = self.create_base_style(style, includes);
        self.add_named_cell_style(style_name, xf_id)
    }

    /// Returns the names of all named styles
    pub fn get_named_style_list(&self) -> Vec<String> {
        self.cell_styles.iter().map(|cs| cs.name.clone()).collect()
    }

    /// Returns true if the named style is built-in and cannot be deleted or modified.
    /// A style called "Normal" is always protected, even if a file does not give its built-in id.
    pub fn is_builtin_style(&self, style_name: &str) -> bool {
        self.cell_styles.iter().any(|cs| {
            cs.name == style_name
                && (cs.builtin_id.is_some() || cs.name.eq_ignore_ascii_case("Normal"))
        })
    }

    /// Removes a named style entry. Does not remove the underlying cell_xfs entry.
    /// Fails if the style does not exist or is a built-in.
    pub(crate) fn delete_named_style_entry(&mut self, style_name: &str) -> Result<(), String> {
        let pos = self
            .cell_styles
            .iter()
            .position(|cs| cs.name == style_name)
            .ok_or_else(|| format!("Style '{style_name}' not found"))?;
        self.cell_styles.remove(pos);
        Ok(())
    }

    /// Renames an existing named style entry. Its `xf_id` never changes.
    /// Fails if the style does not exist.
    pub(crate) fn rename_named_style_entry(
        &mut self,
        style_name: &str,
        new_name: &str,
    ) -> Result<(), String> {
        let cs = self
            .cell_styles
            .iter_mut()
            .find(|cs| cs.name == style_name)
            .ok_or_else(|| format!("Style '{style_name}' not found"))?;
        cs.name = new_name.to_string();
        Ok(())
    }

    // Returns the style index of the style with `quote_prefix=true`
    // If there is no such style it creates it
    // TODO: It needs to be mutable, the name could reflect that
    pub(crate) fn get_style_with_quote_prefix(&mut self, index: i32) -> Result<i32, String> {
        let mut style = self.get_style(index)?;
        style.quote_prefix = true;
        self.get_or_create_style_index_based_on(index, &style)
    }

    // Returns the index of the style with the provided format.
    // If there is no style with that format, it creates a new one based on the style with the provided index.
    // TODO: It needs to be mutable, the name could reflect that
    pub(crate) fn get_style_with_format(
        &mut self,
        index: i32,
        num_fmt: &str,
    ) -> Result<i32, String> {
        let mut style = self.get_style(index)?;
        style.num_fmt = num_fmt.to_string();
        self.get_or_create_style_index_based_on(index, &style)
    }

    // Returns the style index of the style with `quote_prefix=false`
    // If there is no such style it creates it
    // TODO: It needs to be mutable, the name could reflect that
    pub(crate) fn get_style_without_quote_prefix(&mut self, index: i32) -> Result<i32, String> {
        let mut style = self.get_style(index)?;
        style.quote_prefix = false;
        self.get_or_create_style_index_based_on(index, &style)
    }

    pub(crate) fn style_is_quote_prefix(&self, index: i32) -> bool {
        let cell_xf = &self.cell_xfs[index as usize];
        cell_xf.quote_prefix
    }

    pub(crate) fn get_style(&self, index: i32) -> Result<Style, String> {
        let cell_xf = &self
            .cell_xfs
            .get(index as usize)
            .ok_or("Invalid index provided".to_string())?;
        let border_id = cell_xf.border_id as usize;
        let fill_id = cell_xf.fill_id as usize;
        let font_id = cell_xf.font_id as usize;
        let num_fmt_id = cell_xf.num_fmt_id;
        let quote_prefix = cell_xf.quote_prefix;
        let alignment = cell_xf.alignment.clone();

        Ok(Style {
            alignment,
            num_fmt: get_num_fmt(num_fmt_id, &self.num_fmts),
            fill: self.fills[fill_id].clone(),
            font: self.fonts[font_id].clone(),
            border: self.borders[border_id].clone(),
            quote_prefix,
        })
    }
}

// TODO: Try to find a better spot for styles setters
impl<'a> Model<'a> {
    pub fn set_cell_style(
        &mut self,
        sheet: u32,
        row: i32,
        column: i32,
        style: &Style,
    ) -> Result<(), String> {
        // The cell stays based on the named style it had
        let base_index = self.workbook.worksheet(sheet)?.get_style(row, column);
        let style_index = self
            .workbook
            .styles
            .get_or_create_style_index_based_on(base_index, style)?;
        self.workbook
            .worksheet_mut(sheet)?
            .set_cell_style(row, column, style_index)
    }

    /// Returns the name of the named style the cell is based on
    pub fn get_cell_named_style(
        &self,
        sheet: u32,
        row: i32,
        column: i32,
    ) -> Result<String, String> {
        let index = self.workbook.worksheet(sheet)?.get_style(row, column);
        self.workbook.styles.get_named_style_of_index(index)
    }

    /// Bases the cell on the named style "style_name". The cell keeps the
    /// formatting it has: what differs from the named style is its own.
    /// See also [Model::set_cell_style_by_name], that takes the formatting
    /// of the named style.
    pub fn set_cell_named_style(
        &mut self,
        sheet: u32,
        row: i32,
        column: i32,
        style_name: &str,
    ) -> Result<(), String> {
        if self.get_cell_named_style(sheet, row, column)? == style_name {
            return Ok(());
        }
        let index = self.workbook.worksheet(sheet)?.get_style(row, column);
        let style_index = self
            .workbook
            .styles
            .get_or_create_style_index_with_named_style(index, style_name)?;
        self.workbook
            .worksheet_mut(sheet)?
            .set_cell_style(row, column, style_index)
    }

    /// Returns the name of the named style the column is based on
    pub fn get_column_named_style(&self, sheet: u32, column: i32) -> Result<String, String> {
        let index = self.get_column_style_index(sheet, column)?;
        self.workbook.styles.get_named_style_of_index(index)
    }

    /// Bases the column on the named style "style_name". The column keeps
    /// the formatting it has, see [Model::set_cell_named_style].
    pub fn set_column_named_style(
        &mut self,
        sheet: u32,
        column: i32,
        style_name: &str,
    ) -> Result<(), String> {
        if self.get_column_named_style(sheet, column)? == style_name {
            return Ok(());
        }
        let index = self.get_column_style_index(sheet, column)?;
        let style_index = self
            .workbook
            .styles
            .get_or_create_style_index_with_named_style(index, style_name)?;
        self.workbook
            .worksheet_mut(sheet)?
            .set_column_style(column, style_index)
    }

    /// Returns the name of the named style the row is based on
    pub fn get_row_named_style(&self, sheet: u32, row: i32) -> Result<String, String> {
        let index = self.get_row_style_index(sheet, row)?;
        self.workbook.styles.get_named_style_of_index(index)
    }

    /// Bases the row on the named style "style_name". The row keeps the
    /// formatting it has, see [Model::set_cell_named_style].
    pub fn set_row_named_style(
        &mut self,
        sheet: u32,
        row: i32,
        style_name: &str,
    ) -> Result<(), String> {
        if self.get_row_named_style(sheet, row)? == style_name {
            return Ok(());
        }
        let index = self.get_row_style_index(sheet, row)?;
        let style_index = self
            .workbook
            .styles
            .get_or_create_style_index_with_named_style(index, style_name)?;
        self.workbook
            .worksheet_mut(sheet)?
            .set_row_style(row, style_index)
    }

    // The index of the style of the column, the default one if it has none
    pub(crate) fn get_column_style_index(&self, sheet: u32, column: i32) -> Result<i32, String> {
        Ok(self
            .workbook
            .worksheet(sheet)?
            .get_column_style(column)?
            .unwrap_or(0))
    }

    // The index of the style of the row, the default one if it has none
    pub(crate) fn get_row_style_index(&self, sheet: u32, row: i32) -> Result<i32, String> {
        Ok(self
            .workbook
            .worksheet(sheet)?
            .rows
            .iter()
            .find(|r| r.r == row)
            .map(|r| r.s)
            .unwrap_or(0))
    }

    pub fn copy_cell_style(
        &mut self,
        source_cell: (u32, i32, i32),
        destination_cell: (u32, i32, i32),
    ) -> Result<(), String> {
        let source_style_index = self
            .workbook
            .worksheet(source_cell.0)?
            .get_style(source_cell.1, source_cell.2);

        self.workbook
            .worksheet_mut(destination_cell.0)?
            .set_cell_style(destination_cell.1, destination_cell.2, source_style_index)
    }

    /// Applies the named style "style_name" to the cell. Only the categories
    /// the style includes are stamped; the rest of the cell's formatting is
    /// kept as local overrides.
    pub fn set_cell_style_by_name(
        &mut self,
        sheet: u32,
        row: i32,
        column: i32,
        style_name: &str,
    ) -> Result<(), String> {
        let current_index = self.workbook.worksheet(sheet)?.get_style(row, column);
        let style_index = self
            .workbook
            .styles
            .get_style_index_for_applied_style(style_name, current_index)?;
        self.workbook
            .worksheet_mut(sheet)?
            .set_cell_style(row, column, style_index)
    }

    pub fn set_sheet_style(&mut self, sheet: u32, style_name: &str) -> Result<(), String> {
        let style_index = self
            .workbook
            .styles
            .get_or_create_style_index_by_name(style_name)?;
        self.workbook.worksheet_mut(sheet)?.set_style(style_index)?;
        Ok(())
    }

    /// Applies the named style "style_name" to the row, see
    /// [Model::set_cell_style_by_name].
    pub fn set_sheet_row_style(
        &mut self,
        sheet: u32,
        row: i32,
        style_name: &str,
    ) -> Result<(), String> {
        let current_index = self.get_row_style_index(sheet, row)?;
        let style_index = self
            .workbook
            .styles
            .get_style_index_for_applied_style(style_name, current_index)?;
        self.workbook
            .worksheet_mut(sheet)?
            .set_row_style(row, style_index)?;
        Ok(())
    }

    /// Applies the named style "style_name" to the column, see
    /// [Model::set_cell_style_by_name].
    pub fn set_sheet_column_style(
        &mut self,
        sheet: u32,
        column: i32,
        style_name: &str,
    ) -> Result<(), String> {
        let current_index = self.get_column_style_index(sheet, column)?;
        let style_index = self
            .workbook
            .styles
            .get_style_index_for_applied_style(style_name, current_index)?;
        self.workbook
            .worksheet_mut(sheet)?
            .set_column_style(column, style_index)?;
        Ok(())
    }

    /// Returns the list of all named style names.
    pub fn get_named_style_list(&self) -> Vec<String> {
        self.workbook.styles.get_named_style_list()
    }

    /// Returns the `Style` associated with the named style.
    pub fn get_named_style(&self, name: &str) -> Result<Style, String> {
        self.workbook.styles.get_style_by_name(name)
    }

    /// Returns which formatting categories the named style includes.
    pub fn get_named_style_includes(&self, name: &str) -> Result<StyleIncludes, String> {
        self.workbook.styles.get_style_includes(name)
    }

    /// Creates a new named style. Fails if a style with that name already exists.
    pub fn create_named_style(
        &mut self,
        name: &str,
        style: &Style,
        includes: StyleIncludes,
    ) -> Result<(), String> {
        self.workbook
            .styles
            .create_named_style(name, style, includes)
    }

    /// Deletes a named style. Fails if the style does not exist or is built-in.
    /// Cells that used this style keep their formatting; only the name association is removed.
    pub fn delete_named_style(&mut self, name: &str) -> Result<(), String> {
        if self.workbook.styles.is_builtin_style(name) {
            return Err(format!("Cannot delete built-in style '{name}'"));
        }
        self.workbook.styles.delete_named_style_entry(name)
    }

    /// Updates the formatting and optionally the name of a named style.
    /// The style's `xf_id` never changes:
    /// * The style's `cell_style_xfs` record is rewritten in place.
    /// * The new components are propagated to every `cell_xfs` entry parented to
    ///   the style, except those a cell overrides locally (its `apply_*` flags).
    ///
    /// Cells keep their style index, so they pick up the new formatting without
    /// being touched. `style.quote_prefix` is ignored: a quote prefix belongs
    /// to a cell's content, not to a named style, and is never propagated.
    ///
    /// `includes` replaces the style's category set (the record's `apply*`
    /// flags). It governs exporting and future applications of the style;
    /// dependent cells keep their own `apply_*` ownership flags, so changing
    /// the includes never rewrites which components a cell owns.
    pub fn update_named_style(
        &mut self,
        name: &str,
        new_name: &str,
        style: &Style,
        includes: StyleIncludes,
    ) -> Result<(), String> {
        let styles = &mut self.workbook.styles;
        if styles.is_builtin_style(name) {
            return Err(format!("Cannot modify built-in style '{name}'"));
        }
        let xf_id = styles.get_xf_id_by_name(name)?;
        if name != new_name && styles.get_xf_id_by_name(new_name).is_ok() {
            return Err(format!("A style named '{new_name}' already exists"));
        }
        if xf_id < 0 || xf_id as usize >= styles.cell_style_xfs.len() {
            return Err(format!("Style '{name}' points to an invalid xf id"));
        }

        let (num_fmt_id, font_id, fill_id, border_id) = styles.get_or_create_component_ids(style);

        let record = &mut styles.cell_style_xfs[xf_id as usize];
        record.num_fmt_id = num_fmt_id;
        record.font_id = font_id;
        record.fill_id = fill_id;
        record.border_id = border_id;
        record.apply_number_format = includes.number_format;
        record.apply_font = includes.font;
        record.apply_fill = includes.fill;
        record.apply_border = includes.border;
        record.apply_alignment = includes.alignment;
        record.apply_protection = includes.protection;

        for cell_xf in styles.cell_xfs.iter_mut().filter(|xf| xf.xf_id == xf_id) {
            if !cell_xf.apply_number_format {
                cell_xf.num_fmt_id = num_fmt_id;
            }
            if !cell_xf.apply_font {
                cell_xf.font_id = font_id;
            }
            if !cell_xf.apply_fill {
                cell_xf.fill_id = fill_id;
            }
            if !cell_xf.apply_border {
                cell_xf.border_id = border_id;
            }
            if !cell_xf.apply_alignment {
                cell_xf.alignment = style.alignment.clone();
            }
        }

        if name != new_name {
            styles.rename_named_style_entry(name, new_name)?;
        }
        Ok(())
    }
}

impl Dxf {
    /// Applies this differential format on top of `base`, returning the merged style.
    /// Whether [Dxf::apply_to] changes the font color. A color equal to the
    /// default one (#000000) does not.
    pub fn sets_font_color(&self) -> bool {
        self.font
            .as_ref()
            .is_some_and(|font| font.color != Font::default().color)
    }

    /// Only fields present in the Dxf (i.e. `Some`) override the base.
    pub fn apply_to(&self, base: &Style) -> Style {
        let mut style = base.clone();

        if let Some(ref dxf_fill) = self.fill {
            style.fill = dxf_fill.clone();
        }

        if let Some(ref dxf_font) = self.font {
            if self.sets_font_color() {
                style.font.color = dxf_font.color.clone();
            }
            if let Some(b) = dxf_font.b {
                style.font.b = b;
            }
            if let Some(i) = dxf_font.i {
                style.font.i = i;
            }
            if let Some(u) = dxf_font.u {
                style.font.u = u;
            }
            if let Some(strike) = dxf_font.strike {
                style.font.strike = strike;
            }
        }

        if let Some(ref dxf_border) = self.border {
            style.border = dxf_border.clone();
        }

        if let Some(ref dxf_num_fmt) = self.num_fmt {
            style.num_fmt = dxf_num_fmt.format_code.clone();
        }

        if let Some(ref dxf_alignment) = self.alignment {
            style.alignment = Some(dxf_alignment.clone());
        }

        style
    }
}
