#![allow(clippy::unwrap_used)]

// Pasting cells copied in another application: `paste_external_clipboard`.
//
// The texts and number formats used here are the ones Excel puts in the
// clipboard (see the fixtures in webapp/IronCalc/tests/richClipboard).

use crate::expressions::types::Area;
use crate::test::user_model::util::new_empty_user_model;
use crate::types::{
    BorderItem, BorderStyle, CellType, Color, FontScheme, HorizontalAlignment, Link, MergedCell,
    Style, VerticalAlignment,
};
use crate::{
    ExternalAlignment, ExternalBorder, ExternalBorderItem, ExternalCellStyle, ExternalClipboard,
    ExternalClipboardCell, ExternalFill, ExternalFont, UserModel,
};

fn cell(row: i32, column: i32, text: &str) -> ExternalClipboardCell {
    ExternalClipboardCell {
        row,
        column,
        text: text.to_string(),
        style: None,
        link: None,
    }
}

fn formatted_cell(row: i32, column: i32, text: &str, num_fmt: &str) -> ExternalClipboardCell {
    ExternalClipboardCell {
        style: Some(ExternalCellStyle {
            num_fmt: Some(num_fmt.to_string()),
            ..Default::default()
        }),
        ..cell(row, column, text)
    }
}

fn styled_cell(
    row: i32,
    column: i32,
    text: &str,
    style: ExternalCellStyle,
) -> ExternalClipboardCell {
    ExternalClipboardCell {
        style: Some(style),
        ..cell(row, column, text)
    }
}

fn fill(color: &str) -> ExternalCellStyle {
    ExternalCellStyle {
        fill: Some(ExternalFill {
            color: color.to_string(),
        }),
        ..Default::default()
    }
}

fn clipboard(width: i32, height: i32, cells: Vec<ExternalClipboardCell>) -> ExternalClipboard {
    ExternalClipboard {
        width,
        height,
        cells,
        merges: vec![],
    }
}

fn merged(row: i32, column: i32, width: i32, height: i32) -> MergedCell {
    MergedCell {
        row,
        column,
        width,
        height,
    }
}

fn area(row: i32, column: i32, width: i32, height: i32) -> Area {
    Area {
        sheet: 0,
        row,
        column,
        width,
        height,
    }
}

fn value(model: &UserModel, row: i32, column: i32) -> String {
    model.get_formatted_cell_value(0, row, column).unwrap()
}

fn content(model: &UserModel, row: i32, column: i32) -> String {
    model.get_cell_content(0, row, column).unwrap()
}

fn cell_type(model: &UserModel, row: i32, column: i32) -> CellType {
    model.get_cell_type(0, row, column).unwrap()
}

fn style(model: &UserModel, row: i32, column: i32) -> Style {
    model.get_cell_style(0, row, column).unwrap()
}

fn rgb(color: &str) -> Color {
    Color::Rgb(color.to_string())
}

// Pastes a single cell in B2 of a new model
fn paste_one(cell: ExternalClipboardCell) -> UserModel<'static> {
    let mut model = new_empty_user_model();
    model.set_selected_cell(2, 2).unwrap();
    model
        .paste_external_clipboard(&clipboard(1, 1, vec![cell]))
        .unwrap();
    model
}

#[test]
fn texts_are_entered_like_user_input() {
    let model = paste_one(cell(0, 0, "10%"));
    assert_eq!(cell_type(&model, 2, 2), CellType::Number);
    assert_eq!(content(&model, 2, 2), "0.1");
    assert_eq!(value(&model, 2, 2), "10%");

    let model = paste_one(cell(0, 0, "100€"));
    assert_eq!(cell_type(&model, 2, 2), CellType::Number);
    assert_eq!(content(&model, 2, 2), "100");
    assert_eq!(value(&model, 2, 2), "100€");

    let model = paste_one(cell(0, 0, "TRUE"));
    assert_eq!(cell_type(&model, 2, 2), CellType::LogicalValue);

    let model = paste_one(cell(0, 0, "Hola"));
    assert_eq!(cell_type(&model, 2, 2), CellType::Text);
    assert_eq!(style(&model, 2, 2), Style::default());
}

#[test]
fn the_number_format_of_the_clipboard_wins() {
    // On its own "10%" gets the format the engine deduces from the text
    let model = paste_one(cell(0, 0, "10%"));
    assert_eq!(style(&model, 2, 2).num_fmt, "#,##0%");

    let model = paste_one(formatted_cell(0, 0, "10%", "0%"));
    assert_eq!(content(&model, 2, 2), "0.1");
    assert_eq!(style(&model, 2, 2).num_fmt, "0%");

    let num_fmt = "#,##0.000_);[Red]\\(#,##0.000\\)";
    let model = paste_one(formatted_cell(0, 0, "123,456.000", num_fmt));
    assert_eq!(cell_type(&model, 2, 2), CellType::Number);
    assert_eq!(content(&model, 2, 2), "123456");
    assert_eq!(style(&model, 2, 2).num_fmt, num_fmt);
}

#[test]
fn accounting_negative_numbers() {
    let num_fmt = "#,##0_);[Red]\\(#,##0\\)";
    let model = paste_one(formatted_cell(0, 0, "(123)", num_fmt));
    assert_eq!(cell_type(&model, 2, 2), CellType::Number);
    assert_eq!(content(&model, 2, 2), "-123");
    assert_eq!(value(&model, 2, 2), "(123)");
    assert_eq!(style(&model, 2, 2).num_fmt, num_fmt);

    // Excel for the web does not send the format
    let model = paste_one(cell(0, 0, "(1,234.50)"));
    assert_eq!(cell_type(&model, 2, 2), CellType::Number);
    assert_eq!(content(&model, 2, 2), "-1234.5");

    // Not a number: the text is kept as it is
    let model = paste_one(cell(0, 0, "(see note)"));
    assert_eq!(cell_type(&model, 2, 2), CellType::Text);
    assert_eq!(content(&model, 2, 2), "(see note)");
    assert_eq!(style(&model, 2, 2), Style::default());

    let model = paste_one(cell(0, 0, "(-5)"));
    assert_eq!(cell_type(&model, 2, 2), CellType::Text);
}

#[test]
fn text_format_keeps_the_text() {
    let model = paste_one(formatted_cell(0, 0, "007", "@"));
    assert_eq!(cell_type(&model, 2, 2), CellType::Text);
    assert_eq!(value(&model, 2, 2), "007");
    assert_eq!(style(&model, 2, 2).num_fmt, "@");

    let model = paste_one(formatted_cell(0, 0, "=1+1", "@"));
    assert_eq!(cell_type(&model, 2, 2), CellType::Text);
    assert_eq!(value(&model, 2, 2), "=1+1");
}

#[test]
fn styles() {
    let external = ExternalCellStyle {
        font: Some(ExternalFont {
            b: true,
            i: true,
            u: true,
            strike: true,
            sz: Some(20),
            color: Some("#FF0000".to_string()),
            name: Some("Calibri".to_string()),
        }),
        fill: Some(ExternalFill {
            color: "#FFFF00".to_string(),
        }),
        border: Some(ExternalBorder {
            top: Some(ExternalBorderItem {
                style: BorderStyle::MediumDashed,
                color: Some("#0000FF".to_string()),
            }),
            // no color: black
            bottom: Some(ExternalBorderItem {
                style: BorderStyle::Thick,
                color: None,
            }),
            ..Default::default()
        }),
        alignment: Some(ExternalAlignment {
            horizontal: Some("centerContinuous".to_string()),
            vertical: Some("center".to_string()),
            wrap_text: true,
        }),
        num_fmt: None,
    };
    let model = paste_one(styled_cell(0, 0, "Hola", external));
    let style = style(&model, 2, 2);
    assert!(style.font.b && style.font.i && style.font.u && style.font.strike);
    assert_eq!(style.font.sz, 20);
    assert_eq!(style.font.color, rgb("#FF0000"));
    assert_eq!(style.font.name, "Calibri");
    assert_eq!(style.font.scheme, FontScheme::None);
    assert_eq!(style.fill.color, rgb("#FFFF00"));
    assert_eq!(
        style.border.top,
        Some(BorderItem {
            style: BorderStyle::MediumDashed,
            color: rgb("#0000FF"),
        })
    );
    assert_eq!(
        style.border.bottom,
        Some(BorderItem {
            style: BorderStyle::Thick,
            color: rgb("#000000"),
        })
    );
    assert_eq!(style.border.left, None);
    assert_eq!(style.border.right, None);
    let alignment = style.alignment.unwrap();
    assert_eq!(alignment.horizontal, HorizontalAlignment::CenterContinuous);
    assert_eq!(alignment.vertical, VerticalAlignment::Center);
    assert!(alignment.wrap_text);
    assert_eq!(style.num_fmt, "general");
}

#[test]
fn values_we_do_not_understand_are_ignored() {
    let external = ExternalCellStyle {
        font: Some(ExternalFont {
            sz: Some(100_000),
            color: Some("red".to_string()),
            name: Some("  ".to_string()),
            ..Default::default()
        }),
        fill: Some(ExternalFill {
            color: "#F00".to_string(),
        }),
        alignment: Some(ExternalAlignment {
            horizontal: Some("start".to_string()),
            vertical: Some("baseline".to_string()),
            wrap_text: false,
        }),
        ..Default::default()
    };
    let model = paste_one(styled_cell(0, 0, "Hola", external));
    let mut expected = Style::default();
    expected.font.sz = 409;
    assert_eq!(style(&model, 2, 2), expected);
}

#[test]
fn clipboard_from_json() {
    // The shape the UI sends: optional members are just missing
    let clipboard: ExternalClipboard = serde_json::from_str(
        r##"{
            "width": 2,
            "height": 2,
            "cells": [
                {"row": 0, "column": 0, "text": "1"},
                {"row": 1, "column": 1, "text": "Mama", "style": {
                    "font": {"b": true, "color": "#FF0000"},
                    "fill": {"color": "#FFFF00"},
                    "border": {"bottom": {"style": "thin", "color": "#000000"}},
                    "alignment": {"horizontal": "center"}
                }},
                {"row": 0, "column": 1, "text": "", "style": {"fill": {"color": "#FCE4D6"}}}
            ],
            "merges": []
        }"##,
    )
    .unwrap();
    let mut model = new_empty_user_model();
    model.paste_external_clipboard(&clipboard).unwrap();
    assert_eq!(value(&model, 1, 1), "1");
    assert_eq!(value(&model, 2, 2), "Mama");
    let mama = style(&model, 2, 2);
    assert!(mama.font.b);
    assert_eq!(mama.font.color, rgb("#FF0000"));
    assert_eq!(mama.fill.color, rgb("#FFFF00"));
    assert_eq!(mama.border.bottom.unwrap().style, BorderStyle::Thin);
    assert_eq!(
        mama.alignment.unwrap().horizontal,
        HorizontalAlignment::Center
    );
    // a cell with a style and no text
    assert_eq!(value(&model, 1, 2), "");
    assert_eq!(style(&model, 1, 2).fill.color, rgb("#FCE4D6"));
}

#[test]
fn the_area_is_replaced_and_selected() {
    let mut model = new_empty_user_model();
    // Old content, style and link all over the target B2:C3 and next to it
    for (row, column) in [(2, 2), (2, 3), (3, 2), (3, 3), (4, 2), (2, 4)] {
        model.set_user_input(0, row, column, "old").unwrap();
        model
            .update_range_style(&area(row, column, 1, 1), "font.b", "true")
            .unwrap();
    }
    model.set_user_input(0, 3, 3, "www.example.com").unwrap();
    assert!(model.get_cell_link(0, 3, 3).unwrap().is_some());
    model.set_user_input(0, 1, 1, "=SUM(B2:C3)").unwrap();

    model.set_selected_cell(2, 2).unwrap();
    model
        .paste_external_clipboard(&clipboard(
            2,
            2,
            vec![
                cell(0, 0, "1"),
                styled_cell(1, 0, "", fill("#FCE4D6")),
                cell(1, 1, "2"),
            ],
        ))
        .unwrap();

    assert_eq!(value(&model, 2, 2), "1");
    assert_eq!(value(&model, 2, 3), "");
    assert_eq!(value(&model, 3, 2), "");
    assert_eq!(value(&model, 3, 3), "2");
    assert_eq!(value(&model, 1, 1), "3");
    // the old formatting is gone, also in the cells the clipboard does not list
    assert_eq!(style(&model, 2, 2), Style::default());
    assert_eq!(style(&model, 2, 3), Style::default());
    assert_eq!(style(&model, 3, 2).fill.color, rgb("#FCE4D6"));
    assert!(!style(&model, 3, 2).font.b);
    assert_eq!(model.get_cell_link(0, 3, 3).unwrap(), None);
    // the neighbours are untouched
    assert_eq!(value(&model, 4, 2), "old");
    assert!(style(&model, 4, 2).font.b);
    assert_eq!(value(&model, 2, 4), "old");
    assert_eq!(model.get_selected_view().range, [2, 2, 3, 3]);

    // a single undo restores everything
    model.undo().unwrap();
    for (row, column) in [(2, 2), (2, 3), (3, 2)] {
        assert_eq!(value(&model, row, column), "old");
        assert!(style(&model, row, column).font.b);
    }
    assert_eq!(value(&model, 3, 3), "www.example.com");
    assert!(model.get_cell_link(0, 3, 3).unwrap().is_some());
    assert_eq!(style(&model, 3, 2).fill.color, Color::None);
    assert_eq!(value(&model, 1, 1), "0");

    model.redo().unwrap();
    assert_eq!(value(&model, 2, 2), "1");
    assert_eq!(value(&model, 2, 3), "");
    assert_eq!(value(&model, 3, 3), "2");
    assert_eq!(style(&model, 2, 3), Style::default());
    assert_eq!(style(&model, 3, 2).fill.color, rgb("#FCE4D6"));
    assert_eq!(model.get_cell_link(0, 3, 3).unwrap(), None);
    assert_eq!(value(&model, 1, 1), "3");
}

#[test]
fn undo_and_redo_of_values_with_formats() {
    let num_fmt = "#,##0_);[Red]\\(#,##0\\)";
    let mut model = new_empty_user_model();
    model.set_selected_cell(2, 2).unwrap();
    let data = clipboard(
        2,
        2,
        vec![
            formatted_cell(0, 0, "(123)", num_fmt),
            formatted_cell(0, 1, "007", "@"),
            formatted_cell(1, 0, "10%", "0%"),
        ],
    );
    model.paste_external_clipboard(&data).unwrap();
    let check = |model: &UserModel| {
        assert_eq!(content(model, 2, 2), "-123");
        assert_eq!(value(model, 2, 2), "(123)");
        assert_eq!(cell_type(model, 2, 3), CellType::Text);
        assert_eq!(value(model, 2, 3), "007");
        assert_eq!(style(model, 2, 3).num_fmt, "@");
        assert_eq!(content(model, 3, 2), "0.1");
        assert_eq!(style(model, 3, 2).num_fmt, "0%");
    };
    check(&model);

    model.undo().unwrap();
    for (row, column) in [(2, 2), (2, 3), (3, 2)] {
        assert_eq!(content(&model, row, column), "");
        assert_eq!(style(&model, row, column), Style::default());
    }
    model.redo().unwrap();
    check(&model);
}

#[test]
fn links() {
    let mut model = new_empty_user_model();
    model.set_selected_cell(2, 2).unwrap();
    let data = clipboard(
        2,
        1,
        vec![
            ExternalClipboardCell {
                link: Some("https://www.ironcalc.com/".to_string()),
                ..cell(0, 0, "IronCalc")
            },
            // a text that is an URL is linked as if typed
            cell(0, 1, "https://example.com"),
        ],
    );
    model.paste_external_clipboard(&data).unwrap();
    let external = |target: &str| {
        Some(Link::External {
            target: target.to_string(),
            tooltip: None,
        })
    };
    assert_eq!(value(&model, 2, 2), "IronCalc");
    assert_eq!(
        model.get_cell_link(0, 2, 2).unwrap(),
        external("https://www.ironcalc.com/")
    );
    assert_eq!(
        model.get_cell_link(0, 2, 3).unwrap(),
        external("https://example.com")
    );

    model.undo().unwrap();
    assert_eq!(model.get_cell_link(0, 2, 2).unwrap(), None);
    assert_eq!(model.get_cell_link(0, 2, 3).unwrap(), None);
    assert_eq!(style(&model, 2, 3), Style::default());

    model.redo().unwrap();
    assert_eq!(
        model.get_cell_link(0, 2, 2).unwrap(),
        external("https://www.ironcalc.com/")
    );
    assert_eq!(
        model.get_cell_link(0, 2, 3).unwrap(),
        external("https://example.com")
    );
}

#[test]
fn merged_cells() {
    let mut model = new_empty_user_model();
    // An existing merge inside the target is replaced
    model.merge_cells(&area(2, 2, 2, 1)).unwrap();
    model.set_selected_cell(2, 2).unwrap();
    let mut data = clipboard(
        3,
        3,
        vec![
            cell(0, 0, "1"),
            styled_cell(1, 1, "merged", fill("#FFFF00")),
            cell(2, 0, "2"),
        ],
    );
    data.merges = vec![merged(1, 1, 2, 2)];
    model.paste_external_clipboard(&data).unwrap();
    assert_eq!(model.get_merged_cells(0).unwrap(), vec![merged(3, 3, 2, 2)]);
    assert_eq!(value(&model, 3, 3), "merged");
    assert_eq!(style(&model, 3, 3).fill.color, rgb("#FFFF00"));
    assert_eq!(value(&model, 2, 2), "1");

    model.undo().unwrap();
    assert_eq!(model.get_merged_cells(0).unwrap(), vec![merged(2, 2, 2, 1)]);
    assert_eq!(value(&model, 3, 3), "");

    model.redo().unwrap();
    assert_eq!(model.get_merged_cells(0).unwrap(), vec![merged(3, 3, 2, 2)]);
    assert_eq!(value(&model, 3, 3), "merged");
}

// The state the rejected pastes must leave alone
fn assert_unchanged(model: &UserModel) {
    assert_eq!(value(model, 2, 2), "old");
    assert!(style(model, 2, 2).font.b);
    assert_eq!(model.get_selected_view().range, [2, 2, 2, 2]);
}

fn model_with_old_cell<'a>() -> UserModel<'a> {
    let mut model = new_empty_user_model();
    model.set_user_input(0, 2, 2, "old").unwrap();
    model
        .update_range_style(&area(2, 2, 1, 1), "font.b", "true")
        .unwrap();
    model.set_selected_cell(2, 2).unwrap();
    model
}

#[test]
fn a_partially_covered_merged_cell_rejects_the_paste() {
    let mut model = model_with_old_cell();
    // C3:E3 sticks out of the target B2:C3
    model.merge_cells(&area(3, 3, 3, 1)).unwrap();
    model.set_selected_cell(2, 2).unwrap();
    let data = clipboard(2, 2, vec![cell(0, 0, "1"), cell(1, 1, "2")]);
    assert_eq!(
        model.paste_external_clipboard(&data),
        Err("Cannot paste: a merged cell partially overlaps the paste area".to_string())
    );
    assert_unchanged(&model);
    assert_eq!(model.get_merged_cells(0).unwrap(), vec![merged(3, 3, 3, 1)]);
    // the rejected paste is not in the history: this undoes the merge
    model.undo().unwrap();
    assert_eq!(model.get_merged_cells(0).unwrap(), vec![]);
}

#[test]
fn a_partially_covered_array_formula_rejects_the_paste() {
    let mut model = model_with_old_cell();
    // A merge inside the target, to check it survives the rejection
    model.merge_cells(&area(2, 3, 1, 2)).unwrap();
    // A static array formula in B4:B5, half of it in the target B2:C4
    model
        .set_user_array_formula(0, 4, 2, 1, 2, "=D1:D2")
        .unwrap();
    model.set_selected_cell(2, 2).unwrap();
    let data = clipboard(2, 3, vec![cell(0, 0, "1")]);
    assert_eq!(
        model.paste_external_clipboard(&data),
        Err("Cannot paste: the paste area contains part of an array formula".to_string())
    );
    assert_unchanged(&model);
    assert_eq!(model.get_merged_cells(0).unwrap(), vec![merged(2, 3, 1, 2)]);
}

#[test]
fn data_that_does_not_fit_rejects_the_paste() {
    let mut model = model_with_old_cell();
    let does_not_fit = Err("Cannot paste: the data does not fit in the sheet".to_string());
    assert_eq!(
        model.paste_external_clipboard(&clipboard(16_384, 1, vec![cell(0, 0, "1")])),
        does_not_fit
    );
    assert_eq!(
        model.paste_external_clipboard(&clipboard(1, i32::MAX, vec![cell(0, 0, "1")])),
        does_not_fit
    );
    assert_unchanged(&model);
}

#[test]
fn invalid_data_rejects_the_paste() {
    let mut model = model_with_old_cell();
    assert!(model
        .paste_external_clipboard(&clipboard(2, 2, vec![cell(0, 0, "1"), cell(2, 0, "2")]))
        .is_err());
    assert!(model
        .paste_external_clipboard(&clipboard(2, 2, vec![cell(0, -1, "1")]))
        .is_err());
    let mut data = clipboard(2, 2, vec![cell(0, 0, "1")]);
    data.merges = vec![merged(1, 1, 2, 1)];
    assert!(model.paste_external_clipboard(&data).is_err());
    assert_unchanged(&model);

    // an empty clipboard does nothing
    assert_eq!(
        model.paste_external_clipboard(&clipboard(0, 0, vec![])),
        Ok(())
    );
    assert_unchanged(&model);
}
