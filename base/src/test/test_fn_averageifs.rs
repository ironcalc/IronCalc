#![allow(clippy::unwrap_used)]

use crate::test::util::new_empty_model;

#[test]
fn test_fn_averageifs_arguments() {
    let mut model = new_empty_model();

    // Incorrect number of arguments
    model._set("A1", "=AVERAGEIFS()");
    model._set("A2", "=AVERAGEIFS(B2:B9)");
    model._set("A3", "=AVERAGEIFS(B2:B9,C2:C9)");
    model._set("A4", "=AVERAGEIFS(B2:B9,C2:C9,\"=A*\",D2:D9)");

    // Correct (Sum everything in column 'B' if column 'C' starts with "A")
    model._set("A5", "=AVERAGEIFS(B2:B9,C2:C9,\"=A*\")");

    // Data
    model._set("B2", "5");
    model._set("B3", "4");
    model._set("B4", "15");
    model._set("B5", "22");
    model._set("B6", "=NA()");
    model._set("C2", "Apples");
    model._set("C3", "Bananas");
    model._set("C4", "Almonds");
    model._set("C5", "Yoni");
    model._set("C6", "Mandarin");

    model.evaluate();

    // Error (Incorrect number of arguments)
    assert_eq!(model._get_text("A1"), *"#ERROR!");
    assert_eq!(model._get_text("A2"), *"#ERROR!");
    assert_eq!(model._get_text("A3"), *"#ERROR!");
    assert_eq!(model._get_text("A4"), *"#ERROR!");

    // Correct
    assert_eq!(model._get_text("A5"), *"10");
}

// ── whole-column range and a spill beyond the used area ─────────────────────

// A whole-column range is clipped to the sheet's used area before it is
// walked. Inside an anchor, the column may be spilled on demand during the
// walk, past the bound the walk was clipped to. The skipped part is on
// record, so the spill restarts the pass and the second run sees it all.
#[test]
fn test_fn_averageifs_whole_column_sees_a_spill_beyond_the_used_area() {
    let cases = [
        ("AVERAGEIF(D:D,\">2\")", "4"),
        ("AVERAGEIFS(D:D,D:D,\">2\")", "4"),
    ];
    for (formula, expected) in cases {
        let mut model = new_empty_model();
        model._set("A1", &format!("=SEQUENCE(1,1,{formula})"));
        model._set("C1", "=SEQUENCE(3,1,10)");
        model._set("D1", "=SEQUENCE(5)");
        model.evaluate();
        assert_eq!(model._get_text("A1"), expected, "{formula}");
        assert_eq!(model.evaluation.restarts_in_last_evaluation, 1, "{formula}");
    }
}

// The cells that are averaged are the ones in the positions of the range that
// is tested, starting at the top left cell of the average range.
#[test]
fn averageif_average_range_takes_the_shape_of_the_criteria_range() {
    let mut model = new_empty_model();
    for (i, (a, b)) in [(1, 10), (2, 20), (2, 30), (3, 40), (5, 50)]
        .iter()
        .enumerate()
    {
        let row = i + 1;
        model._set(&format!("A{row}"), &a.to_string());
        model._set(&format!("B{row}"), &b.to_string());
    }
    model._set("D1", "=AVERAGEIF(A1:A5,2,B1:B5)");
    // only the top left cell of the average range counts
    model._set("D2", "=AVERAGEIF(A1:A5,2,B1)");
    model._set("D3", "=AVERAGEIF(A1:A5,2,B1:B2)");
    // an average range that is too long is cut
    model._set("D4", "=AVERAGEIF(A1:A3,\">0\",B1:B5)");
    // the average range may start in another row
    model._set("D5", "=AVERAGEIF(A1:A4,2,B2)");
    // nothing to average
    model._set("D6", "=AVERAGEIF(A1:A5,7,B1)");
    model._set("D7", "=AVERAGEIF(A1:A5,\">1\")");
    model._set("D8", "=AVERAGEIF(A1:A5)");
    model.evaluate();
    assert_eq!(model._get_text("D1"), "25");
    assert_eq!(model._get_text("D2"), "25");
    assert_eq!(model._get_text("D3"), "25");
    assert_eq!(model._get_text("D4"), "20");
    assert_eq!(model._get_text("D5"), "35");
    assert_eq!(model._get_text("D6"), "#DIV/0!");
    assert_eq!(model._get_text("D7"), "3");
    assert_eq!(model._get_text("D8"), "#ERROR!");
}

#[test]
fn criteria_wildcards_match_line_breaks() {
    let mut model = new_empty_model();
    model._set("A1", "line\nbreak");
    model._set("A2", "other");
    model._set("B1", "6");
    model._set("B2", "8");
    model._set("C1", r#"=COUNTIF(A1:A2,"*break")"#);
    model._set("C2", r#"=SUMIF(A1:A2,"line?break",B1:B2)"#);
    model._set("C3", r#"=COUNTIFS(A1:A2,"line~?break")"#);
    model._set("C4", r#"=SEARCH("line?break",A1)"#);
    model._set("C5", r#"=AVERAGEIFS(B1:B2,A1:A2,"*break")"#);
    model.evaluate();

    assert_eq!(model._get_text("C1"), "1");
    assert_eq!(model._get_text("C2"), "6");
    assert_eq!(model._get_text("C3"), "0");
    assert_eq!(model._get_text("C4"), "1");
    assert_eq!(model._get_text("C5"), "6");
}
