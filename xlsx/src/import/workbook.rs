use std::io::{BufReader, Read};

use super::xml::XmlNode;
use ironcalc_base::types::{DefinedName, SheetState};

use crate::error::XlsxError;

use super::{
    shared_strings::decode_xlsx_escapes,
    util::get_attribute,
    worksheets::{Sheet, WorkbookXML},
};

pub(super) fn load_workbook<R: Read + std::io::Seek>(
    archive: &mut zip::read::ZipArchive<R>,
) -> Result<WorkbookXML, XlsxError> {
    let file = archive.by_name("xl/workbook.xml")?;
    let doc = XmlNode::parse(BufReader::new(file))?;
    let mut defined_names = Vec::new();
    let mut sheets = Vec::new();
    // Date system. `date1904` is an xsd:boolean ("1"/"true" or "0"/"false") and
    // defaults to false (the 1900 date system)
    let date1904 = doc
        .descendants()
        .find(|n| n.has_tag_name("workbookPr"))
        .map(|n| matches!(n.attribute("date1904"), Some("1") | Some("true")))
        .unwrap_or(false);
    let full_calc_on_load = doc
        .descendants()
        .find(|n| n.has_tag_name("calcPr"))
        .is_some_and(|n| matches!(n.attribute("fullCalcOnLoad"), Some("1") | Some("true")));
    // Get the sheets
    let sheet_nodes: Vec<&XmlNode> = doc
        .descendants()
        .filter(|n| n.has_tag_name("sheet"))
        .collect();
    for sheet in sheet_nodes {
        let name = get_attribute(sheet, "name")?.to_string();
        let sheet_id = get_attribute(sheet, "sheetId")?.to_string();
        let sheet_id = sheet_id.parse::<u32>()?;
        let id = sheet
            .attribute_ns(
                "http://schemas.openxmlformats.org/officeDocument/2006/relationships",
                "id",
            )
            .ok_or_else(|| XlsxError::Xml("Missing \"r:id\" XML attribute".to_string()))?
            .to_string();
        let state = match sheet.attribute("state") {
            Some("visible") | None => SheetState::Visible,
            Some("hidden") => SheetState::Hidden,
            Some("veryHidden") => SheetState::VeryHidden,
            Some(state) => return Err(XlsxError::Xml(format!("Unknown sheet state: {state}"))),
        };
        sheets.push(Sheet {
            name,
            sheet_id,
            id,
            state,
        });
    }
    // Get the defined names
    let name_nodes: Vec<&XmlNode> = doc
        .descendants()
        .filter(|n| n.has_tag_name("definedName"))
        .collect();
    for node in name_nodes {
        let name = get_attribute(node, "name")?.to_string();
        // The range of the autofilter of a sheet, we read it from the sheet itself
        // and it is written again when exporting
        if name == "_xlnm._FilterDatabase" {
            continue;
        }
        let formula = node.text().unwrap_or("").to_string();
        // NOTE: In Excel the `localSheetId` is just the index of the worksheet and unrelated to the sheetId
        let sheet_id = match node.attribute("localSheetId") {
            Some(s) => {
                let index = s.parse::<usize>()?;
                Some(sheets[index].sheet_id)
            }
            None => None,
        };
        // `hidden` is an xsd:boolean: "1"/"true" or "0"/"false", default false
        let hidden = matches!(node.attribute("hidden"), Some("1") | Some("true"));
        let comment = decode_xlsx_escapes(node.attribute("comment").unwrap_or(""));
        defined_names.push(DefinedName {
            name,
            formula,
            sheet_id,
            hidden,
            comment,
        })
    }
    // read the relationships file
    Ok(WorkbookXML {
        worksheets: sheets,
        defined_names,
        date1904,
        full_calc_on_load,
    })
}
