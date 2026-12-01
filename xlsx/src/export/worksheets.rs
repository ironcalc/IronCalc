#![allow(clippy::unwrap_used)]

//! # A note on shared formulas
//! Although both Excel and IronCalc uses shared formulas they are used in a slightly different way that cannot be mapped 1-1
//! In IronCalc _all_ formulas are shared and there is a list of shared formulas much like there is a list of shared strings.
//! In Excel the situation in more nuanced. A shared formula is shared amongst a rage of cells.
//! The top left cell would be the "mother" cell that would contain the shared formula:
//! ```xml
//! <c r="F4" t="str">
//!    <f t="shared" ref="F4:F8" si="42">A4+C4</f>
//!    <v>123</v>
//! </c>
//! ```
//! Cells in the range F4:F8 will then link to that formula like so:
//! ```xml
//! <c r="F6">
//!   <f t="shared" si="42"/>
//!   <v>1</v>
//! </c>
//! ```
//! Formula in F6 would then be 'A6+C6'
use std::collections::HashMap;

use itertools::Itertools;

use ironcalc_base::{
    expressions::{
        parser::{
            static_analysis::StaticResult,
            stringify::{to_excel_array_formula_string, to_excel_string},
            Node,
        },
        token::Error,
        types::CellReferenceRC,
        utils::number_to_column,
    },
    types::{ArrayKind, Cell, FormulaValue, Link, SpillValue, Worksheet},
};

use crate::export::conditional_formatting::get_conditional_formatting_xml;

use super::{
    escape::escape_xml, value_metadata::get_value_metadata_attribute,
    xml_constants::XML_DECLARATION,
};

fn get_range_str(row: i32, column: i32, width: i32, height: i32) -> Option<String> {
    let column1 = number_to_column(column)?;
    let column2 = number_to_column(column + width - 1)?;
    let row2 = row + height - 1;
    Some(format!("{}{}:{}{}", column1, row, column2, row2))
}

/// The value of an error in a `t="e"` cell.
/// Only the errors of the xlsx standard can be written there: with any other Excel offers
/// to repair the file and other readers (calamine) do not read the sheet at all.
/// Excel writes the errors older versions do not know (#SPILL!, #CALC!) as #VALUE!, with
/// the actual error in the value metadata (see `value_metadata.rs`), and so do we.
/// The errors only IronCalc has are also #VALUE!, but nothing says which one they were.
fn get_xlsx_error(ei: &Error) -> &'static str {
    match ei {
        Error::NULL => "#NULL!",
        Error::REF => "#REF!",
        Error::NAME => "#NAME?",
        Error::VALUE => "#VALUE!",
        Error::DIV => "#DIV/0!",
        Error::NA => "#N/A",
        Error::NUM => "#NUM!",
        Error::SPILL | Error::CALC | Error::ERROR | Error::NIMPL | Error::CIRC => "#VALUE!",
    }
}

/// The attributes (`t="e"` and `vm`) and the cached `<v>` of a formula that evaluates to an error.
/// Excel only knows the xlsx errors: a cached #CIRC!, #ERROR! or #N/IMPL makes it offer to
/// repair the file, so for those both are left out and Excel calculates the formula itself.
fn get_formula_error_parts(ei: &Error) -> (String, String) {
    match ei {
        Error::CIRC | Error::ERROR | Error::NIMPL => (String::new(), String::new()),
        _ => (
            format!(" t=\"e\"{}", get_value_metadata_attribute(ei)),
            format!("<v>{}</v>", get_xlsx_error(ei)),
        ),
    }
}

fn get_cell_style_attribute(s: i32) -> String {
    if s == 0 {
        "".to_string()
    } else {
        format!(" s=\"{s}\"")
    }
}

/// The links of the worksheet sorted by (row, column) so that both the
/// `<hyperlinks>` section and the sheet rels assign relationship ids in the
/// same, deterministic order.
fn get_sorted_links(worksheet: &Worksheet) -> Vec<((i32, i32), &Link)> {
    worksheet
        .links
        .iter()
        .map(|(k, v)| (*k, v))
        .sorted_by_key(|x| x.0)
        .collect()
}

/// An external link whose target is `scheme://host/path#location` is exported with the
/// fragment in the `location` attribute of the `<hyperlink>` element, matching what
/// Excel does. Returns (target, location).
fn split_external_target(target: &str) -> (&str, Option<&str>) {
    match target.split_once('#') {
        Some((t, location)) => (t, Some(location)),
        None => (target, None),
    }
}

/// The `<hyperlinks>` section of the worksheet or an empty string if there are none.
/// External links reference a relationship (`rId1`, `rId2`...) in the sheet rels part,
/// see [`get_worksheet_xml_rels`].
fn get_hyperlinks_section(worksheet: &Worksheet) -> String {
    let links = get_sorted_links(worksheet);
    if links.is_empty() {
        return "".to_string();
    }
    let mut hyperlinks_str: Vec<String> = vec![];
    let mut rel_id = 0;
    for ((row, column), link) in links {
        let column_name = match number_to_column(column) {
            Some(name) => name,
            None => continue,
        };
        let cell_name = format!("{column_name}{row}");
        match link {
            Link::External { target, tooltip } => {
                rel_id += 1;
                let location_attribute = match split_external_target(target).1 {
                    Some(location) => format!(" location=\"{}\"", escape_xml(location)),
                    None => "".to_string(),
                };
                let tooltip_attribute = get_tooltip_attribute(tooltip);
                hyperlinks_str.push(format!(
                    "<hyperlink ref=\"{cell_name}\" r:id=\"rId{rel_id}\"{location_attribute}{tooltip_attribute}/>"
                ));
            }
            Link::Internal { location, tooltip } => {
                let location = escape_xml(location);
                let tooltip_attribute = get_tooltip_attribute(tooltip);
                hyperlinks_str.push(format!(
                    "<hyperlink ref=\"{cell_name}\" location=\"{location}\"{tooltip_attribute}/>"
                ));
            }
        }
    }
    format!("<hyperlinks>{}</hyperlinks>", hyperlinks_str.join(""))
}

fn get_tooltip_attribute(tooltip: &Option<String>) -> String {
    match tooltip {
        Some(tooltip) => format!(" tooltip=\"{}\"", escape_xml(tooltip)),
        None => "".to_string(),
    }
}

/// The rels part of the worksheet (`xl/worksheets/_rels/sheetN.xml.rels`) holding one
/// relationship per external link, or `None` if the worksheet has no external links.
pub(crate) fn get_worksheet_xml_rels(worksheet: &Worksheet, sheet_id: usize) -> Option<String> {
    let mut relationships_str: Vec<String> = vec![];
    let mut rel_id = 0;
    for (_, link) in get_sorted_links(worksheet) {
        if let Link::External { target, .. } = link {
            rel_id += 1;
            let target = escape_xml(split_external_target(target).0);
            relationships_str.push(format!(
                "<Relationship Id=\"rId{rel_id}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink\" Target=\"{target}\" TargetMode=\"External\"/>"
            ));
        }
    }
    if let Some((comments_id, vml_id)) = get_comments_rel_ids(worksheet) {
        relationships_str.push(format!(
            "<Relationship Id=\"rId{comments_id}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/comments\" Target=\"../comments{sheet_id}.xml\"/>"
        ));
        relationships_str.push(format!(
            "<Relationship Id=\"rId{vml_id}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/vmlDrawing\" Target=\"../drawings/vmlDrawing{sheet_id}.vml\"/>"
        ));
    }
    if relationships_str.is_empty() {
        return None;
    }
    Some(format!(
        "{XML_DECLARATION}\n<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">{}</Relationships>",
        relationships_str.join("")
    ))
}

/// The relationship ids of the comments and of their VML drawing, numbered after
/// the external hyperlinks, or `None` if the worksheet has no comments.
fn get_comments_rel_ids(worksheet: &Worksheet) -> Option<(usize, usize)> {
    if worksheet.comments.is_empty() {
        return None;
    }
    let external_links = worksheet
        .links
        .values()
        .filter(|link| matches!(link, Link::External { .. }))
        .count();
    Some((external_links + 1, external_links + 2))
}

fn get_formula_attribute(
    sheet_name: String,
    row: i32,
    column: i32,
    parsed_formula: &Node,
) -> String {
    let cell_ref = CellReferenceRC {
        sheet: sheet_name,
        row,
        column,
    };
    let formula = &to_excel_string(parsed_formula, &cell_ref);
    escape_xml(formula).to_string()
}

/// The formula of an array, CSE or dynamic. It keeps every implicit
/// intersection: nothing puts them back when the formula is read again.
fn get_array_formula_attribute(
    sheet_name: String,
    row: i32,
    column: i32,
    parsed_formula: &Node,
) -> String {
    let cell_ref = CellReferenceRC {
        sheet: sheet_name,
        row,
        column,
    };
    let formula = &to_excel_array_formula_string(parsed_formula, &cell_ref);
    escape_xml(formula).to_string()
}

// IronCalc does not know the size of the window the file will be opened in.
// A selected cell further than this from the top left corner is scrolled into
// view (it becomes the top left cell) when exporting.
const SCROLL_TO_SELECTION_ROWS: i32 = 20;
const SCROLL_TO_SELECTION_COLUMNS: i32 = 8;

pub(crate) fn get_worksheet_xml(
    worksheet: &Worksheet,
    parsed_formulas: &[(std::sync::Arc<Node>, StaticResult)],
    dimension: &str,
    is_sheet_selected: bool,
    selected_cell: (i32, i32),
) -> String {
    let mut sheet_data_str: Vec<String> = vec![];
    let mut cols_str: Vec<String> = vec![];
    let mut merged_cells_str: Vec<String> = vec![];

    for col in &worksheet.cols {
        // <col min="4" max="4" width="12" customWidth="1"/>
        let min = col.min;
        let max = col.max;
        let width = col.width;
        let custom_width = i32::from(col.custom_width);
        let column_style = match col.style {
            Some(s) => format!(" style=\"{s}\""),
            None => "".to_string(),
        };
        let hidden = if col.hidden { " hidden=\"1\"" } else { "" };
        cols_str.push(format!(
            "<col min=\"{min}\" max=\"{max}\" width=\"{width}\" customWidth=\"{custom_width}\"{column_style}{hidden}/>"
        ));
    }

    // this is a bit of an overkill. A dictionary of the row styles by row_index
    let mut row_style_dict = HashMap::new();
    for row in &worksheet.rows {
        // {
        //     "height": 13,
        //     "r": 7,
        //     "custom_format": false,
        //     "custom_height": true,
        //     "s": 0
        //     "hidden": false,
        //   },
        row_style_dict.insert(row.r, row.clone());
    }

    // A row with no cells is still written when it has a height or is hidden.
    let mut row_indices = worksheet.sheet_data.rows();
    row_indices.extend(row_style_dict.keys());
    row_indices.sort_unstable();
    row_indices.dedup();
    for row_index in row_indices {
        let mut row_data_str: Vec<String> = vec![];
        for (column_index, cell) in worksheet.sheet_data.cells_in_row(row_index) {
            let column_name = number_to_column(column_index).unwrap();
            let cell_name = format!("{column_name}{row_index}");
            match &*cell {
                Cell::EmptyCell { s } => {
                    // they only hold the style
                    let style = get_cell_style_attribute(*s);
                    row_data_str.push(format!("<c r=\"{cell_name}\"{style}/>"));
                }
                Cell::BooleanCell { v, s }
                | Cell::SpillCell {
                    v: SpillValue::Boolean(v),
                    s,
                    ..
                } => {
                    // <c r="A8" t="b" s="1">
                    //     <v>1</v>
                    // </c>
                    let b = i32::from(*v);
                    let style = get_cell_style_attribute(*s);
                    row_data_str.push(format!(
                        "<c r=\"{cell_name}\" t=\"b\"{style}><v>{b}</v></c>"
                    ));
                }
                Cell::NumberCell { v, s }
                | Cell::SpillCell {
                    v: SpillValue::Number(v),
                    s,
                    ..
                } => {
                    // Normally the type number is left out. Example:
                    // <c r="C6" s="1">
                    //     <v>3</v>
                    // </c>
                    let style = get_cell_style_attribute(*s);
                    row_data_str.push(format!("<c r=\"{cell_name}\"{style}><v>{v}</v></c>"));
                }
                Cell::ErrorCell { ei, s } => {
                    let style = get_cell_style_attribute(*s);
                    let vm = get_value_metadata_attribute(ei);
                    let v = get_xlsx_error(ei);
                    row_data_str.push(format!(
                        "<c r=\"{cell_name}\" t=\"e\"{style}{vm}><v>{v}</v></c>"
                    ));
                }
                Cell::SpillCell {
                    v: SpillValue::Error(ei),
                    s,
                    ..
                } => {
                    // A spilled value is calculated again from its anchor formula
                    let style = get_cell_style_attribute(*s);
                    let (t, v) = get_formula_error_parts(ei);
                    row_data_str.push(format!("<c r=\"{cell_name}\"{t}{style}>{v}</c>"));
                }
                Cell::SharedString { si, s } => {
                    // Example:
                    // <c r="A1" s="1" t="s">
                    //    <v>5</v>
                    // </c>
                    // Cell on A1 contains a string (t="s") of style="1". The string is the 6th in the list of shared strings
                    let style = get_cell_style_attribute(*s);
                    row_data_str.push(format!(
                        "<c r=\"{cell_name}\" t=\"s\"{style}><v>{si}</v></c>"
                    ));
                }
                // A formula that was never evaluated (for instance typed while the
                // evaluation was paused) is written without a cached value.
                // Excel calculates it when it opens the file.
                Cell::CellFormula {
                    f,
                    v: FormulaValue::Unevaluated,
                    s,
                } => {
                    let formula = get_formula_attribute(
                        worksheet.get_name(),
                        row_index,
                        column_index,
                        &parsed_formulas[*f as usize].0,
                    );
                    let style = get_cell_style_attribute(*s);
                    row_data_str.push(format!("<c r=\"{cell_name}\"{style}><f>{formula}</f></c>"));
                }
                Cell::ArrayFormula {
                    f,
                    v: FormulaValue::Unevaluated,
                    s,
                    r,
                    kind,
                } => {
                    let node = match parsed_formulas.get(*f as usize) {
                        Some(node) => node,
                        None => continue,
                    };
                    let formula = get_array_formula_attribute(
                        worksheet.get_name(),
                        row_index,
                        column_index,
                        &node.0,
                    );
                    let style = get_cell_style_attribute(*s);
                    let range = match get_range_str(row_index, column_index, r.0, r.1) {
                        Some(range) => range,
                        None => continue,
                    };
                    let cm = if matches!(kind, ArrayKind::Dynamic) {
                        r#" cm="1""#
                    } else {
                        ""
                    };
                    row_data_str.push(format!(
                        r#"<c r="{cell_name}"{style}{cm}><f t="array" ref="{range}">{formula}</f></c>"#
                    ));
                }
                Cell::CellFormula {
                    f,
                    v: FormulaValue::Boolean(v),
                    s,
                } => {
                    // <c r="A4" t="b" s="3">
                    //   <f>ISTEXT(A5)</f>
                    //   <v>1</v>
                    // </c>
                    let style = get_cell_style_attribute(*s);
                    let formula = get_formula_attribute(
                        worksheet.get_name(),
                        row_index,
                        column_index,
                        &parsed_formulas[*f as usize].0,
                    );
                    let b = i32::from(*v);
                    row_data_str.push(format!(
                        "<c r=\"{cell_name}\" t=\"b\"{style}><f>{formula}</f><v>{b}</v></c>"
                    ));
                }
                Cell::CellFormula {
                    f,
                    v: FormulaValue::Number(v),
                    s,
                } => {
                    // Note again type is skipped
                    // <c r="C4" s="3">
                    //   <f>A5+C3</f>
                    //   <v>123</v>
                    // </c>
                    let formula = get_formula_attribute(
                        worksheet.get_name(),
                        row_index,
                        column_index,
                        &parsed_formulas[*f as usize].0,
                    );
                    let style = get_cell_style_attribute(*s);
                    row_data_str.push(format!(
                        "<c r=\"{cell_name}\"{style}><f>{formula}</f><v>{v}</v></c>"
                    ));
                }
                Cell::CellFormula {
                    f,
                    v: FormulaValue::Text(v),
                    s,
                } => {
                    // <c r="C6" t="str" s="5">
                    //   <f>CONCATENATE(A1, A2)</f>
                    //   <v>Hello world!</v>
                    // </c>
                    let formula = get_formula_attribute(
                        worksheet.get_name(),
                        row_index,
                        column_index,
                        &parsed_formulas[*f as usize].0,
                    );
                    let style = get_cell_style_attribute(*s);
                    let escaped_v = escape_xml(v);
                    row_data_str.push(format!(
                        "<c r=\"{cell_name}\" t=\"str\"{style}><f>{formula}</f><v>{escaped_v}</v></c>"
                    ));
                }
                Cell::CellFormula {
                    f,
                    v: FormulaValue::Error { ei, .. },
                    s,
                } => {
                    // <c r="C6" t="e" s="4">
                    //   <f>A1/A3<f/>
                    //   <v>#DIV/0!</v>
                    // </c>
                    let formula = get_formula_attribute(
                        worksheet.get_name(),
                        row_index,
                        column_index,
                        &parsed_formulas[*f as usize].0,
                    );
                    let style = get_cell_style_attribute(*s);
                    let (t, v) = get_formula_error_parts(ei);
                    row_data_str.push(format!(
                        "<c r=\"{cell_name}\"{t}{style}><f>{formula}</f>{v}</c>"
                    ));
                }
                Cell::SpillCell {
                    v: SpillValue::Text(v),
                    s,
                    ..
                } => {
                    // inline string
                    // <c r="C6" t="str" s="5">
                    //   <v>Hello world!</v>
                    // </c>
                    let style = get_cell_style_attribute(*s);
                    let escaped_v = escape_xml(v);
                    row_data_str.push(format!(
                        "<c r=\"{cell_name}\" t=\"str\"{style}><v>{escaped_v}</v></c>"
                    ));
                }
                // The difference between dynamic and array formulas is that dynamic formulas have cm="1"
                Cell::ArrayFormula {
                    f,
                    v: FormulaValue::Boolean(v),
                    s,
                    r,
                    kind,
                } => {
                    // Dynamic: <c r="D1" s="3" t="b" cm="1">
                    //            <f t="array" ref="D1:D5">A1:A5</f>
                    //            <v>TRUE</v>
                    //          </c>
                    // CSE:     <c r="D1" s="3" t="b">
                    //            <f t="array" ref="D1:D5">A1:A5</f>
                    //            <v>TRUE</v>
                    //          </c>
                    let node = match parsed_formulas.get(*f as usize) {
                        Some(node) => node,
                        None => continue,
                    };
                    let formula = get_array_formula_attribute(
                        worksheet.get_name(),
                        row_index,
                        column_index,
                        &node.0,
                    );
                    let style = get_cell_style_attribute(*s);
                    let range = match get_range_str(row_index, column_index, r.0, r.1) {
                        Some(range) => range,
                        None => continue,
                    };
                    let b = i32::from(*v);
                    let cm = if matches!(kind, ArrayKind::Dynamic) {
                        r#" cm="1""#
                    } else {
                        ""
                    };
                    row_data_str.push(format!(
                        r#"<c r="{cell_name}"{style} t="b"{cm}><f t="array" ref="{range}">{formula}</f><v>{b}</v></c>"#
                    ));
                }
                Cell::ArrayFormula {
                    f,
                    v: FormulaValue::Number(v),
                    s,
                    r,
                    kind,
                } => {
                    // Dynamic: <c r="D1" s="3" cm="1">
                    //            <f t="array" ref="D1:D5">A1:A5</f>
                    //            <v>123</v>
                    //          </c>
                    // CSE:     <c r="D1" s="3">
                    //            <f t="array" ref="D1:D5">A1:A5</f>
                    //            <v>123</v>
                    //          </c>
                    let node = match parsed_formulas.get(*f as usize) {
                        Some(node) => node,
                        None => continue,
                    };
                    let formula = get_array_formula_attribute(
                        worksheet.get_name(),
                        row_index,
                        column_index,
                        &node.0,
                    );
                    let style = get_cell_style_attribute(*s);
                    let range = match get_range_str(row_index, column_index, r.0, r.1) {
                        Some(range) => range,
                        None => continue,
                    };
                    let cm = if matches!(kind, ArrayKind::Dynamic) {
                        r#" cm="1""#
                    } else {
                        ""
                    };
                    row_data_str.push(format!(
                        r#"<c r="{cell_name}"{style}{cm}><f t="array" ref="{range}">{formula}</f><v>{v}</v></c>"#
                    ));
                }
                Cell::ArrayFormula {
                    f,
                    v: FormulaValue::Text(v),
                    s,
                    r,
                    kind,
                } => {
                    // Dynamic: <c r="D1" s="3" t="str" cm="1">
                    //            <f t="array" ref="D1:D5">A1:A5</f>
                    //            <v>Hello world!</v>
                    //          </c>
                    // CSE:     <c r="D1" s="3" t="str">
                    //            <f t="array" ref="D1:D5">A1:A5</f>
                    //            <v>Hello world!</v>
                    //          </c>
                    let node = match parsed_formulas.get(*f as usize) {
                        Some(node) => node,
                        None => continue,
                    };
                    let formula = get_array_formula_attribute(
                        worksheet.get_name(),
                        row_index,
                        column_index,
                        &node.0,
                    );
                    let style = get_cell_style_attribute(*s);
                    let range = match get_range_str(row_index, column_index, r.0, r.1) {
                        Some(range) => range,
                        None => continue,
                    };
                    let escaped_v = escape_xml(v);
                    let cm = if matches!(kind, ArrayKind::Dynamic) {
                        r#" cm="1""#
                    } else {
                        ""
                    };
                    row_data_str.push(format!(
                        r#"<c r="{cell_name}"{style} t="str"{cm}><f t="array" ref="{range}">{formula}</f><v>{escaped_v}</v></c>"#
                    ));
                }
                Cell::ArrayFormula {
                    f,
                    v: FormulaValue::Error { ei, .. },
                    s,
                    r,
                    kind,
                } => {
                    // Dynamic: <c r="D1" s="3" t="e" cm="1">
                    //            <f t="array" ref="D1:D5">A1:A5</f>
                    //            <v>#N/A!</v>
                    //          </c>
                    // CSE:     <c r="D1" s="3" t="e">
                    //            <f t="array" ref="D1:D5">A1:A5</f>
                    //            <v>#N/A!</v>
                    //          </c>
                    let node = match parsed_formulas.get(*f as usize) {
                        Some(node) => node,
                        None => continue,
                    };
                    let formula = get_array_formula_attribute(
                        worksheet.get_name(),
                        row_index,
                        column_index,
                        &node.0,
                    );
                    let style = get_cell_style_attribute(*s);
                    let range = match get_range_str(row_index, column_index, r.0, r.1) {
                        Some(range) => range,
                        None => continue,
                    };
                    let cm = if matches!(kind, ArrayKind::Dynamic) {
                        r#" cm="1""#
                    } else {
                        ""
                    };
                    let (t, v) = get_formula_error_parts(ei);
                    row_data_str.push(format!(
                        r#"<c r="{cell_name}"{style}{t}{cm}><f t="array" ref="{range}">{formula}</f>{v}</c>"#
                    ));
                }
            }
        }
        let row_style_str = match row_style_dict.get(&row_index) {
            Some(row_style) => {
                let hidden_str = if row_style.hidden {
                    r#" hidden="1""#
                } else {
                    ""
                };
                format!(
                    r#" s="{}" ht="{}" customHeight="{}" customFormat="{}"{}"#,
                    row_style.s,
                    row_style.height,
                    i32::from(row_style.custom_height),
                    i32::from(row_style.custom_format),
                    hidden_str,
                )
            }
            None => "".to_string(),
        };
        sheet_data_str.push(format!(
            "<row r=\"{row_index}\"{row_style_str}>{}</row>",
            row_data_str.join("")
        ))
    }
    let sheet_data = sheet_data_str.join("");

    for merged_cell in &worksheet.merged_cells {
        let first_column = number_to_column(merged_cell.column).unwrap_or("A".to_string());
        let last_column = number_to_column(merged_cell.last_column()).unwrap_or("A".to_string());
        merged_cells_str.push(format!(
            "<mergeCell ref=\"{first_column}{}:{last_column}{}\"/>",
            merged_cell.row,
            merged_cell.last_row()
        ))
    }
    let merged_cells_count = merged_cells_str.len();

    let cols = cols_str.join("");
    let cols = if cols.is_empty() {
        "".to_string()
    } else {
        format!("<cols>{cols}</cols>")
    };

    let tab_selected = if is_sheet_selected {
        " tabSelected=\"1\""
    } else {
        ""
    };

    let show_grid_lines = if !worksheet.show_grid_lines {
        " showGridLines=\"0\""
    } else {
        ""
    };

    // IronCalc does not keep track of the selection: it is A1 unless this is
    // the sheet the workbook focuses on when opened. The selection is a single
    // cell, or the whole merged cell if it is in one.
    let (selected_row, selected_column) = worksheet.merge_anchor(selected_cell.0, selected_cell.1);
    let selected_column_name = number_to_column(selected_column).unwrap_or("A".to_string());
    let active_cell = &format!("{selected_column_name}{selected_row}");
    let sqref = &match worksheet.merged_cell_containing(selected_row, selected_column) {
        Some(m) => format!(
            "{active_cell}:{}{}",
            number_to_column(m.last_column()).unwrap_or("A".to_string()),
            m.last_row()
        ),
        None => active_cell.to_string(),
    };

    let merge_cells_section = if merged_cells_count > 0 {
        format!(
            "<mergeCells count=\"{}\">{}</mergeCells>",
            merged_cells_count,
            merged_cells_str.join("")
        )
    } else {
        "".to_string()
    };

    let frozen_rows = worksheet.frozen_rows;
    let frozen_columns = worksheet.frozen_columns;

    // Where the sheet is scrolled to: the first row and column after the
    // frozen panes. If the selected cell is far from there we scroll to it,
    // otherwise it might not be visible when the file is opened.
    let scroll_row = if selected_row > frozen_rows + SCROLL_TO_SELECTION_ROWS {
        selected_row
    } else {
        frozen_rows + 1
    };
    let scroll_column = if selected_column > frozen_columns + SCROLL_TO_SELECTION_COLUMNS {
        selected_column
    } else {
        frozen_columns + 1
    };
    let scroll_column_name = number_to_column(scroll_column).unwrap_or("A".to_string());
    // The top left cell of the scrollable (bottom right) pane.
    let top_left_cell = format!("{scroll_column_name}{scroll_row}");

    // The `topLeftCell` of the sheet view is the top left cell of the top left
    // pane: it shares its rows with the top right pane and its columns with
    // the bottom left one.
    let (sheet_view_top_left_cell, pane) = if frozen_rows > 0 && frozen_columns > 0 {
        // There are both frozen rows and columns. There are four panes.
        // The first column is the first column after the last frozen column.
        let first_column = number_to_column(frozen_columns + 1).unwrap_or("A".to_string());
        // The meaning of the next two is irrelevant for IronCalc.
        let top_right_active_cell = format!("{first_column}1");
        let bottom_left_active_cell = format!("A{}", frozen_rows + 1);
        // The bottom right active cell is the "true" selected cell and it does not need to reside on this pane.
        ("A1".to_string(), format!(
            "<pane xSplit=\"{frozen_columns}\" ySplit=\"{frozen_rows}\" topLeftCell=\"{top_left_cell}\" activePane=\"bottomRight\" state=\"frozen\"/>\
             <selection pane=\"topRight\" activeCell=\"{top_right_active_cell}\" sqref=\"{top_right_active_cell}\"/>\
             <selection pane=\"bottomLeft\" activeCell=\"{bottom_left_active_cell}\" sqref=\"{bottom_left_active_cell}\"/>\
             <selection pane=\"bottomRight\" activeCell=\"{active_cell}\" sqref=\"{sqref}\"/>",
        ))
    } else if frozen_rows > 0 {
        // Only frozen rows
        (format!("{scroll_column_name}1"), format!(
            "<pane ySplit=\"{frozen_rows}\" topLeftCell=\"{top_left_cell}\" activePane=\"bottomLeft\" state=\"frozen\"/>\
            <selection pane=\"bottomLeft\" activeCell=\"{active_cell}\" sqref=\"{sqref}\"/>",
        ))
    } else if frozen_columns > 0 {
        (format!("A{scroll_row}"), format!(
            "<pane xSplit=\"{frozen_columns}\" topLeftCell=\"{top_left_cell}\" activePane=\"topRight\" state=\"frozen\"/>\
             <selection pane=\"topRight\" activeCell=\"{active_cell}\" sqref=\"{sqref}\"/>"
        ))
    } else {
        // No frozen rows or columns
        (
            top_left_cell,
            format!(r#"<selection activeCell="{active_cell}" sqref="{sqref}"/>"#),
        )
    };
    let sheet_view_top_left_cell = if sheet_view_top_left_cell == "A1" {
        "".to_string()
    } else {
        format!(" topLeftCell=\"{sheet_view_top_left_cell}\"")
    };

    let (cf_sections, cf_ext_lst) =
        get_conditional_formatting_xml(&worksheet.conditional_formatting);

    let hyperlinks_section = get_hyperlinks_section(worksheet);
    let legacy_drawing = match get_comments_rel_ids(worksheet) {
        Some((_, vml_id)) => format!("<legacyDrawing r:id=\"rId{vml_id}\"/>"),
        None => String::new(),
    };

    format!(
        "{XML_DECLARATION}\
<worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\">\
  <dimension ref=\"{dimension}\"/>\
  <sheetViews>\
    <sheetView workbookViewId=\"0\"{show_grid_lines}{tab_selected}{sheet_view_top_left_cell}>\
        {pane}\
    </sheetView>\
  </sheetViews>\
  {cols}\
  <sheetData>\
  {sheet_data}\
  </sheetData>\
  {merge_cells_section}\
  {cf_sections}\
  {hyperlinks_section}\
  {legacy_drawing}\
  {cf_ext_lst}\
</worksheet>"
    )
}
