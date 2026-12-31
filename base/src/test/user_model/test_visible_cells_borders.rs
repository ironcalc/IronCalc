#![allow(clippy::unwrap_used)]

//! Setting the borders of a range only touches visible cells

use crate::{
    constants::{LAST_COLUMN, LAST_ROW},
    expressions::types::Area,
    test::user_model::test_visible_cells_styles::{
        follower, picture as styles_picture, sample_model, sync, RANGE,
    },
    types::BorderStyle,
    BorderArea, UserModel,
};

fn border_area(kind: &str) -> BorderArea {
    serde_json::from_str(&format!(
        r##"{{"item": {{"style": "thin", "color": "#FF5566"}}, "type": "{kind}"}}"##
    ))
    .unwrap()
}

// A model like the sample where all the cells have all the borders, and thick
fn thick_model<'a>() -> UserModel<'a> {
    let mut model = sample_model();
    model.set_rows_hidden(0, 4, 4, false).unwrap();
    model.set_columns_hidden(0, 3, 3, false).unwrap();
    let everything = Area {
        sheet: 0,
        row: 1,
        column: 1,
        width: 6,
        height: 7,
    };
    let thick: BorderArea = serde_json::from_str(
        r##"{"item": {"style": "thick", "color": "#000000"}, "type": "All"}"##,
    )
    .unwrap();
    model.set_area_with_border(&everything, &thick).unwrap();
    model.set_rows_hidden(0, 4, 4, true).unwrap();
    model.set_columns_hidden(0, 3, 3, true).unwrap();
    model
}

// True if the cell has a thin border
fn is_thin(model: &UserModel, row: i32, column: i32) -> bool {
    let border = model
        .get_model()
        .get_style_for_cell(0, row, column)
        .unwrap()
        .border;
    [border.top, border.right, border.bottom, border.left]
        .iter()
        .flatten()
        .any(|item| item.style == BorderStyle::Thin)
}

// The borders in the style of the cell as an hexadecimal digit:
// top is 8, right is 4, bottom is 2 and left is 1
fn borders(model: &UserModel, row: i32, column: i32) -> char {
    let border = model
        .get_model()
        .get_style_for_cell(0, row, column)
        .unwrap()
        .border;
    let digit = 8 * border.top.is_some() as u32
        + 4 * border.right.is_some() as u32
        + 2 * border.bottom.is_some() as u32
        + border.left.is_some() as u32;
    char::from_digit(digit, 16).unwrap()
}

/// The borders of A1:F7
fn picture(model: &UserModel) -> Vec<String> {
    (1..=7)
        .map(|row| (1..=6).map(|column| borders(model, row, column)).collect())
        .collect()
}

const NOTHING: [&str; 7] = ["000000"; 7];
// B2:E6 without row 4 and column C, and the cells around
const OUTER: [&str; 7] = [
    "000000", "0908c0", "010040", "000000", "010040", "030260", "000000",
];
const ALL: [&str; 7] = [
    "000000", "0f0ff0", "0f0ff0", "000000", "0f0ff0", "0f0ff0", "000000",
];
const INNER: [&str; 7] = [
    "000000", "060730", "0e0fb0", "000000", "0e0fb0", "0c0d90", "000000",
];

fn check(kind: &str, expected: [&str; 7]) {
    let mut model = sample_model();
    let mut other = follower(&mut model);

    model
        .set_area_with_border(&RANGE, &border_area(kind))
        .unwrap();
    assert_eq!(picture(&model), expected, "{kind}");
    model.undo().unwrap();
    assert_eq!(picture(&model), NOTHING, "{kind}");
    model.redo().unwrap();
    assert_eq!(picture(&model), expected, "{kind}");

    sync(&mut model, &mut other);
    assert_eq!(picture(&other), expected, "{kind}");
}

#[test]
fn area() {
    check("Outer", OUTER);
    check("All", ALL);
    check("Inner", INNER);
    check(
        "Top",
        [
            "000000", "080880", "000000", "000000", "000000", "000000", "000000",
        ],
    );
    check(
        "Bottom",
        [
            "000000", "000000", "000000", "000000", "000000", "020220", "000000",
        ],
    );
    check(
        "Left",
        [
            "000000", "010000", "010000", "000000", "010000", "010000", "000000",
        ],
    );
    check(
        "Right",
        [
            "000000", "000040", "000040", "000000", "000040", "000040", "000000",
        ],
    );
    check(
        "CenterH",
        [
            "000000", "020220", "0a0aa0", "000000", "0a0aa0", "080880", "000000",
        ],
    );
    check(
        "CenterV",
        [
            "000000", "040510", "040510", "000000", "040510", "040510", "000000",
        ],
    );
}

#[test]
fn remove_borders() {
    let mut model = thick_model();
    let mut other = follower(&mut model);
    assert_eq!(picture(&model), ["ffffff"; 7]);

    model
        .set_area_with_border(&RANGE, &border_area("None"))
        .unwrap();
    // The hidden cells keep all their borders, the visible cells around lose a side
    let expected = [
        "fdfddf", "b0f00e", "b0f00e", "ffffff", "b0f00e", "b0f00e", "f7f77f",
    ];
    assert_eq!(picture(&model), expected);
    model.undo().unwrap();
    assert_eq!(picture(&model), ["ffffff"; 7]);
    model.redo().unwrap();
    assert_eq!(picture(&model), expected);

    sync(&mut model, &mut other);
    assert_eq!(picture(&other), expected);
}

#[test]
fn neighbours_are_the_closest_visible_cells() {
    let mut model = thick_model();
    // C4:E6, the first row and the first column are hidden: the cells around
    // D5:E6 are in row 3 and column B
    let area = Area {
        sheet: 0,
        row: 4,
        column: 3,
        width: 3,
        height: 3,
    };
    model
        .set_area_with_border(&area, &border_area("None"))
        .unwrap();
    let expected = [
        "ffffff", "ffffff", "fffddf", "ffffff", "fbf00e", "fbf00e", "fff77f",
    ];
    assert_eq!(picture(&model), expected);
    model.undo().unwrap();
    assert_eq!(picture(&model), ["ffffff"; 7]);
    model.redo().unwrap();
    assert_eq!(picture(&model), expected);

    // A thin border replaces the thick one in the cells around, never in a hidden cell
    let mut model = thick_model();
    model
        .set_area_with_border(&area, &border_area("Outer"))
        .unwrap();
    assert_eq!(picture(&model), ["ffffff"; 7]);
    assert_eq!(
        styles_picture(&model, is_thin),
        ["......", "......", "...##.", "......", ".#.###", ".#.###", "...##."]
    );
}

#[test]
fn hidden_cells_at_the_edges() {
    let mut model = sample_model();
    // C4:E6, the first row and the first column are hidden
    let area = Area {
        sheet: 0,
        row: 4,
        column: 3,
        width: 3,
        height: 3,
    };
    model
        .set_area_with_border(&area, &border_area("Outer"))
        .unwrap();
    // The border is around D5:E6 and the cells around are in row 3 and column B
    assert_eq!(
        picture(&model),
        ["000000", "000000", "000000", "000000", "0009c0", "000360", "000000"]
    );

    // Nothing to see in C4:C6
    let mut model = sample_model();
    let area = Area {
        sheet: 0,
        row: 4,
        column: 3,
        width: 1,
        height: 3,
    };
    model
        .set_area_with_border(&area, &border_area("All"))
        .unwrap();
    assert_eq!(picture(&model), NOTHING);
}

#[test]
fn full_columns() {
    let mut model = sample_model();
    model.set_rows_hidden(0, 20, 20, true).unwrap();
    let mut other = follower(&mut model);
    // B:D
    let area = Area {
        sheet: 0,
        row: 1,
        column: 2,
        width: 3,
        height: LAST_ROW,
    };
    model
        .set_area_with_border(&area, &border_area("All"))
        .unwrap();
    let expected = [
        "0f0f00", "0f0f00", "0f0f00", "000000", "0f0f00", "0f0f00", "0f0f00",
    ];
    assert_eq!(picture(&model), expected);
    // empty cells in visible and hidden rows and columns
    assert_eq!(borders(&model, 100, 2), 'f');
    assert_eq!(borders(&model, 100, 3), '0');
    assert_eq!(borders(&model, 20, 2), '0');

    model.undo().unwrap();
    assert_eq!(picture(&model), NOTHING);
    assert_eq!(borders(&model, 100, 2), '0');
    assert_eq!(model.get_model().get_cell_style_or_none(0, 20, 2), Ok(None));
    model.redo().unwrap();
    assert_eq!(picture(&model), expected);
    assert_eq!(borders(&model, 20, 2), '0');

    sync(&mut model, &mut other);
    assert_eq!(picture(&other), expected);
    assert_eq!(borders(&other, 100, 2), 'f');
    assert_eq!(borders(&other, 20, 2), '0');

    // The border goes around the visible columns: B:C is only B
    let mut model = sample_model();
    let area = Area {
        sheet: 0,
        row: 1,
        column: 2,
        width: 2,
        height: LAST_ROW,
    };
    model
        .set_area_with_border(&area, &border_area("Outer"))
        .unwrap();
    assert_eq!(borders(&model, 100, 2), '5');
    assert_eq!(borders(&model, 100, 3), '0');
}

#[test]
fn full_rows() {
    let mut model = sample_model();
    model.set_columns_hidden(0, 20, 20, true).unwrap();
    let mut other = follower(&mut model);
    // 3:5
    let area = Area {
        sheet: 0,
        row: 3,
        column: 1,
        width: LAST_COLUMN,
        height: 3,
    };
    model
        .set_area_with_border(&area, &border_area("All"))
        .unwrap();
    let expected = [
        "000000", "000000", "ff0fff", "000000", "ff0fff", "000000", "000000",
    ];
    assert_eq!(picture(&model), expected);
    // empty cells in visible and hidden rows and columns
    assert_eq!(borders(&model, 3, 100), 'f');
    assert_eq!(borders(&model, 4, 100), '0');
    assert_eq!(borders(&model, 3, 20), '0');

    model.undo().unwrap();
    assert_eq!(picture(&model), NOTHING);
    assert_eq!(borders(&model, 3, 100), '0');
    assert_eq!(model.get_model().get_cell_style_or_none(0, 3, 20), Ok(None));
    model.redo().unwrap();
    assert_eq!(picture(&model), expected);
    assert_eq!(borders(&model, 3, 20), '0');

    sync(&mut model, &mut other);
    assert_eq!(picture(&other), expected);
    assert_eq!(borders(&other, 3, 100), 'f');
    assert_eq!(borders(&other, 3, 20), '0');

    // The border goes around the visible rows: 4:5 is only 5
    let mut model = sample_model();
    let area = Area {
        sheet: 0,
        row: 4,
        column: 1,
        width: LAST_COLUMN,
        height: 2,
    };
    model
        .set_area_with_border(&area, &border_area("Outer"))
        .unwrap();
    assert_eq!(borders(&model, 5, 100), 'a');
    assert_eq!(borders(&model, 4, 100), '0');
}
