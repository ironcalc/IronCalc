#![allow(clippy::unwrap_used)]

use crate::expressions::types::Area;
use crate::test::user_model::util::new_empty_user_model;
use crate::types::{Color, Fill};

#[test]
fn simple_painting() {
    let mut model = new_empty_user_model();
    let source = Area {
        sheet: 0,
        row: 1,
        column: 1,
        width: 1,
        height: 1,
    };
    model
        .update_range_style(&source, "fill.color", "#FF5577")
        .unwrap();
    let base_style = model.get_cell_style(0, 100, 100).unwrap();
    let mut style = base_style.clone();
    style.fill = Fill {
        color: Color::Rgb("#FF5577".to_string()),
    };

    model.set_selected_cell(5, 4).unwrap();
    model.set_selected_range(5, 4, 10, 9).unwrap();
    model.paint_format(&source).unwrap();

    for row in 5..10 {
        for column in 4..9 {
            let cell_style = model.get_cell_style(0, row, column).unwrap();
            assert_eq!(cell_style, style);
        }
    }

    model.undo().unwrap();

    for row in 5..10 {
        for column in 4..9 {
            let cell_style = model.get_cell_style(0, row, column).unwrap();
            assert_eq!(cell_style, base_style);
        }
    }

    model.redo().unwrap();

    for row in 5..10 {
        for column in 4..9 {
            let cell_style = model.get_cell_style(0, row, column).unwrap();
            assert_eq!(cell_style, style);
        }
    }
}

#[test]
fn a_source_larger_than_the_selection_is_painted_whole() {
    let mut model = new_empty_user_model();
    let source = Area {
        sheet: 0,
        row: 1,
        column: 1,
        width: 2,
        height: 2,
    };
    model.update_range_style(&source, "font.b", "true").unwrap();
    // B2 is the only italic cell of the source
    let b2 = Area {
        sheet: 0,
        row: 2,
        column: 2,
        width: 1,
        height: 1,
    };
    model.update_range_style(&b2, "font.i", "true").unwrap();

    model.set_selected_cell(5, 4).unwrap();
    model.paint_format(&source).unwrap();

    for (row, column, italic) in [(5, 4, false), (5, 5, false), (6, 4, false), (6, 5, true)] {
        let style = model.get_cell_style(0, row, column).unwrap();
        assert!(style.font.b);
        assert_eq!(style.font.i, italic);
    }
    assert_eq!(model.get_selected_view().range, [5, 4, 6, 5]);
}

#[test]
fn an_empty_source_is_an_error() {
    let mut model = new_empty_user_model();
    let source = Area {
        sheet: 0,
        row: 1,
        column: 1,
        width: 0,
        height: 1,
    };
    assert!(model.paint_format(&source).is_err());
}
