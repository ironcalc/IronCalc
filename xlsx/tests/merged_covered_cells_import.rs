#![allow(clippy::unwrap_used)]

use std::io::{Cursor, Read, Write};

use ironcalc::export::save_to_xlsx;
use ironcalc::import::load_from_xlsx_bytes_cached;
use ironcalc_base::Model;

fn save_bytes(model: &Model, name: &str) -> Vec<u8> {
    let path =
        std::env::temp_dir().join(format!("ironcalc_1910_{}_{name}.xlsx", std::process::id()));
    let _ = std::fs::remove_file(&path);
    save_to_xlsx(model, path.to_str().unwrap()).unwrap();
    let bytes = std::fs::read(&path).unwrap();
    let _ = std::fs::remove_file(&path);
    bytes
}

/// Takes a saved xlsx workbook and injects `<mergeCells>` entries into sheet1.xml
/// without modifying the values or formulas already stored in covered cells.
fn inject_merge_cells(bytes: &[u8], merge_xml: &str) -> Vec<u8> {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    let mut out = Vec::new();
    {
        let mut writer = zip::ZipWriter::new(Cursor::new(&mut out));
        for index in 0..archive.len() {
            let mut file = archive.by_index(index).unwrap();
            let name = file.name().unwrap().into_owned();
            let mut data = Vec::new();
            file.read_to_end(&mut data).unwrap();
            if name == "xl/worksheets/sheet1.xml" {
                let text = String::from_utf8(data).unwrap();
                let updated = text.replace("</sheetData>", &format!("</sheetData>{merge_xml}"));
                assert_ne!(text, updated, "sheet1.xml missing </sheetData>");
                data = updated.into_bytes();
            }
            writer
                .start_file(name, zip::write::SimpleFileOptions::default())
                .unwrap();
            writer.write_all(&data).unwrap();
        }
        writer.finish().unwrap();
    }
    out
}

#[test]
fn xlsx_import_preserves_covered_cells_in_merged_ranges() {
    let mut model = Model::new_empty("merged", "en", "UTC", "en").unwrap();
    model.set_user_input(0, 3, 2, "5".to_string()).unwrap(); // B3 = 5
    model.set_user_input(0, 5, 1, "TRUE".to_string()).unwrap(); // A5 = TRUE
    model.set_user_input(0, 9, 3, "=B3+1".to_string()).unwrap(); // C9
    model
        .set_user_input(0, 10, 3, "=IF(A5=FALSE,0,1)".to_string())
        .unwrap(); // C10
    model
        .set_user_input(0, 11, 3, "=COUNTA(A3:B6)".to_string())
        .unwrap(); // C11
    model.evaluate();

    let raw = save_bytes(&model, "raw");
    let merged_bytes = inject_merge_cells(
        &raw,
        r#"<mergeCells count="2"><mergeCell ref="A3:B3"/><mergeCell ref="A4:A6"/></mergeCells>"#,
    );

    let wb = load_from_xlsx_bytes_cached(&merged_bytes, "merged", "en", "UTC").unwrap();
    let mut loaded = Model::from_workbook(wb, "en").unwrap();
    loaded.evaluate();

    assert_eq!(
        loaded.get_formatted_cell_value(0, 3, 2),
        Ok("5".to_string())
    );
    assert_eq!(
        loaded.get_formatted_cell_value(0, 5, 1),
        Ok("TRUE".to_string())
    );
    assert_eq!(
        loaded.get_formatted_cell_value(0, 9, 3),
        Ok("6".to_string())
    );
    assert_eq!(
        loaded.get_formatted_cell_value(0, 10, 3),
        Ok("1".to_string())
    );
    assert_eq!(
        loaded.get_formatted_cell_value(0, 11, 3),
        Ok("2".to_string())
    );

    // Round-trip through save keeps the covered values intact.
    let resaved = save_bytes(&loaded, "resaved");
    let wb2 = load_from_xlsx_bytes_cached(&resaved, "merged", "en", "UTC").unwrap();
    let mut reloaded = Model::from_workbook(wb2, "en").unwrap();
    reloaded.evaluate();
    assert_eq!(
        reloaded.get_formatted_cell_value(0, 9, 3),
        Ok("6".to_string())
    );
    assert_eq!(
        reloaded.get_formatted_cell_value(0, 10, 3),
        Ok("1".to_string())
    );
}
