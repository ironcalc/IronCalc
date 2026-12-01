#![allow(clippy::unwrap_used)]

mod _rels;
mod comments;
mod conditional_formatting;
pub(crate) mod doc_props;
mod dxfs_styles;
mod escape;
mod shared_strings;
mod styles;
mod styles_util;
mod theme;
mod value_metadata;
mod workbook;
mod workbook_xml_rels;
mod worksheets;
mod xml_constants;

use std::io::BufWriter;
use std::{
    fs,
    io::{Seek, Write},
};

use ironcalc_base::expressions::utils::number_to_column;
use ironcalc_base::types::{SheetState, Workbook};
use ironcalc_base::{get_milliseconds_since_epoch, Model};

use self::xml_constants::XML_DECLARATION;

use crate::error::XlsxError;

#[cfg(test)]
mod test;

fn get_content_types_xml(workbook: &Workbook, has_value_metadata: bool) -> String {
    // A list of all files in the zip
    let mut content = vec![
        r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">"#.to_string(),
        r#"<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>"#.to_string(),
        r#"<Default Extension="xml" ContentType="application/xml"/>"#.to_string(),
        r#"<Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/>"#.to_string(),
    ];
    if workbook.worksheets.iter().any(|w| !w.comments.is_empty()) {
        content.push(
            r#"<Default Extension="vml" ContentType="application/vnd.openxmlformats-officedocument.vmlDrawing"/>"#.to_string(),
        );
    }
    for (index, worksheet) in workbook.worksheets.iter().enumerate() {
        let sheet = format!(
            r#"<Override PartName="/xl/worksheets/sheet{}.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>"#,
            index + 1
        );
        content.push(sheet);
        if !worksheet.comments.is_empty() {
            content.push(format!(
                r#"<Override PartName="/xl/comments{}.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.comments+xml"/>"#,
                index + 1
            ));
        }
    }
    content.push(
        r#"<Override PartName="/xl/theme/theme1.xml" ContentType="application/vnd.openxmlformats-officedocument.theme+xml"/>"#.to_string(),
    );
    content.extend([
        r#"<Override PartName="/xl/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml"/>"#.to_string(),
        r#"<Override PartName="/xl/sharedStrings.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sharedStrings+xml"/>"#.to_string(),
        r#"<Override PartName="/xl/metadata.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheetMetadata+xml"/>"#.to_string(),
    ]);
    if has_value_metadata {
        for (file_name, _, content_type, _) in value_metadata::RICH_DATA_PARTS {
            content.push(format!(
                r#"<Override PartName="/xl/richData/{file_name}" ContentType="{content_type}"/>"#
            ));
        }
    }
    content.extend([
        r#"<Override PartName="/docProps/core.xml" ContentType="application/vnd.openxmlformats-package.core-properties+xml"/>"#.to_string(),
        r#"<Override PartName="/docProps/app.xml" ContentType="application/vnd.openxmlformats-officedocument.extended-properties+xml"/>"#.to_string(),
        r#"<Override PartName="/docProps/custom.xml" ContentType="application/vnd.openxmlformats-officedocument.custom-properties+xml"/>"#.to_string(),
        r#"</Types>"#.to_string(),
    ]);
    format!("{XML_DECLARATION}\n{}", content.join(""))
}

/// Exports a model to an xlsx file
pub fn save_to_xlsx(model: &Model, file_name: &str) -> Result<(), XlsxError> {
    let file_path = std::path::Path::new(&file_name);
    if file_path.exists() {
        return Err(XlsxError::IO(format!("file {file_name} already exists")));
    }
    let file = fs::File::create(file_path).unwrap();
    let writer = BufWriter::new(file);
    save_xlsx_to_writer(model, writer)?;

    Ok(())
}

pub fn save_xlsx_to_writer<W: Write + Seek>(model: &Model, writer: W) -> Result<W, XlsxError> {
    let workbook = &model.workbook;
    // IronCalc does not keep track of the selected sheet or cell. The workbook
    // opens on the "focus on open" cell if it is set (and its sheet is
    // visible), and on A1 of the first visible sheet otherwise.
    let focus_on_open = model.get_focus_on_open().filter(|(sheet, _, _)| {
        workbook
            .worksheets
            .get(*sheet as usize)
            .is_some_and(|ws| ws.state == SheetState::Visible)
    });
    let selected_sheet = match focus_on_open {
        Some((sheet, _, _)) => sheet,
        None => workbook
            .worksheets
            .iter()
            .position(|ws| ws.state == SheetState::Visible)
            .unwrap_or(0) as u32,
    };
    // The errors that are written as rich values need some more parts
    let has_value_metadata = value_metadata::has_value_metadata(workbook);
    let mut zip = zip::ZipWriter::new(writer);

    let options = zip::write::SimpleFileOptions::default();

    // root folder
    zip.start_file("[Content_Types].xml", options)?;
    zip.write_all(get_content_types_xml(workbook, has_value_metadata).as_bytes())?;

    zip.add_directory("docProps", options)?;
    zip.start_file("docProps/app.xml", options)?;
    zip.write_all(doc_props::get_app_xml(workbook).as_bytes())?;
    zip.start_file("docProps/core.xml", options)?;
    let milliseconds = get_milliseconds_since_epoch();
    zip.write_all(doc_props::get_core_xml(workbook, milliseconds)?.as_bytes())?;
    zip.start_file("docProps/custom.xml", options)?;
    zip.write_all(doc_props::get_custom_xml(workbook).as_bytes())?;

    // Package-relationship item
    zip.add_directory("_rels", options)?;
    zip.start_file("_rels/.rels", options)?;
    zip.write_all(_rels::get_dot_rels(workbook).as_bytes())?;

    zip.add_directory("xl", options)?;
    zip.start_file("xl/sharedStrings.xml", options)?;
    zip.write_all(shared_strings::get_shared_strings_xml(workbook).as_bytes())?;
    zip.start_file("xl/styles.xml", options)?;
    zip.write_all(styles::get_styles_xml(workbook).as_bytes())?;
    zip.start_file("xl/workbook.xml", options)?;
    zip.write_all(workbook::get_workbook_xml(workbook, selected_sheet).as_bytes())?;
    zip.start_file("xl/metadata.xml", options)?;
    let metadata_xml = if has_value_metadata {
        value_metadata::METADATA_XML
    } else {
        include_str!("metadata.xml")
    };
    zip.write_all(metadata_xml.as_bytes())?;
    if has_value_metadata {
        zip.add_directory("xl/richData", options)?;
        for (file_name, _, _, content) in value_metadata::RICH_DATA_PARTS {
            zip.start_file(format!("xl/richData/{file_name}"), options)?;
            zip.write_all(content.as_bytes())?;
        }
    }

    zip.add_directory("xl/theme", options)?;
    zip.start_file("xl/theme/theme1.xml", options)?;
    zip.write_all(theme::get_theme_xml(&workbook.theme).as_bytes())?;

    zip.add_directory("xl/_rels", options)?;
    zip.start_file("xl/_rels/workbook.xml.rels", options)?;
    zip.write_all(
        workbook_xml_rels::get_workbook_xml_rels(workbook, has_value_metadata).as_bytes(),
    )?;

    zip.add_directory("xl/worksheets", options)?;
    // sheet rels parts (one per sheet with external hyperlinks or comments)
    let mut has_worksheet_rels = false;
    let mut has_drawings = false;
    for (sheet_index, worksheet) in workbook.worksheets.iter().enumerate() {
        let id = sheet_index + 1;
        if let Some(comments_xml) = comments::get_comments_xml(worksheet) {
            zip.start_file(format!("xl/comments{id}.xml"), options)?;
            zip.write_all(comments_xml.as_bytes())?;
        }
        if let Some(vml_xml) = comments::get_vml_drawing_xml(worksheet, id) {
            if !has_drawings {
                zip.add_directory("xl/drawings", options)?;
                has_drawings = true;
            }
            zip.start_file(format!("xl/drawings/vmlDrawing{id}.vml"), options)?;
            zip.write_all(vml_xml.as_bytes())?;
        }
        if let Some(rels_xml) = worksheets::get_worksheet_xml_rels(worksheet, id) {
            if !has_worksheet_rels {
                zip.add_directory("xl/worksheets/_rels", options)?;
                has_worksheet_rels = true;
            }
            zip.start_file(
                format!("xl/worksheets/_rels/sheet{}.xml.rels", sheet_index + 1),
                options,
            )?;
            zip.write_all(rels_xml.as_bytes())?;
        }
    }
    for (sheet_index, worksheet) in workbook.worksheets.iter().enumerate() {
        let id = sheet_index + 1;
        zip.start_file(format!("xl/worksheets/sheet{id}.xml"), options)?;
        let dimension = model
            .workbook
            .worksheet(sheet_index as u32)
            .unwrap()
            .dimension();
        let column_min_str = number_to_column(dimension.min_column).unwrap();
        let column_max_str = number_to_column(dimension.max_column).unwrap();
        let min_row = dimension.min_row;
        let max_row = dimension.max_row;
        let sheet_dimension_str = &format!("{column_min_str}{min_row}:{column_max_str}{max_row}");
        let is_sheet_selected = selected_sheet as usize == sheet_index;
        let selected_cell = match focus_on_open {
            Some((sheet, row, column)) if sheet as usize == sheet_index => (row, column),
            _ => (1, 1),
        };
        zip.write_all(
            worksheets::get_worksheet_xml(
                worksheet,
                &model.parsed_formulas[sheet_index],
                sheet_dimension_str,
                is_sheet_selected,
                selected_cell,
            )
            .as_bytes(),
        )?;
    }

    let writer = zip.finish()?;
    Ok(writer)
}

/// Exports a model to an icalc file
pub fn save_to_icalc(model: &Model, file_name: &str) -> Result<(), XlsxError> {
    let file_path = std::path::Path::new(&file_name);
    if file_path.exists() {
        return Err(XlsxError::IO(format!("file {file_name} already exists")));
    }
    let s = bitcode::encode(&model.workbook);
    let mut file = fs::File::create(file_path)?;
    file.write_all(&s)?;

    Ok(())
}
