#![allow(clippy::unwrap_used)]

use crate::test::util::new_empty_model;

#[test]
fn test_fn_hyp_geom_dist_smoke() {
    let mut model = new_empty_model();

    // Valid: PDF (non-cumulative)
    model._set("A1", "=HYPGEOM.DIST(1, 4, 12, 20, FALSE)");

    // Valid: CDF (cumulative)
    model._set("A2", "=HYPGEOM.DIST(1, 4, 12, 20, TRUE)");

    // Wrong number of arguments -> #ERROR!
    model._set("A3", "=HYPGEOM.DIST(1, 4, 12, 20)");
    model._set("A4", "=HYPGEOM.DIST(1, 4, 12, 20, TRUE, FALSE)");

    // Domain errors:
    // sample_s > number_sample -> #NUM!
    model._set("A5", "=HYPGEOM.DIST(5, 4, 12, 20, TRUE)");

    // population_s > number_pop -> #NUM!
    model._set("A6", "=HYPGEOM.DIST(1, 4, 25, 20, TRUE)");

    // number_sample > number_pop -> #NUM!
    model._set("A7", "=HYPGEOM.DIST(1, 25, 12, 20, TRUE)");

    model.evaluate();

    // PDF: P(X = 1)
    assert_eq!(model._get_text("A1"), *"0.13869969");

    // CDF: P(X <= 1)
    assert_eq!(model._get_text("A2"), *"0.153147575");

    assert_eq!(model._get_text("A3"), *"#ERROR!");
    assert_eq!(model._get_text("A4"), *"#ERROR!");
    assert_eq!(model._get_text("A5"), *"#NUM!");
    assert_eq!(model._get_text("A6"), *"#NUM!");
    assert_eq!(model._get_text("A7"), *"#NUM!");
}

// Reference values computed with mpmath: (formula, value, relative tolerance)
#[test]
fn test_fn_hyp_geom_dist_precision() {
    let mut model = new_empty_model();
    let cases = [
        (
            "HYPGEOM.DIST(1,4,8,20,FALSE)",
            "0.36326109391124871001",
            "1E-15",
        ),
        (
            "HYPGEOM.DIST(1,4,8,20,TRUE)",
            "0.4654282765737874097",
            "1E-15",
        ),
        (
            "HYPGEOM.DIST(3,10,5,12,FALSE)",
            "0.15151515151515151515",
            "1E-15",
        ),
        (
            "HYPGEOM.DIST(7,30,25,90,FALSE)",
            "0.16215519495260101148",
            "1E-13",
        ),
        (
            "HYPGEOM.DIST(7,30,25,90,TRUE)",
            "0.34290328782037637452",
            "1E-13",
        ),
        (
            "HYPGEOM.DIST(40,60,70,100,FALSE)",
            "0.12097303615119703019",
            "1E-13",
        ),
        (
            "HYPGEOM.DIST(40,60,70,100,TRUE)",
            "0.25333107136175568706",
            "1E-13",
        ),
        (
            "HYPGEOM.DIST(50,200,300,1000,FALSE)",
            "0.015592189268737420348",
            "1E-13",
        ),
        (
            "HYPGEOM.DIST(50,200,300,1000,TRUE)",
            "0.049265992680838601048",
            "1E-13",
        ),
        (
            "HYPGEOM.DIST(70,200,300,1000,TRUE)",
            "0.96387423104601787654",
            "1E-13",
        ),
        (
            "HYPGEOM.DIST(500,2000,3000,10000,FALSE)",
            "5.2546435849371898867E-9",
            "1E-13",
        ),
        (
            "HYPGEOM.DIST(500,2000,3000,10000,TRUE)",
            "1.9209228689980085028E-8",
            "1E-13",
        ),
        (
            "HYPGEOM.DIST(60000,200000,300000,1000000,FALSE)",
            "0.0021764049868755863753",
            "1E-13",
        ),
        (
            "HYPGEOM.DIST(60000,200000,300000,1000000,TRUE)",
            "0.50117525814321613393",
            "1E-13",
        ),
    ];
    for (row, (formula, expected, tolerance)) in cases.iter().enumerate() {
        model._set(
            &format!("A{}", row + 1),
            &format!("=ABS({formula}/{expected}-1)<{tolerance}"),
        );
    }
    model.evaluate();

    for (row, (formula, expected, _)) in cases.iter().enumerate() {
        assert_eq!(
            model._get_text(&format!("A{}", row + 1)),
            *"TRUE",
            "{formula} is not {expected}"
        );
    }
}
