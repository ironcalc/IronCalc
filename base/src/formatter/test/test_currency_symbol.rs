#![allow(clippy::unwrap_used)]

// The bracket form of a currency, `[$<symbol>-<locale>]`: the symbol is a text of
// any length, or empty when the bracket only sets a locale.

use crate::{
    formatter::{lexer::is_likely_date_number_format, test::format_number},
    locale::{get_default_locale, get_locale},
};

fn format(value: f64, format: &str) -> String {
    let formatted = format_number(value, format, get_default_locale());
    assert_eq!(formatted.error, None, "{format}");
    formatted.text
}

#[test]
fn a_symbol_of_several_characters() {
    assert_eq!(format(1234.5, "#,##0.00 [$kr-41D]"), "1,234.50 kr");
    assert_eq!(format(1234.5, "#,##0.00\\ [$kr-41D]"), "1,234.50 kr");
    assert_eq!(format(1234.5, "#,##0.00 [$zł-415]"), "1,234.50 zł");
    assert_eq!(format(1234.5, "#,##0.00 [$kr.-406]"), "1,234.50 kr.");
    assert_eq!(format(1234.5, "[$SEK] #,##0.00"), "SEK 1,234.50");
    assert_eq!(format(1234.5, "[$CHF-de-CH] #,##0.00"), "CHF 1,234.50");
}

#[test]
fn a_symbol_of_one_character() {
    assert_eq!(format(1234.5, "[$$-409]#,##0.00"), "$1,234.50");
    assert_eq!(format(1234.5, "[$£-809]#,##0.00"), "£1,234.50");
    assert_eq!(format(1234.5, "[$€]#,##0.00"), "€1,234.50");
}

#[test]
fn the_symbol_is_where_the_format_has_it() {
    assert_eq!(format(1234.5, "#,##0.00 [$€-407]"), "1,234.50 €");
    assert_eq!(
        format(1234.5, "\"about \"[$€-407]#,##0.00"),
        "about €1,234.50"
    );
    let de = get_locale("de").unwrap();
    assert_eq!(
        format_number(1234.5, "#,##0.00 [$€-407]", de).text,
        "1.234,50 €"
    );
}

#[test]
fn negative_numbers() {
    assert_eq!(format(-1234.5, "#,##0.00 [$kr-41D]"), "-1,234.50 kr");
    assert_eq!(format(-1234.5, "[$$-409]#,##0.00"), "-$1,234.50");
    let sections = "[$$-409]#,##0.00_);[Red]([$$-409]#,##0.00)";
    assert_eq!(format(1234.5, sections), "$1,234.50 ");
    assert_eq!(format(-1234.5, sections), "($1,234.50)");
}

#[test]
fn a_locale_without_a_symbol() {
    assert_eq!(format(1234.5, "[$-409]#,##0.00"), "1,234.50");
    assert_eq!(format(1234.5, "[$-409]General"), "1234.5");
    // December 15, 2025
    let day = 46006.0;
    assert_eq!(format(day, "[$-409]mmmm d, yyyy"), "December 15, 2025");
    assert_eq!(format(day, "[$-409]mmmm d, yyyy;@"), "December 15, 2025");
    assert_eq!(format(day, "[$-en-US]d-mmm-yy"), "15-Dec-25");
    assert!(is_likely_date_number_format("[$-409]d-mmm-yy"));
}

#[test]
fn general_after_a_symbol() {
    assert_eq!(format(1234.5, "[$$-409]General"), "1234.5");
}

#[test]
fn a_bracket_that_is_not_closed() {
    let error = Some("Problem parsing format string".to_string());
    for format in [
        "[$",
        "[$]",
        "[$kr",
        "0 [$kr",
        "0 [$kr-",
        "0 [$kr-41D",
        "[$-409",
    ] {
        let formatted = format_number(1234.5, format, get_default_locale());
        assert_eq!(formatted.error, error, "{format}");
    }
}
