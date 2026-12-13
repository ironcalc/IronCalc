#![allow(clippy::unwrap_used)]

mod byte_variants;
mod fn_arraytotext;
mod fn_char_code;
mod fn_clean;
mod fn_left_right_mid_arrays;
mod fn_regex;
mod fn_text_arrays;
mod fn_textbefore;
mod fn_textjoin;
mod fn_textsplit;
mod fn_unicode;
mod fn_value;

use crate::test::util::new_empty_model;

// ── ASC ───────────────────────────────────────────────────────────────────────

#[test]
fn test_asc_fullwidth() {
    let mut model = new_empty_model();
    // Full-width A (U+FF21) → A (U+0041)
    model._set("A1", "=ASC(\"\u{FF21}\u{FF22}\u{FF23}\")");
    // Full-width space (U+3000) → regular space
    model._set("A2", "=ASC(\"\u{3000}\")");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "ABC");
    assert_eq!(model._get_text("A2"), " ");
}

#[test]
fn test_asc_passthrough() {
    let mut model = new_empty_model();
    model._set("A1", "=ASC(\"hello\")");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "hello");
}

// ── DOLLAR ────────────────────────────────────────────────────────────────────

#[test]
fn test_dollar_basic() {
    let mut model = new_empty_model();
    model._set("A1", "=DOLLAR(1234.567)");
    model._set("A2", "=DOLLAR(1234.567, 0)");
    model._set("A3", "=DOLLAR(-1234.5, 2)");
    model._set("A4", "=DOLLAR(1234.5, -2)");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "$1,234.57");
    assert_eq!(model._get_text("A2"), "$1,235");
    assert_eq!(model._get_text("A3"), "($1,234.50)");
    assert_eq!(model._get_text("A4"), "$1,200");
}

// ── FIXED ─────────────────────────────────────────────────────────────────────

#[test]
fn test_fixed_basic() {
    let mut model = new_empty_model();
    model._set("A1", "=FIXED(1234.567, 2)");
    model._set("A2", "=FIXED(1234.567, 0)");
    model._set("A3", "=FIXED(1234.567, 2, TRUE)");
    model._set("A4", "=FIXED(-1234.5, 2)");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "1,234.57");
    assert_eq!(model._get_text("A2"), "1,235");
    assert_eq!(model._get_text("A3"), "1234.57");
    assert_eq!(model._get_text("A4"), "-1,234.50");
}

// ── NUMBERVALUE ───────────────────────────────────────────────────────────────

#[test]
fn test_numbervalue_basic() {
    let mut model = new_empty_model();
    model._set("A1", "=NUMBERVALUE(\"1234.56\")");
    model._set("A2", "=NUMBERVALUE(\"1.234,56\", \",\", \".\")");
    model._set("A3", "=NUMBERVALUE(\"3.5%\")");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "1234.56");
    assert_eq!(model._get_text("A2"), "1234.56");
    assert_eq!(model._get_text("A3"), "0.035");
}

#[test]
fn test_numbervalue_error() {
    let mut model = new_empty_model();
    model._set("A1", "=NUMBERVALUE(\"abc\")");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "#VALUE!");
}

#[test]
fn test_numbervalue_empty_text() {
    // An empty string, or a blank cell, is 0
    let mut model = new_empty_model();
    model._set("A1", "=NUMBERVALUE(\"\")");
    model._set("A2", "=NUMBERVALUE(\"   \")");
    model._set("A3", "=NUMBERVALUE(B1)");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "0");
    assert_eq!(model._get_text("A2"), "0");
    assert_eq!(model._get_text("A3"), "0");
}

#[test]
fn test_numbervalue_ignores_spaces() {
    // Spaces are ignored anywhere in the text, not just at the ends
    let mut model = new_empty_model();
    model._set("A1", "=NUMBERVALUE(\" 3 000 \")");
    model._set("A2", "=NUMBERVALUE(\"1 234,5\", \",\", \".\")");
    model._set("A3", "=NUMBERVALUE(\"- 5 %\")");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "3000");
    assert_eq!(model._get_text("A2"), "1234.5");
    assert_eq!(model._get_text("A3"), "-0.05");
}

#[test]
fn test_numbervalue_separators_first_character() {
    // Only the first character of each separator argument is used
    let mut model = new_empty_model();
    model._set("A1", "=NUMBERVALUE(\"1.234,5\", \",;\", \".;\")");
    model._set("A2", "=NUMBERVALUE(\"2,5\", \",.\", \" \")");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "1234.5");
    assert_eq!(model._get_text("A2"), "2.5");
}

#[test]
fn test_numbervalue_group_separator_position() {
    // A group separator before the decimal separator is ignored,
    // one after it is an error
    let mut model = new_empty_model();
    model._set("A1", "=NUMBERVALUE(\"1,2,3.5\")");
    model._set("A2", "=NUMBERVALUE(\"1.000,5\")");
    model._set("A3", "=NUMBERVALUE(\"1,000.5,0\")");
    model._set("A4", "=NUMBERVALUE(\"1.2.3\")");
    model._set("A5", "=NUMBERVALUE(\"9%%\")");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "123.5");
    assert_eq!(model._get_text("A2"), "#VALUE!");
    assert_eq!(model._get_text("A3"), "#VALUE!");
    assert_eq!(model._get_text("A4"), "#VALUE!");
    assert_eq!(model._get_text("A5"), "0.0009");
}

#[test]
fn test_numbervalue_space_characters() {
    // Tabs and line breaks are ignored like spaces, a non-breaking space is not
    let mut model = new_empty_model();
    model._set("A1", "=NUMBERVALUE(\"3\"&CHAR(9)&\"000\")");
    model._set("A2", "=NUMBERVALUE(\"3\"&CHAR(10)&\"000\")");
    model._set("A3", "=NUMBERVALUE(\"3\"&CHAR(160)&\"000\")");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "3000");
    assert_eq!(model._get_text("A2"), "3000");
    assert_eq!(model._get_text("A3"), "#VALUE!");
}

#[test]
fn test_numbervalue_empty_group_separator() {
    // With an empty group separator, spaces are only trimmed from the ends
    let mut model = new_empty_model();
    model._set("A1", "=NUMBERVALUE(\"1 000\", \".\", \"\")");
    model._set("A2", "=NUMBERVALUE(\" 5.5 \", \".\", \"\")");
    model._set("A3", "=NUMBERVALUE(\"1,000\", \".\", \"\")");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "#VALUE!");
    assert_eq!(model._get_text("A2"), "5.5");
    assert_eq!(model._get_text("A3"), "#VALUE!");
}

#[test]
fn test_numbervalue_percent_only() {
    // A text with only percent signs is 0
    let mut model = new_empty_model();
    model._set("A1", "=NUMBERVALUE(\"%\")");
    model._set("A2", "=NUMBERVALUE(\" % \")");
    model._set("A3", "=NUMBERVALUE(\"9 %\")");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "0");
    assert_eq!(model._get_text("A2"), "0");
    assert_eq!(model._get_text("A3"), "0.09");
}

// ── PROPER ────────────────────────────────────────────────────────────────────

#[test]
fn test_proper_basic() {
    let mut model = new_empty_model();
    model._set("A1", "=PROPER(\"hello world\")");
    model._set("A2", "=PROPER(\"HELLO WORLD\")");
    model._set("A3", "=PROPER(\"it's a test\")");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "Hello World");
    assert_eq!(model._get_text("A2"), "Hello World");
    assert_eq!(model._get_text("A3"), "It'S A Test");
}

// ── UPPER / LOWER / PROPER ───────────────────────────────────────────────────

#[test]
fn test_case_functions_map_one_character_to_one() {
    let mut model = new_empty_model();
    // A letter whose uppercase is several letters is kept as it is, as in Excel:
    // ß is not SS, the ligature ﬁ is not FI, ŉ is not ʼN.
    model._set("A1", "=UPPER(\"stra\u{DF}e\")");
    model._set("A2", "=UPPER(\"\u{FB01}x\")");
    model._set("A3", "=UPPER(\"\u{149}\")");
    model._set("A4", "=LEN(UPPER(\"\u{DF}\"))");
    model._set("A5", "=PROPER(\"\u{DF}a\")");
    model._set("A6", "=PROPER(\"\u{FB01}sh\")");
    model._set("A7", "=PROPER(\"a\u{DF} \u{DF}a\")");
    // İ lowercases to i, not to i and a combining dot above
    model._set("A8", "=LOWER(\"A\u{130}B\")");
    model._set("A9", "=LEN(LOWER(\"\u{130}\"))");
    model._set("A10", "=PROPER(\"x\u{130}\")");
    // One-letter mappings are unchanged
    model._set("A11", "=UPPER(\"\u{1C6}\")");
    model._set("A12", "=PROPER(\"\u{1C6}x\")");
    model._set("A13", "=LOWER(\"\u{391}\u{3A3}\")");
    model._set("A14", "=PROPER(\"stra\u{DF}e\")");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "STRA\u{DF}E");
    assert_eq!(model._get_text("A2"), "\u{FB01}X");
    assert_eq!(model._get_text("A3"), "\u{149}");
    assert_eq!(model._get_text("A4"), "1");
    assert_eq!(model._get_text("A5"), "\u{DF}a");
    assert_eq!(model._get_text("A6"), "\u{FB01}sh");
    assert_eq!(model._get_text("A7"), "A\u{DF} \u{DF}a");
    assert_eq!(model._get_text("A8"), "aib");
    assert_eq!(model._get_text("A9"), "1");
    assert_eq!(model._get_text("A10"), "Xi");
    assert_eq!(model._get_text("A11"), "\u{1C4}");
    assert_eq!(model._get_text("A12"), "\u{1C4}x");
    assert_eq!(model._get_text("A13"), "\u{3B1}\u{3C2}");
    assert_eq!(model._get_text("A14"), "Stra\u{DF}e");
}

// ── TRIM ──────────────────────────────────────────────────────────────────────

#[test]
fn test_trim_collapse_internal_runs() {
    let mut model = new_empty_model();
    // Leading/trailing spaces trimmed AND internal runs collapsed to a single space.
    model._set("A1", "=TRIM(\"  hello   world  \")");
    // Interior-only collapse (ends already correct) — the load-bearing regressions.
    model._set("A2", "=TRIM(\"a    b\")");
    model._set("A3", "=TRIM(\"no  extra\")");
    // No change needed.
    model._set("A4", "=TRIM(\"single\")");
    // All spaces collapse to empty string.
    model._set("A5", "=TRIM(\"   \")");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "hello world");
    assert_eq!(model._get_text("A2"), "a b");
    assert_eq!(model._get_text("A3"), "no extra");
    assert_eq!(model._get_text("A4"), "single");
    assert_eq!(model._get_text("A5"), "");
}

#[test]
fn test_trim_only_ascii_space() {
    let mut model = new_empty_model();
    // Tabs (0x09) must NOT be collapsed or trimmed — TRIM is 0x20-only.
    model._set("A1", "=TRIM(\"a\"&CHAR(9)&CHAR(9)&\"b\")");
    // Non-breaking space (0xA0) must NOT be trimmed.
    model._set("A2", "=TRIM(CHAR(160)&\"x\"&CHAR(160))");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "a\u{9}\u{9}b");
    assert_eq!(model._get_text("A2"), "\u{a0}x\u{a0}");
}

// ── REPLACE ───────────────────────────────────────────────────────────────────

#[test]
fn test_replace_basic() {
    let mut model = new_empty_model();
    model._set("A1", "=REPLACE(\"abcdef\", 2, 3, \"XY\")");
    model._set("A2", "=REPLACE(\"hello\", 1, 0, \"start-\")");
    model._set("A3", "=REPLACE(\"hello\", 6, 0, \"-end\")");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "aXYef");
    assert_eq!(model._get_text("A2"), "start-hello");
    assert_eq!(model._get_text("A3"), "hello-end");
}

// ── FIND / SEARCH ─────────────────────────────────────────────────────────────

#[test]
fn test_find_empty_text_after_the_end() {
    // FIND finds "" at any position up to one past the end of the text
    let mut model = new_empty_model();
    model._set("A1", "=FIND(\"\", \"\")");
    model._set("A2", "=FIND(\"\", \"abc\", 4)");
    model._set("A3", "=FIND(\"\", \"abc\", 3)");
    model._set("A4", "=FIND(\"\", \"abc\", 5)");
    model._set("A5", "=FIND(\"\", B1)");
    model._set("A6", "=FIND(\"\", \"\u{65E5}\u{672C}\", 3)");
    model._set("A7", "=FIND(\"\", \"\u{65E5}\u{672C}\", 4)");
    model._set("A8", "=FIND(\"\", TRUE, 5)");
    model._set("A9", "=FIND(\"\", 123, 4.9)");
    // SEARCH does not
    model._set("A10", "=SEARCH(\"\", \"\")");
    model._set("A11", "=SEARCH(\"\", \"abc\", 4)");
    model._set("A12", "=SEARCH(\"\", \"abc\", 3)");
    model.evaluate();
    assert_eq!(model._get_text("A1"), "1");
    assert_eq!(model._get_text("A2"), "4");
    assert_eq!(model._get_text("A3"), "3");
    assert_eq!(model._get_text("A4"), "#VALUE!");
    assert_eq!(model._get_text("A5"), "1");
    assert_eq!(model._get_text("A6"), "3");
    assert_eq!(model._get_text("A7"), "#VALUE!");
    assert_eq!(model._get_text("A8"), "5");
    assert_eq!(model._get_text("A9"), "4");
    assert_eq!(model._get_text("A10"), "#VALUE!");
    assert_eq!(model._get_text("A11"), "#VALUE!");
    assert_eq!(model._get_text("A12"), "3");
}
