#![allow(clippy::unwrap_used)]

use crate::test::util::new_empty_model;

/// All these are what Excel gives.
fn check(formulas: &[(&str, &str)]) {
    let mut model = new_empty_model();
    for (index, (formula, _)) in formulas.iter().enumerate() {
        model._set(&format!("A{}", index + 1), formula);
    }
    model.evaluate();
    for (index, (formula, expected)) in formulas.iter().enumerate() {
        assert_eq!(
            model._get_text(&format!("A{}", index + 1)),
            *expected,
            "{formula}"
        );
    }
}

#[test]
fn accents_go_next_to_their_letter() {
    check(&[
        (r#"="ñ"<"o""#, "TRUE"),
        (r#"="ña">"nz""#, "FALSE"),
        (r#"="á"="a""#, "FALSE"),
        (r#"="á">"a""#, "TRUE"),
        (r#"="árbol"<"b""#, "TRUE"),
        (r#"="É"="é""#, "TRUE"),
        (r#"="résumé"<"resumes""#, "TRUE"),
        (r#"="résumé">"resume""#, "TRUE"),
        (r#"="résume"<"resumé""#, "FALSE"),
        (r#"="ø"<"oz""#, "TRUE"),
    ]);
}

#[test]
fn letters_that_stand_for_two() {
    check(&[
        (r#"="ß"="ss""#, "TRUE"),
        (r#"="æ"="ae""#, "TRUE"),
        (r#"="œa"<"oe""#, "FALSE"),
        (r#"="æ"<"af""#, "TRUE"),
    ]);
}

#[test]
fn hyphens_and_apostrophes_hardly_count() {
    check(&[
        (r#"="-a">"a""#, "TRUE"),
        (r#"="-a"="a""#, "FALSE"),
        (r#"="-"<"a""#, "TRUE"),
        (r#"="a-"<"b""#, "TRUE"),
        (r#"="--"<"-""#, "FALSE"),
        (r#"="co-op"<"coop""#, "FALSE"),
        (r#"="co-op"<"coopa""#, "TRUE"),
        (r#"="a–b"<"ab""#, "FALSE"),
    ]);
}

#[test]
fn punctuation_goes_before_digits_and_digits_before_letters() {
    check(&[
        (r#"="_"<"1""#, "TRUE"),
        (r#"="~"<"1""#, "TRUE"),
        (r#"="€"<"1""#, "TRUE"),
        (r#"=" "<"_""#, "TRUE"),
        (r#"="a_b"<"ab""#, "TRUE"),
        (r#"="a.b"<"ab""#, "TRUE"),
        (r#"="ab"<"a b""#, "FALSE"),
        (r#"="a10"<"a2""#, "TRUE"),
        (r#"="a1"<"a10""#, "TRUE"),
        (r#"="1"<"a""#, "TRUE"),
    ]);
}

#[test]
fn sort_uses_the_order_of_texts() {
    check(&[
        (
            r#"=TEXTJOIN(",",,SORT({"a","-a","a-b","ab","a'b","ac","a b","a_b","ab-","b","ä","az","á","A","Á","z","ña","nz","na","oa"},,1,TRUE))"#,
            "a,A,-a,á,Á,ä,a b,a_b,ab,ab-,a'b,a-b,ac,az,b,na,ña,nz,oa,z",
        ),
        (
            r#"=TEXTJOIN(",",,SORT({"co-op","coop","co op","CO-OP","resume","résumé","Resume","résume","resumé","résumés","resumes","ssa","ßa","sb","œa","oe","of","æ","ae","af"},,1,TRUE))"#,
            "æ,ae,af,co op,coop,co-op,CO-OP,oe,œa,of,resume,Resume,resumé,résume,résumé,resumes,résumés,sb,ssa,ßa",
        ),
    ]);
}

#[test]
fn approximate_matches_use_the_order_of_texts() {
    check(&[
        (r#"=MATCH("nz",{"na","ña","oa"})"#, "2"),
        (r#"=LOOKUP("b",{"a","árbol","c"})"#, "árbol"),
    ]);
}
