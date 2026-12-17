#![allow(clippy::unwrap_used)]
#![allow(clippy::panic)]

use ironcalc::base::cell::CellValue;
use ironcalc::import::load_from_xlsx;

// The color each `[ColorN]` gives, from `[Color1]` to `[Color56]`
const COLORS: [&str; 56] = [
    "#000000", "#FFFFFF", "#FF0000", "#00FF00", "#0000FF", "#FFFF00", "#FF00FF", "#00FFFF",
    "#800000", "#008000", "#000080", "#808000", "#800080", "#008080", "#C0C0C0", "#808080",
    "#9999FF", "#993366", "#FFFFCC", "#CCFFFF", "#660066", "#FF8080", "#0066CC", "#CCCCFF",
    "#000080", "#FF00FF", "#FFFF00", "#00FFFF", "#800080", "#800000", "#008080", "#0000FF",
    "#00CCFF", "#CCFFFF", "#CCFFCC", "#FFFF99", "#99CCFF", "#FF99CC", "#CC99FF", "#FFCC99",
    "#3366FF", "#33CCCC", "#99CC00", "#FFCC00", "#FF9900", "#FF6600", "#666699", "#969696",
    "#003366", "#339966", "#003300", "#333300", "#993300", "#993366", "#333399", "#333333",
];

const NAMES: [&str; 8] = [
    "Black", "White", "Red", "Green", "Blue", "Yellow", "Magenta", "Cyan",
];

fn expected_color(label: &str) -> &'static str {
    if let Some(index) = NAMES.iter().position(|&name| name == label) {
        return COLORS[index];
    }
    let number: usize = label.strip_prefix("Color").unwrap().parse().unwrap();
    COLORS[number - 1]
}

#[test]
// Every cell next to a label ("Red", "Color10", ...) holds a number with the
// format `[<label>]0`.
fn number_format_colors() {
    let model = load_from_xlsx("tests/number_format_colors.xlsx", "en", "UTC", "en").unwrap();
    let mut seen = Vec::new();
    for row in 1..=19 {
        for label_column in [1, 4, 7, 10] {
            let label = match model.get_cell_value_by_index(0, row, label_column).unwrap() {
                CellValue::String(label) => label,
                _ => continue,
            };
            let formatted = model.get_formatted_cell(0, row, label_column + 1).unwrap();
            assert_eq!(formatted.text, "888888", "{label}");
            assert_eq!(
                formatted.color.as_deref(),
                Some(expected_color(&label)),
                "{label}"
            );
            // The label itself has no color
            assert_eq!(
                model
                    .get_formatted_cell(0, row, label_column)
                    .unwrap()
                    .color,
                None
            );
            seen.push(label);
        }
    }
    // The 8 names and the 56 numbers
    assert_eq!(seen.len(), 64);
}
