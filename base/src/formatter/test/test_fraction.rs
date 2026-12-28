#![allow(clippy::unwrap_used)]

use crate::{formatter::test::format_number, locale::get_locale};

fn check(cases: &[(f64, &str, &str)]) {
    let locale = get_locale("en").unwrap();
    for (value, format, expected) in cases {
        let text = format_number(*value, format, locale).text;
        assert_eq!(text, *expected, "{value} with \"{format}\"");
    }
}

// The text that Excel shows, from the test data of Apache POI (54686_fraction_formats.txt)
#[test]
fn excel_values() {
    let formats = [
        "# ?/?",
        "# ??/??",
        "# ???/???",
        "# ?/2",
        "# ?/4",
        "# ?/8",
        "# ??/16",
        "# ?/10",
        "# ??/100",
    ];
    let cases = [
        (
            -1.05,
            [
                "-1    ",
                "-1  1/20",
                "-1   1/20 ",
                "-1    ",
                "-1    ",
                "-1    ",
                "-1  1/16",
                "-1 1/10",
                "-1  5/100",
            ],
        ),
        (
            -0.94,
            [
                "-1    ",
                "- 47/50",
                "-  47/50 ",
                "-1    ",
                "-1    ",
                "-1    ",
                "- 15/16",
                "- 9/10",
                "- 94/100",
            ],
        ),
        (
            -0.01,
            [
                "-0    ",
                "-0      ",
                "-   1/100",
                "-0    ",
                "-0    ",
                "-0    ",
                "-0      ",
                "-0     ",
                "-  1/100",
            ],
        ),
        (
            -0.73,
            [
                "- 3/4",
                "- 46/63",
                "-  73/100",
                "- 1/2",
                "- 3/4",
                "- 6/8",
                "- 12/16",
                "- 7/10",
                "- 73/100",
            ],
        ),
        (
            0.0,
            [
                "0    ",
                "0      ",
                "0        ",
                "0    ",
                "0    ",
                "0    ",
                "0      ",
                "0     ",
                "0       ",
            ],
        ),
        (
            0.3,
            [
                " 2/7", "  3/10", "   3/10 ", " 1/2", " 1/4", " 2/8", "  5/16", " 3/10", " 30/100",
            ],
        ),
        (
            0.99,
            [
                "1    ", " 98/99", "  99/100", "1    ", "1    ", "1    ", "1      ", "1     ",
                " 99/100",
            ],
        ),
    ];
    for (value, expected) in cases {
        for (format, text) in formats.iter().zip(expected) {
            check(&[(value, format, text)]);
        }
    }
}

#[test]
fn improper_fractions() {
    check(&[
        (1.5, "?/?", "3/2"),
        (-1.5, "?/?", "-3/2"),
        (12.5, "?/?", "25/2"),
        (3.0, "?/?", "3/1"),
        (0.0, "?/?", "0/1"),
        (0.75, "?/4", "3/4"),
        (2.5, "??/4", "10/4"),
    ]);
}

#[test]
fn zeros_are_always_written() {
    check(&[
        (1.5, "0 0/0", "1 1/2"),
        (0.5, "0 0/00", "0 1/02"),
        (5.0, "0 0/0", "5 0/1"),
        (0.25, "0 00/00", "0 01/04"),
    ]);
}

#[test]
fn with_other_parts_of_the_format() {
    check(&[
        (1234.5, "#,##0 ?/?", "1,234 1/2"),
        (1.5, "# ?/?\\\"", "1 1/2\""),
        (1.0, "# ?/? \"in\"", "1     in"),
        (-1.5, "# ?/?;(# ?/?)", "(1 1/2)"),
        (0.005, "# ?/?%", " 1/2%"),
    ]);
}

#[test]
fn slashes_that_are_not_a_fraction() {
    check(&[
        (45292.0, "d/m/yyyy", "1/1/2024"),
        (5.0, "0 /", "5 /"),
        (5.0, "\"a/\"0", "a/5"),
    ]);
}

#[test]
fn long_denominators() {
    check(&[(0.123251512342345, "# ??/???????", " 480894/3901729")]);
}
