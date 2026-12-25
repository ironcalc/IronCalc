use crate::test::util::new_empty_model;

#[test]
fn test_datedif_yd_leap_year_edge_cases() {
    let mut model = new_empty_model();

    // 29 Feb 2020 → 28 Feb 2021   (365 days in Excel)
    model._set("A1", "=DATEDIF(\"29/2/2020\", \"28/2/2021\", \"YD\")");

    // 29 Feb 2020 → 1 Mar 2021    (0 days in Excel)
    model._set("A2", "=DATEDIF(\"29/2/2020\", \"2021-03-01\", \"YD\")");

    model.evaluate();

    assert_eq!(model._get_text("A1"), *"365");
    assert_eq!(model._get_text("A2"), *"0");
}

#[test]
fn test_datedif_md_month_end_edge_cases() {
    let mut model = new_empty_model();

    // 31 Jan 2021 → 28 Feb 2021 (non-leap) => 28
    model._set("B1", "=DATEDIF(\"31/1/2021\", \"28/2/2021\", \"MD\")");

    // 31 Jan 2020 → 29 Feb 2020 (leap) => 29
    model._set("B2", "=DATEDIF(\"31/1/2020\", \"29/2/2020\", \"MD\")");

    model.evaluate();

    assert_eq!(model._get_text("B1"), *"28");
    assert_eq!(model._get_text("B2"), *"29");
}

/// All the values are the ones of Excel
#[test]
fn test_datedif_yd_and_md_as_in_excel() {
    let cases = [
        ("2024-01-01", "2025-12-31", "365", "30"),
        ("2023-01-01", "2024-12-31", "364", "30"),
        ("2024-01-31", "2024-03-01", "30", "-1"),
        ("2024-01-31", "2025-03-01", "29", "-2"),
        ("2024-01-31", "2025-04-30", "90", "30"),
        ("2024-02-29", "2025-03-01", "0", "0"),
        ("2024-02-29", "2025-03-02", "1", "1"),
        ("2022-05-31", "2024-03-01", "275", "-1"),
        ("2023-12-31", "2025-03-01", "60", "-2"),
    ];
    let mut model = new_empty_model();
    for (row, (start, end, _, _)) in cases.iter().enumerate() {
        let row = row + 1;
        model._set(
            &format!("A{row}"),
            &format!(r#"=DATEDIF("{start}","{end}","yd")"#),
        );
        model._set(
            &format!("B{row}"),
            &format!(r#"=DATEDIF("{start}","{end}","md")"#),
        );
    }
    model.evaluate();
    for (row, (start, end, yd, md)) in cases.iter().enumerate() {
        let row = row + 1;
        assert_eq!(model._get_text(&format!("A{row}")), *yd, "yd {start} {end}");
        assert_eq!(model._get_text(&format!("B{row}")), *md, "md {start} {end}");
    }
}
