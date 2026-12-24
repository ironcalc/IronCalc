//! Checks that the indices stored in the cells of a workbook point to things
//! that exist. Diffs coming from another model carry cells that were built
//! against *that* model's styles, shared strings and formulas, so applying them
//! can leave dangling indices behind.

use crate::types::{Cell, Workbook};

/// Returns an error if any cell, row or column of the workbook refers to a style,
/// a shared string or a formula that does not exist.
pub(super) fn check_workbook_indices(workbook: &Workbook) -> Result<(), String> {
    let styles = workbook.styles.cell_xfs.len() as i64;
    let strings = workbook.shared_strings.len() as i64;
    let check_style = |s: i64, what: &str| {
        if s < 0 || s >= styles {
            Err(format!(
                "{what} has style index {s} but there are {styles} styles"
            ))
        } else {
            Ok(())
        }
    };
    for sheet in &workbook.worksheets {
        let formulas = sheet.shared_formulas.len() as i64;
        for (row, column, cell) in sheet.sheet_data.cells() {
            let what = format!("Cell ({row}, {column}) in sheet '{}'", sheet.name);
            check_style(i64::from(cell.get_style()), &what)?;
            match &*cell {
                Cell::SharedString { si, .. } if *si < 0 || i64::from(*si) >= strings => {
                    return Err(format!(
                        "{what} has shared string index {si} but there are {strings} strings"
                    ));
                }
                Cell::CellFormula { f, .. } | Cell::ArrayFormula { f, .. }
                    if *f < 0 || i64::from(*f) >= formulas =>
                {
                    return Err(format!(
                        "{what} has formula index {f} but the sheet has {formulas} formulas"
                    ));
                }
                _ => {}
            }
        }
        for r in &sheet.rows {
            check_style(
                i64::from(r.s),
                &format!("Row {} in sheet '{}'", r.r, sheet.name),
            )?;
        }
        for c in &sheet.cols {
            if let Some(s) = c.style {
                check_style(
                    i64::from(s),
                    &format!("Columns {}-{} in sheet '{}'", c.min, c.max, sheet.name),
                )?;
            }
        }
    }
    Ok(())
}
