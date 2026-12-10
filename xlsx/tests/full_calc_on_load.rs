#![allow(clippy::unwrap_used)]

//! `<calcPr fullCalcOnLoad="1"/>` in `xl/workbook.xml` asks to recalculate the
//! workbook when it is opened (IronCalc always writes it).

use std::fs;
use std::io::{Read, Write};

use ironcalc::compare::test_file;
use ironcalc::export::save_to_xlsx;
use ironcalc::import::{load_from_xlsx, load_from_xlsx_bytes, load_from_xlsx_bytes_cached};
use ironcalc_base::Model;

/// Saves Sheet1!B1 `=A1+1` (A1 is 1) never evaluated: the file caches no value
/// for B1. The `calcPr` IronCalc writes is replaced by `calc_pr`.
fn save_unevaluated(file_name: &str, calc_pr: &str) {
    let mut model = Model::new_empty("model", "en", "UTC", "en").unwrap();
    model.set_user_input(0, 1, 1, "1".to_string()).unwrap();
    model.set_user_input(0, 1, 2, "=A1+1".to_string()).unwrap();
    save_to_xlsx(&model, file_name).unwrap();

    let mut archive = zip::ZipArchive::new(fs::File::open(file_name).unwrap()).unwrap();
    let mut parts = Vec::new();
    for i in 0..archive.len() {
        let mut part = archive.by_index(i).unwrap();
        let mut content = Vec::new();
        part.read_to_end(&mut content).unwrap();
        parts.push((part.name().unwrap().to_string(), content));
    }
    let mut writer = zip::ZipWriter::new(fs::File::create(file_name).unwrap());
    for (name, mut content) in parts {
        if name == "xl/workbook.xml" {
            let xml = String::from_utf8(content).unwrap();
            assert!(xml.contains(r#"<calcPr fullCalcOnLoad="1"/>"#));
            content = xml
                .replace(r#"<calcPr fullCalcOnLoad="1"/>"#, calc_pr)
                .into_bytes();
        }
        writer
            .start_file(name, zip::write::SimpleFileOptions::default())
            .unwrap();
        writer.write_all(&content).unwrap();
    }
    writer.finish().unwrap();
}

/// Sheet1!B1 as `load_from_xlsx`, `load_from_xlsx_bytes` and
/// `load_from_xlsx_bytes_cached` read it
fn b1(file_name: &str) -> [String; 3] {
    let b1 = |model: Model| model.get_formatted_cell_value(0, 1, 2).unwrap();
    let bytes = fs::read(file_name).unwrap();
    let cached = load_from_xlsx_bytes_cached(&bytes, "model", "en", "UTC").unwrap();
    [
        b1(load_from_xlsx(file_name, "en", "UTC", "en").unwrap()),
        b1(load_from_xlsx_bytes(&bytes, "model", "en", "UTC", "en").unwrap()),
        b1(Model::from_workbook(cached, "en").unwrap()),
    ]
}

#[test]
fn full_calc_on_load() {
    let file_name = "temp_full_calc_on_load.xlsx";
    // Not recalculated, B1 keeps what the file has: no value, read as #ERROR!
    for (calc_pr, value) in [
        (r#"<calcPr fullCalcOnLoad="1"/>"#, "2"),
        (r#"<calcPr calcId="191029" fullCalcOnLoad="true"/>"#, "2"),
        (r#"<calcPr fullCalcOnLoad="0"/>"#, "#ERROR!"),
        (r#"<calcPr calcId="191029"/>"#, "#ERROR!"),
        ("", "#ERROR!"),
    ] {
        save_unevaluated(file_name, calc_pr);
        let b1 = b1(file_name);
        fs::remove_file(file_name).unwrap();
        // the cached loader never recalculates
        assert_eq!(b1, [value, value, "#ERROR!"], "{calc_pr}");
    }
}

/// The Excel tests compare the values cached in a file with the ones IronCalc
/// computes. Recalculating on load there would compare IronCalc with itself and
/// every test would pass: a file whose cached value is wrong must fail.
#[test]
fn test_file_compares_with_cached_values() {
    let file_name = "temp_test_file_compares_with_cached_values.xlsx";
    save_unevaluated(file_name, r#"<calcPr fullCalcOnLoad="1"/>"#);
    let result = test_file(file_name);
    fs::remove_file(file_name).unwrap();
    assert!(
        result.is_err(),
        "test_file must compare with the cached values"
    );
}
