mod auto_filter;
mod conditional_formatting;
mod iso_date;
mod metadata;
pub(crate) mod shared_strings;
mod sheet_data;
mod styles;
mod tables;
mod theme;
mod util;
mod value_metadata;
mod workbook;
mod worksheets;
mod xml;

use std::{
    collections::HashMap,
    fs,
    io::{BufReader, Cursor, Read},
};

use xml::XmlNode;

use ironcalc_base::{
    expressions::{
        parser::{new_parser_english, stringify::to_english_string},
        types::CellReferenceRC,
    },
    types::{DateSystem, Metadata, Workbook, WorkbookSettings},
    Model,
};

use crate::error::XlsxError;
use crate::export::doc_props::date_system_from_property_value;

use shared_strings::{read_shared_strings, SharedStringTable};

use metadata::{load_date_system_property, load_metadata};
use styles::load_styles;
use util::{get_attribute, resolve_target};
use value_metadata::load_value_metadata;
use workbook::load_workbook;
use worksheets::{load_sheets, Relationship};

fn load_relationships<R: Read + std::io::Seek>(
    archive: &mut zip::ZipArchive<R>,
) -> Result<HashMap<String, Relationship>, XlsxError> {
    let file = archive.by_name("xl/_rels/workbook.xml.rels")?;
    let doc = XmlNode::parse(BufReader::new(file))?;
    let nodes: Vec<&XmlNode> = doc
        .descendants()
        .filter(|n| n.has_tag_name("Relationship"))
        .collect();
    let mut rels = HashMap::new();
    for node in nodes {
        rels.insert(
            get_attribute(node, "Id")?.to_string(),
            Relationship {
                rel_type: get_attribute(node, "Type")?.to_string(),
                target: get_attribute(node, "Target")?.to_string(),
            },
        );
    }
    Ok(rels)
}

fn resolve_theme_path(rels: &HashMap<String, Relationship>) -> Option<String> {
    let theme = rels.values().find(|r| r.rel_type.ends_with("/theme"))?;
    Some(resolve_target("xl", &theme.target))
}

// FIXME: This is a bit of a HACK. We basically re-parse all the defined names assuming the context is `A1`
// and there is no tables or defined names.
fn reparse_formula_hack(formula: &str, worksheets: &[String]) -> Result<String, XlsxError> {
    let defined_names = Vec::new();
    let tables = HashMap::new();
    let mut parser = new_parser_english(worksheets.to_owned(), defined_names, tables);
    let cell_reference = CellReferenceRC {
        sheet: worksheets[0].clone(),
        column: 1,
        row: 1,
    };
    let t = parser.parse(formula, &cell_reference);

    Ok(to_english_string(&t, &cell_reference))
}

/// Picks the date system of an imported file.
///
/// * `workbookPr/@date1904` wins: the file stores every date serial in the
///   1904 system.
/// * Otherwise the `IronCalcDateSystem` custom property, written by IronCalc on
///   export, tells the 1900 and IronCalc systems apart.
/// * Otherwise files written by LibreOffice use its own system (serial 0 is
///   1899-12-30, no 29 February 1900), which is the IronCalc one. LibreOffice
///   writes `date1904="false"` for it. Files written by IronCalc before the
///   property existed used that system too.
/// * Anything else is assumed to be the Excel 1900 system.
fn date_system_for(date1904: bool, property: Option<&str>, application: &str) -> DateSystem {
    if date1904 {
        return DateSystem::Excel1904;
    }
    if let Some(system) = property.and_then(date_system_from_property_value) {
        return system;
    }
    if application.starts_with("LibreOffice") || application.starts_with("IronCalc") {
        DateSystem::IronCalc
    } else {
        DateSystem::Excel1900
    }
}

fn load_xlsx_from_reader<R: Read + std::io::Seek>(
    name: String,
    reader: R,
    locale: &str,
    tz: &str,
) -> Result<(Workbook, bool), XlsxError> {
    let mut archive = zip::ZipArchive::new(reader)?;

    let mut shared_strings = SharedStringTable::new(read_shared_strings(&mut archive)?);
    let mut workbook = load_workbook(&mut archive)?;
    let rels = load_relationships(&mut archive)?;
    let theme_path = resolve_theme_path(&rels);
    let theme = theme::load(&mut archive, theme_path.as_deref());
    let mut tables = HashMap::new();
    // Styles must be loaded before the worksheets: conditional-formatting rules
    // stored in x14 `extLst` extensions carry inline `<x14:dxf>` formats that we
    // append to `styles.dxfs`, referencing them back by index from the rule.
    let mut styles = load_styles(&mut archive, &theme)?;
    let value_metadata = load_value_metadata(&mut archive, &rels);
    // The cells of type `d` need the date system
    let metadata = match load_metadata(&mut archive) {
        Ok(metadata) => metadata,
        Err(_) => {
            // In case there is no metadata, add some
            Metadata {
                application: "Unknown application".to_string(),
                app_version: "".to_string(),
                creator: "".to_string(),
                last_modified_by: "".to_string(),
                created: "".to_string(),
                last_modified: "".to_string(),
            }
        }
    };
    let date_system_property = load_date_system_property(&mut archive);
    let date_system = date_system_for(
        workbook.date1904,
        date_system_property.as_deref(),
        &metadata.application,
    );
    let worksheets = load_sheets(
        &mut archive,
        &rels,
        &workbook,
        &mut tables,
        &mut shared_strings,
        &value_metadata,
        date_system,
        &theme,
        &mut styles.dxfs,
    )?;
    let mut worksheets = worksheets;
    for worksheet in &mut worksheets {
        auto_filter::set_date_conditions(worksheet, &styles);
    }
    // reparse formulas in defined names, since they may refer to sheets and tables that have been loaded
    let worksheet_names = worksheets
        .iter()
        .map(|s| s.name.clone())
        .collect::<Vec<_>>();
    for dn in &mut workbook.defined_names {
        dn.formula = reparse_formula_hack(&dn.formula, &worksheet_names)?;
    }
    let full_calc_on_load = workbook.full_calc_on_load;
    let mut workbook = Workbook {
        shared_strings: shared_strings.into_strings(),
        defined_names: workbook.defined_names,
        named_functions: vec![],
        worksheets,
        styles,
        name,
        settings: WorkbookSettings {
            tz: tz.to_string(),
            locale: locale.to_string(),
            // The selected tab and cell of the file are ignored on import
            focus_on_open: None,
            date_system,
        },
        metadata,
        tables,
        theme,
    };
    // Excel stores named functions as defined names with a LAMBDA formula
    workbook.lambda_defined_names_to_named_functions();
    Ok((workbook, full_calc_on_load))
}

// Imports a file from disk into an internal representation, with the values
// cached in the file, and whether it sets `fullCalcOnLoad`
pub(crate) fn load_from_excel(
    file_name: &str,
    locale: &str,
    tz: &str,
) -> Result<(Workbook, bool), XlsxError> {
    let file_path = std::path::Path::new(file_name);
    let file = fs::File::open(file_path)?;
    let reader = BufReader::new(file);
    let name = file_path
        .file_stem()
        .ok_or_else(|| XlsxError::IO("Could not extract workbook name".to_string()))?
        .to_string_lossy()
        .to_string();
    load_xlsx_from_reader(name, reader, locale, tz)
}

/// Builds the [Model], recalculating it if the file sets `fullCalcOnLoad`
fn to_model(
    (workbook, full_calc_on_load): (Workbook, bool),
    language: &str,
) -> Result<Model<'_>, XlsxError> {
    let mut model = Model::from_workbook(workbook, language).map_err(XlsxError::Workbook)?;
    if full_calc_on_load {
        model.evaluate();
    }
    Ok(model)
}

/// Loads a [Model] from the bytes of an xlsx file, recalculating it if the file
/// sets `fullCalcOnLoad`.
/// This is useful, for instance, when bytes are transferred over the network
pub fn load_from_xlsx_bytes<'a>(
    bytes: &[u8],
    name: &str,
    locale: &str,
    tz: &str,
    language: &'a str,
) -> Result<Model<'a>, XlsxError> {
    let reader = BufReader::new(Cursor::new(bytes));
    to_model(
        load_xlsx_from_reader(name.to_string(), reader, locale, tz)?,
        language,
    )
}

/// Loads a [Workbook] from the bytes of an xlsx file with the values cached in
/// the file, never recalculated. Only for tests that check what the file holds.
#[cfg(feature = "test")]
pub fn load_from_xlsx_bytes_cached(
    bytes: &[u8],
    name: &str,
    locale: &str,
    tz: &str,
) -> Result<Workbook, XlsxError> {
    let reader = BufReader::new(Cursor::new(bytes));
    Ok(load_xlsx_from_reader(name.to_string(), reader, locale, tz)?.0)
}

/// Loads a [Model] from an xlsx file, recalculating it if the file sets
/// `fullCalcOnLoad`
pub fn load_from_xlsx<'a>(
    file_name: &str,
    locale: &str,
    tz: &str,
    language: &'a str,
) -> Result<Model<'a>, XlsxError> {
    to_model(load_from_excel(file_name, locale, tz)?, language)
}

/// Loads a [Model] from an `ic` file (a file in the IronCalc internal representation)
pub fn load_from_icalc<'a>(file_name: &str, language_id: &'a str) -> Result<Model<'a>, XlsxError> {
    let contents = fs::read(file_name)
        .map_err(|e| XlsxError::IO(format!("Could not extract workbook name: {e}")))?;
    let workbook: Workbook = bitcode::decode(&contents)
        .map_err(|e| XlsxError::IO(format!("Failed to decode file: {e}")))?;
    Model::from_workbook(workbook, language_id).map_err(XlsxError::Workbook)
}

#[cfg(test)]
mod zip_input_tests {
    use super::{load_from_xlsx_bytes, XlsxError};

    #[test]
    fn malformed_zip_inputs_remain_zip_errors() {
        for bytes in [b"".as_slice(), b"not a ZIP archive", b"PK\x03\x04"] {
            let result = load_from_xlsx_bytes(bytes, "invalid", "en", "UTC", "en");
            assert!(matches!(result, Err(XlsxError::Zip(_))));
        }
    }
}
