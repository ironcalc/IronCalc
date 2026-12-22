#![allow(clippy::unwrap_used)]

//! A workbook is composed of workbook-level properties and a collection of 1 or more sheets.
//! The workbook part and corresponding properties comprise data
//! used to set application and workbook-level operational state. The workbook also serves to bind all the sheets
//! and child elements into an organized single file. The workbook XML attributes and elements include information
//! about what application last saved the file, where and how the windows of the workbook were positioned, and
//! an enumeration of the worksheets in the workbook.
//! This is the XML for the smallest possible (blank) workbook:
//!
//! ```xml
//! <workbook>
//!   <sheets>
//!     <sheet name="Sheet1" sheetId="1" r:id="rId1"/>
//!   </sheets>
//! </workbook>
//! ```
//!
//! Note that this workbook has a single sheet, named Sheet1. An Id for the sheet is required, and a relationship Id
//! pointing to the location of the sheet definition is also required.
//!
//!
//!
//! The most important object of this part is a collection of all the sheets and all the defined names
//! of the workbook.
//!
//! It also may hold state properties like the selected tab

//! # bookViews
//!

use std::collections::HashMap;

use ironcalc_base::expressions::parser::{new_parser_english, stringify::to_excel_string};
use ironcalc_base::expressions::types::CellReferenceRC;
use ironcalc_base::expressions::utils::{number_to_column, parse_reference_a1, quote_name};
use ironcalc_base::types::{DateSystem, SheetState, Workbook};

use super::escape::escape_xml;
use super::xml_constants::XML_DECLARATION;

const FILTER_DATABASE: &str = "_xlnm._FilterDatabase";

/// Turns a range like "B4:L28" into "$B$4:$L$28"
fn absolute_range(range: &str) -> Option<String> {
    let (left, right) = range.split_once(':').unwrap_or((range, range));
    let left = parse_reference_a1(left)?;
    let right = parse_reference_a1(right)?;
    Some(format!(
        "${}${}:${}${}",
        number_to_column(left.column)?,
        left.row,
        number_to_column(right.column)?,
        right.row
    ))
}

pub(crate) fn get_workbook_xml(workbook: &Workbook, selected_sheet: u32) -> String {
    // sheets
    // <sheet name="Sheet1" sheetId="1" r:id="rId1"/>
    let mut sheets_str: Vec<String> = vec![];
    let mut sheet_id_to_sheet_index: HashMap<u32, u32> = HashMap::new();
    for (sheet_index, worksheet) in workbook.worksheets.iter().enumerate() {
        let name = &worksheet.name;
        let name = escape_xml(name);
        let sheet_id = worksheet.sheet_id;
        let state_str = match &worksheet.state {
            SheetState::Visible => "",
            SheetState::Hidden => " state=\"hidden\"",
            SheetState::VeryHidden => " state=\"veryHidden\"",
        };

        sheets_str.push(format!(
            "<sheet name=\"{name}\" sheetId=\"{sheet_id}\" r:id=\"rId{}\"{state_str}/>",
            sheet_index + 1
        ));
        sheet_id_to_sheet_index.insert(sheet_id, sheet_index as u32);
    }

    // defined names
    // <definedName localSheetId="4" name="answer">shared!$G$5</definedName>
    // <definedName name="numbers">Sheet1!$A$16:$A$18</definedName>
    // <definedName name="secret" hidden="1">Sheet1!$B$2</definedName>
    // <definedName name="rate" comment="Tax rate">Sheet1!$B$3</definedName>
    // Formulas are stored in IronCalc's internal English form (`LAMBDA(x,x+1)`);
    // Excel expects future-function and lambda-parameter prefixes
    // (`_xlfn.LAMBDA(_xlpm.x,_xlpm.x+1)`), so they are parsed and re-stringified.
    let worksheet_names: Vec<String> = workbook.worksheets.iter().map(|s| s.name.clone()).collect();
    let mut parser = new_parser_english(
        worksheet_names,
        workbook.get_defined_names_with_scope(),
        workbook.tables.clone(),
    );
    let parse_context = CellReferenceRC {
        sheet: workbook
            .worksheets
            .first()
            .map(|ws| ws.name.clone())
            .unwrap_or_else(|| "Sheet1".to_string()),
        row: 1,
        column: 1,
    };
    let mut defined_names_str: Vec<String> = vec![];
    // Excel keeps the range of the autofilter of a sheet in a hidden defined name
    // <definedName name="_xlnm._FilterDatabase" localSheetId="0" hidden="1">Sheet1!$A$1:$K$25</definedName>
    for (sheet_index, worksheet) in workbook.worksheets.iter().enumerate() {
        let range = worksheet
            .auto_filter
            .as_ref()
            .and_then(|auto_filter| absolute_range(&auto_filter.range));
        if let Some(range) = range {
            let formula =
                escape_xml(&format!("{}!{range}", quote_name(&worksheet.name))).to_string();
            defined_names_str.push(format!(
                "<definedName name=\"{FILTER_DATABASE}\" localSheetId=\"{sheet_index}\" hidden=\"1\">{formula}</definedName>"
            ));
        }
    }
    for defined_name in &workbook.defined_names {
        let name = &defined_name.name;
        if name == FILTER_DATABASE {
            continue;
        }
        let name = escape_xml(name);
        let local_sheet_id = if let Some(sheet_id) = defined_name.sheet_id {
            // In Excel the localSheetId is actually the index of the sheet.
            let excel_local_sheet_id = sheet_id_to_sheet_index.get(&sheet_id).unwrap();
            format!(" localSheetId=\"{excel_local_sheet_id}\"")
        } else {
            "".to_string()
        };
        // A formula that fails to parse stringifies back to itself unchanged.
        let formula_body = defined_name
            .formula
            .strip_prefix('=')
            .unwrap_or(&defined_name.formula);
        let node = parser.parse(formula_body, &parse_context);
        let formula = to_excel_string(&node, &parse_context);
        let formula = escape_xml(&formula);
        let hidden = if defined_name.hidden {
            " hidden=\"1\""
        } else {
            ""
        };
        let comment = if defined_name.comment.is_empty() {
            "".to_string()
        } else {
            format!(" comment=\"{}\"", escape_xml(&defined_name.comment))
        };
        defined_names_str.push(format!(
            "<definedName name=\"{name}\"{local_sheet_id}{hidden}{comment}>{formula}</definedName>"
        ))
    }
    // Named functions are defined names with a LAMBDA formula:
    // <definedName name="profit" comment="Margin">_xlfn.LAMBDA(_xlpm.r,_xlpm.c,(_xlpm.r-_xlpm.c)/_xlpm.r)</definedName>
    for function in &workbook.named_functions {
        // A function called like a built-in one has the `_xludf.` prefix, as
        // its calls have: <definedName name="_xludf.NOW">
        let name = function.english_name();
        let name = escape_xml(&name);
        let local_sheet_id = if let Some(sheet_id) = function.sheet_id {
            let excel_local_sheet_id = sheet_id_to_sheet_index.get(&sheet_id).unwrap();
            format!(" localSheetId=\"{excel_local_sheet_id}\"")
        } else {
            "".to_string()
        };
        let mut lambda_args: Vec<String> = function
            .parameters
            .iter()
            .map(|p| {
                if p.optional {
                    format!("[{}]", p.name)
                } else {
                    p.name.clone()
                }
            })
            .collect();
        lambda_args.push(function.formula.clone());
        let lambda = format!("LAMBDA({})", lambda_args.join(","));
        let node = parser.parse(&lambda, &parse_context);
        let formula = to_excel_string(&node, &parse_context);
        let formula = escape_xml(&formula);
        let comment = if function.description.is_empty() {
            "".to_string()
        } else {
            format!(" comment=\"{}\"", escape_xml(&function.description))
        };
        let hidden = if function.hidden { " hidden=\"1\"" } else { "" };
        defined_names_str.push(format!(
            "<definedName name=\"{name}\"{local_sheet_id}{hidden}{comment}>{formula}</definedName>"
        ))
    }

    let sheets = sheets_str.join("");
    let defined_names = defined_names_str.join("");
    // The 1904 date system is the only one the format can state. The IronCalc
    // and Excel 1900 systems share `date1904="0"` (the default) and are told
    // apart by the `IronCalcDateSystem` custom property (see doc_props.rs).
    let workbook_pr = match workbook.settings.date_system {
        DateSystem::Excel1904 => "<workbookPr date1904=\"1\"/>",
        DateSystem::IronCalc | DateSystem::Excel1900 => "",
    };
    format!("{XML_DECLARATION}\n\
    <workbook xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\">\
    {workbook_pr}\
    <bookViews>
    <workbookView activeTab=\"{selected_sheet}\"/>\
    </bookViews>
      <sheets>\
        {sheets}\
      </sheets>\
      <definedNames>\
        {defined_names}\
      </definedNames>\
      <calcPr fullCalcOnLoad=\"1\"/>\
    </workbook>")
}
