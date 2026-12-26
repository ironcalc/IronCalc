use crate::test::util::new_empty_model;

#[test]
fn fn_complex() {
    let mut model = new_empty_model();
    model._set("A1", r#"=COMPLEX(3, 4.5, "i")"#);
    model._set("A2", r#"=COMPLEX(3, -5)"#);
    model._set("A3", r#"=COMPLEX(0, 42, "j")"#);

    model._set("B1", "=COMPLEX()");
    model._set("B2", r#"=COMPLEX(1,2, "i", 1)"#);

    model.evaluate();

    assert_eq!(model._get_text("A1"), "3+4.5i");
    assert_eq!(model._get_text("A2"), "3-5i");
    assert_eq!(model._get_text("A3"), "42j");

    assert_eq!(model._get_text("B1"), *"#ERROR!");
    assert_eq!(model._get_text("B2"), *"#ERROR!");
}

#[test]
fn fn_imabs() {
    let mut model = new_empty_model();
    model._set("A1", r#"=IMABS("3+4i")"#);

    model.evaluate();

    assert_eq!(model._get_text("A1"), "5");
}

#[test]
fn fn_imaginary() {
    let mut model = new_empty_model();
    model._set("A1", r#"=IMAGINARY("3+4i")"#);

    model.evaluate();

    assert_eq!(model._get_text("A1"), "4");
}

#[test]
fn fn_imreal() {
    let mut model = new_empty_model();
    model._set("A1", r#"=IMREAL("3+4i")"#);

    model.evaluate();

    assert_eq!(model._get_text("A1"), "3");
}

#[test]
fn fn_imargument() {
    let mut model = new_empty_model();
    model._set("A1", r#"=IMARGUMENT("4+3i")"#);

    model.evaluate();

    assert_eq!(model._get_text("A1"), "0.643501109");
}

#[test]
fn fn_imconjugate() {
    let mut model = new_empty_model();
    model._set("A1", r#"=IMCONJUGATE("3+4i")"#);
    model._set("A2", r#"=IMCONJUGATE("12.7-32j")"#);

    model.evaluate();

    assert_eq!(model._get_text("A1"), "3-4i");
    assert_eq!(model._get_text("A2"), "12.7+32j");
}

#[test]
fn fn_imcos() {
    let mut model = new_empty_model();
    model._set("A1", r#"=IMCOS("4+3i")"#);
    // In macos non intel this is "-6.58066304055116+7.58155274274655i"
    model._set("A2", r#"=COMPLEX(-6.58066304055116, 7.58155274274654)"#);
    model._set("A3", r#"=IMABS(IMSUB(A1, A2)) < G1"#);

    // small number
    model._set("G1", "0.0000001");

    model.evaluate();

    assert_eq!(model._get_text("A3"), "TRUE");
}

#[test]
fn fn_imsin() {
    let mut model = new_empty_model();
    model._set("A1", r#"=IMSIN("4+3i")"#);

    model.evaluate();

    assert_eq!(model._get_text("A1"), "-7.61923172032141-6.548120040911i");
}

#[test]
fn fn_imaginary_misc() {
    let mut model = new_empty_model();
    model._set("A1", r#"=IMAGINARY("3.4i")"#);
    model._set("A2", r#"=IMAGINARY("-3.4")"#);

    model.evaluate();

    assert_eq!(model._get_text("A1"), "3.4");
    assert_eq!(model._get_text("A2"), "0");
}

#[test]
fn fn_imcosh() {
    let mut model = new_empty_model();
    model._set("A1", r#"=IMCOSH("4+3i")"#);

    model.evaluate();

    assert_eq!(model._get_text("A1"), "-27.0349456030742+3.85115333481178i");
}

#[test]
fn fn_imcot() {
    let mut model = new_empty_model();
    model._set("A1", r#"=IMCOT("4+3i")"#);

    model.evaluate();

    assert_eq!(
        model._get_text("A1"),
        "0.0049011823943045-0.999266927805902i"
    );
}

#[cfg_attr(any(target_os = "windows", target_arch = "wasm32"), ignore)]
#[test]
fn fn_imtan() {
    let mut model = new_empty_model();
    model._set("A1", r#"=IMTAN("4+3i")"#);

    model.evaluate();

    assert_eq!(
        model._get_text("A1"),
        "0.00490825806749608+1.00070953606723i"
    );
}

#[test]
fn fn_power() {
    let mut model = new_empty_model();
    model._set("A2", r#"=IMPOWER("4+3i", 3)"#);
    model._set("A3", r#"=IMABS(IMSUB(IMPOWER("-i", -3), "-1"))<G1"#);
    model._set("A3", r#"=IMABS(IMSUB(IMPOWER("-1", 0.5), "i"))<G1"#);

    model._set("A1", r#"=IMABS(IMSUB(B1, "-1"))<G1"#);
    model._set("B1", r#"=IMPOWER("i", 2)"#);

    // small number
    model._set("G1", "0.0000001");

    model.evaluate();

    assert_eq!(model._get_text("A1"), "TRUE");
    assert_eq!(model._get_text("A2"), "-44+117i");
    assert_eq!(model._get_text("A3"), "TRUE");
    assert_eq!(model._get_text("A3"), "TRUE");
}

#[test]
fn result_not_finite_is_num_error() {
    let mut model = new_empty_model();
    let formulas = [
        // There is no value at 0
        r#"=IMCOT("0")"#,
        r#"=IMCSC("0")"#,
        r#"=IMCSCH("0")"#,
        r#"=IMLN("0")"#,
        r#"=IMLOG10("0")"#,
        r#"=IMLOG2("0")"#,
        r#"=IMPOWER("0", -1)"#,
        // An empty cell is 0
        "=IMLN(Z1)",
        // The result is too big
        r#"=IMEXP("1000+i")"#,
        r#"=IMSINH("1000+i")"#,
        r#"=IMCOSH("1000+i")"#,
        r#"=IMSIN("1+1000i")"#,
        r#"=IMCOS("1+1000i")"#,
        r#"=IMPRODUCT("1E+200", "1E+200")"#,
        r#"=IMDIV("1E+200", "1E-150")"#,
        r#"=IMSUM("1.7E+308", "1.7E+308")"#,
        r#"=IMSUB("1.7E+308", "-1.7E+308")"#,
        // Only the imaginary part is too big
        r#"=IMSUM("1+1.7E+308i", "1+1.7E+308i")"#,
    ];
    for (i, formula) in formulas.iter().enumerate() {
        model._set(&format!("A{}", i + 1), formula);
    }
    model._set("B1", r#"=IFERROR(IMCSC("0"), "no value")"#);

    model.evaluate();

    for (i, formula) in formulas.iter().enumerate() {
        assert_eq!(
            model._get_text(&format!("A{}", i + 1)),
            *"#NUM!",
            "{formula}"
        );
    }
    assert_eq!(model._get_text("B1"), "no value");
}
