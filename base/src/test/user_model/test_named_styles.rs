#![allow(clippy::unwrap_used)]

use crate::constants::{LAST_COLUMN, LAST_ROW};
use crate::expressions::types::Area;
use crate::test::user_model::util::new_empty_user_model;
use crate::types::Color;
use crate::types::StyleIncludes;
use crate::UserModel;

#[test]
fn create_named_style() {
    let mut model = new_empty_user_model();
    let mut style = model.get_cell_style(0, 1, 1).unwrap();
    style.font.b = true;
    model
        .create_named_style("bold", &style, StyleIncludes::default())
        .unwrap();

    assert!(model.get_named_style_list().contains(&"bold".to_string()));
    assert!(model.get_named_style("bold").unwrap().font.b);

    // Duplicate name fails
    assert!(model
        .create_named_style("bold", &style, StyleIncludes::default())
        .is_err());
}

#[test]
fn create_named_style_undo_redo() {
    let mut model = new_empty_user_model();
    let mut style = model.get_cell_style(0, 1, 1).unwrap();
    style.font.b = true;
    model
        .create_named_style("bold", &style, StyleIncludes::default())
        .unwrap();
    assert!(model.get_named_style_list().contains(&"bold".to_string()));

    // Undo removes the named style
    model.undo().unwrap();
    assert!(!model.get_named_style_list().contains(&"bold".to_string()));

    // Redo restores it
    model.redo().unwrap();
    assert!(model.get_named_style_list().contains(&"bold".to_string()));
    assert!(model.get_named_style("bold").unwrap().font.b);
}

#[test]
fn delete_named_style() {
    let mut model = new_empty_user_model();
    let mut style = model.get_cell_style(0, 1, 1).unwrap();
    style.font.b = true;
    model
        .create_named_style("bold", &style, StyleIncludes::default())
        .unwrap();
    // Apply to a cell via the raw model API
    model.model.set_cell_style_by_name(0, 1, 1, "bold").unwrap();
    assert!(model.get_cell_style(0, 1, 1).unwrap().font.b);

    // Delete the named style
    model.delete_named_style("bold").unwrap();
    assert!(!model.get_named_style_list().contains(&"bold".to_string()));
    // Cell retains its formatting after the named style is deleted
    assert!(model.get_cell_style(0, 1, 1).unwrap().font.b);

    // Built-in "normal" cannot be deleted
    assert!(model.delete_named_style("normal").is_err());
    // Non-existent style fails
    assert!(model.delete_named_style("nonexistent").is_err());
}

#[test]
fn delete_named_style_undo_redo() {
    let mut model = new_empty_user_model();
    let mut style = model.get_cell_style(0, 1, 1).unwrap();
    style.font.b = true;
    model
        .create_named_style("bold", &style, StyleIncludes::default())
        .unwrap();
    model.delete_named_style("bold").unwrap();
    assert!(!model.get_named_style_list().contains(&"bold".to_string()));

    // Undo restores the named style
    model.undo().unwrap();
    assert!(model.get_named_style_list().contains(&"bold".to_string()));
    assert!(model.get_named_style("bold").unwrap().font.b);

    // Redo deletes it again
    model.redo().unwrap();
    assert!(!model.get_named_style_list().contains(&"bold".to_string()));
}

#[test]
fn update_named_style_updates_cells() {
    let mut model = new_empty_user_model();
    let mut style = model.get_cell_style(0, 1, 1).unwrap();
    style.font.b = true;
    model
        .create_named_style("bold", &style, StyleIncludes::default())
        .unwrap();

    // Apply the named style to A1 by setting the style directly
    model.model.set_cell_style_by_name(0, 1, 1, "bold").unwrap();
    model.model.set_cell_style_by_name(0, 2, 1, "bold").unwrap();

    // Update the style to also be italic
    let mut new_style = model.get_named_style("bold").unwrap();
    new_style.font.i = true;
    model
        .update_named_style("bold", "bold", &new_style, StyleIncludes::default())
        .unwrap();

    // Both cells should reflect the new formatting
    assert!(model.get_cell_style(0, 1, 1).unwrap().font.i);
    assert!(model.get_cell_style(0, 2, 1).unwrap().font.i);
    assert!(model.get_named_style("bold").unwrap().font.i);
}

#[test]
fn update_named_style_undo_redo() {
    let mut model = new_empty_user_model();
    let mut style = model.get_cell_style(0, 1, 1).unwrap();
    style.font.b = true;
    model
        .create_named_style("bold", &style, StyleIncludes::default())
        .unwrap();
    model.model.set_cell_style_by_name(0, 1, 1, "bold").unwrap();

    let mut new_style = model.get_named_style("bold").unwrap();
    new_style.font.i = true;
    model
        .update_named_style("bold", "bold", &new_style, StyleIncludes::default())
        .unwrap();

    assert!(model.get_cell_style(0, 1, 1).unwrap().font.i);

    // Undo: cell should lose the italic
    model.undo().unwrap();
    assert!(!model.get_cell_style(0, 1, 1).unwrap().font.i);
    assert!(!model.get_named_style("bold").unwrap().font.i);

    // Redo: cell gets italic back
    model.redo().unwrap();
    assert!(model.get_cell_style(0, 1, 1).unwrap().font.i);
    assert!(model.get_named_style("bold").unwrap().font.i);
}

#[test]
fn update_named_style_rename() {
    let mut model = new_empty_user_model();
    let mut style = model.get_cell_style(0, 1, 1).unwrap();
    style.font.b = true;
    model
        .create_named_style("bold", &style, StyleIncludes::default())
        .unwrap();

    // Rename without changing the style
    model
        .update_named_style("bold", "bold2", &style, StyleIncludes::default())
        .unwrap();
    assert!(!model.get_named_style_list().contains(&"bold".to_string()));
    assert!(model.get_named_style_list().contains(&"bold2".to_string()));

    // Undo restores original name
    model.undo().unwrap();
    assert!(model.get_named_style_list().contains(&"bold".to_string()));
    assert!(!model.get_named_style_list().contains(&"bold2".to_string()));

    // Redo renames again
    model.redo().unwrap();
    assert!(model.get_named_style_list().contains(&"bold2".to_string()));
}

#[test]
fn update_named_style_rejects_builtin() {
    let mut model = new_empty_user_model();
    let style = model.get_cell_style(0, 1, 1).unwrap();
    assert!(model
        .update_named_style("normal", "normal", &style, StyleIncludes::default())
        .is_err());
    assert!(model.delete_named_style("normal").is_err());
}

#[test]
fn apply_named_style_with_invalid_xf_id_errors() {
    // A malformed workbook can contain a cellStyles entry pointing at a
    // non-existent cellStyleXfs record. Applying it must surface that error,
    // not fall back to the builtin styles.
    let mut model = new_empty_user_model();
    model
        .model
        .workbook
        .styles
        .cell_styles
        .push(crate::types::CellStyles {
            name: "corrupt".to_string(),
            xf_id: 999,
            builtin_id: None,
        });
    let err = model.on_apply_named_style("corrupt").unwrap_err();
    assert!(err.contains("invalid xf id"), "unexpected error: {err}");
    // Nothing was added or applied
    assert!(!model.get_cell_style(0, 1, 1).unwrap().font.b);
    assert!(!model.can_undo());
}

#[test]
fn apply_partial_named_style_honors_includes() {
    use crate::types::Style;
    let mut model = new_empty_user_model();
    model.set_user_input(0, 1, 1, "0.5").unwrap();
    // A1 is bold
    let mut bold = model.get_cell_style(0, 1, 1).unwrap();
    bold.font.b = true;
    model.model.set_cell_style(0, 1, 1, &bold).unwrap();

    // "my percent" includes only the number format
    let percent = Style {
        num_fmt: "0%".to_string(),
        ..Default::default()
    };
    let includes = StyleIncludes {
        number_format: true,
        font: false,
        fill: false,
        border: false,
        alignment: false,
        protection: false,
    };
    model
        .create_named_style("my percent", &percent, includes)
        .unwrap();

    // Apply to the default selection (A1)
    model.on_apply_named_style("my percent").unwrap();
    let a1 = model.get_cell_style(0, 1, 1).unwrap();
    assert_eq!(a1.num_fmt, "0%");
    assert!(a1.font.b, "excluded category must keep the cell's format");

    // Undo restores the previous format
    model.undo().unwrap();
    let a1 = model.get_cell_style(0, 1, 1).unwrap();
    assert_eq!(a1.num_fmt, "general");
    assert!(a1.font.b);

    // Redo merges again
    model.redo().unwrap();
    let a1 = model.get_cell_style(0, 1, 1).unwrap();
    assert_eq!(a1.num_fmt, "0%");
    assert!(a1.font.b);
}

#[test]
fn update_named_style_includes_undo_redo() {
    use crate::types::Style;
    let mut model = new_empty_user_model();
    let percent = Style {
        num_fmt: "0%".to_string(),
        ..Default::default()
    };
    let partial = StyleIncludes {
        number_format: true,
        font: false,
        fill: false,
        border: false,
        alignment: false,
        protection: false,
    };
    model.create_named_style("pct", &percent, partial).unwrap();

    // Update the includes to a full style
    model
        .update_named_style("pct", "pct", &percent, StyleIncludes::default())
        .unwrap();
    assert_eq!(
        model.get_named_style_includes("pct").unwrap(),
        StyleIncludes::default()
    );

    // Undo restores the partial includes
    model.undo().unwrap();
    assert_eq!(model.get_named_style_includes("pct").unwrap(), partial);

    // Redo makes it full again
    model.redo().unwrap();
    assert_eq!(
        model.get_named_style_includes("pct").unwrap(),
        StyleIncludes::default()
    );
}

#[test]
fn builtin_percent_keeps_cell_font() {
    // Excel's "Percent" includes only the number format: applying it must not
    // touch the cell's font.
    let mut model = new_empty_user_model();
    model.set_user_input(0, 1, 1, "0.5").unwrap();
    let mut bold = model.get_cell_style(0, 1, 1).unwrap();
    bold.font.b = true;
    model.model.set_cell_style(0, 1, 1, &bold).unwrap();

    model.on_apply_named_style("Percent").unwrap();
    let a1 = model.get_cell_style(0, 1, 1).unwrap();
    assert_eq!(a1.num_fmt, "0%");
    assert!(a1.font.b, "Percent must not touch the font");

    // The materialized record carries Excel's flags
    let styles = &model.model.workbook.styles;
    let xf_id = styles.get_xf_id_by_name("Percent").unwrap();
    let record = &styles.cell_style_xfs[xf_id as usize];
    assert!(record.apply_number_format);
    assert!(!record.apply_font);
    assert!(!record.apply_fill);
    assert!(!record.apply_border);
    assert!(!record.apply_alignment);
    assert!(!record.apply_protection);
}

#[test]
fn builtin_good_stamps_font_keeps_number_format() {
    // Excel's "Good" includes font and fill: applying it replaces the cell's
    // font but keeps the cell's number format.
    let mut model = new_empty_user_model();
    model.set_user_input(0, 1, 1, "0.5").unwrap();
    let mut style = model.get_cell_style(0, 1, 1).unwrap();
    style.font.b = true;
    style.num_fmt = "0.00".to_string();
    model.model.set_cell_style(0, 1, 1, &style).unwrap();

    model.on_apply_named_style("Good").unwrap();
    let a1 = model.get_cell_style(0, 1, 1).unwrap();
    assert_eq!(a1.num_fmt, "0.00", "number format is not part of Good");
    assert!(
        !a1.font.b,
        "the font IS part of Good and replaces the cell's"
    );
    assert_eq!(a1.font.color, Color::Rgb("#006100".to_string()));
    assert_eq!(a1.fill.color, Color::Rgb("#C6EFCE".to_string()));
}

#[test]
fn get_named_style_list_includes_default() {
    let model = new_empty_user_model();
    let list = model.get_named_style_list();
    // Default model has "normal"
    assert!(list.iter().any(|n| n.eq_ignore_ascii_case("normal")));
}

#[test]
fn apply_builtin_named_style_lazy_adds_to_model() {
    let mut model = new_empty_user_model();

    // Fresh model has only "normal" — no builtin styles pre-loaded
    let initial_list = model.get_named_style_list();
    assert_eq!(initial_list, vec!["normal".to_string()]);
    assert!(!initial_list.contains(&"Calculation".to_string()));

    // Apply the "Calculation" builtin to the default selection (A1)
    model.on_apply_named_style("Calculation").unwrap();

    // "Calculation" is now in the model, and nothing else was added
    let list = model.get_named_style_list();
    assert_eq!(list.len(), 2);
    assert!(list.contains(&"Calculation".to_string()));

    // The cell A1 carries the correct Calculation properties
    let style = model.get_cell_style(0, 1, 1).unwrap();
    assert!(style.font.b);
    assert_eq!(style.font.color, Color::Rgb("#FA7D00".to_string()));
    assert_eq!(style.fill.color, Color::Rgb("#F2F2F2".to_string()));

    // Applying again does not add a duplicate entry
    model.on_apply_named_style("Calculation").unwrap();
    assert_eq!(model.get_named_style_list().len(), 2);
}

#[test]
fn apply_and_update_named_style_full_undo_redo() {
    let mut model = new_empty_user_model();

    // 1. Write "Hola" in D9
    model.set_user_input(0, 9, 4, "Hola").unwrap();

    // 2. Create a new named style
    let mut style = model.get_cell_style(0, 9, 4).unwrap();
    style.font.b = true;
    model
        .create_named_style("greeting", &style, StyleIncludes::default())
        .unwrap();

    // 3. Apply it to D9
    model.set_selected_cell(9, 4).unwrap();
    model.set_selected_range(9, 4, 9, 4).unwrap();
    model.on_apply_named_style("greeting").unwrap();
    assert!(model.get_cell_style(0, 9, 4).unwrap().font.b);

    // 4. Update the style with a text color
    let red = Color::Rgb("#FF0000".to_string());
    let mut new_style = model.get_named_style("greeting").unwrap();
    new_style.font.color = red.clone();
    model
        .update_named_style("greeting", "greeting", &new_style, StyleIncludes::default())
        .unwrap();
    assert_eq!(model.get_cell_style(0, 9, 4).unwrap().font.color, red);

    // 5. Undo everything
    while model.can_undo() {
        model.undo().unwrap();
    }
    assert_eq!(model.get_cell_content(0, 9, 4).unwrap(), "");
    assert!(!model
        .get_named_style_list()
        .contains(&"greeting".to_string()));

    // 6. Redo everything
    while model.can_redo() {
        model.redo().unwrap();
    }

    // D9 must show the style as of step 4 (red text), not as of step 3
    assert_eq!(model.get_cell_content(0, 9, 4).unwrap(), "Hola");
    assert_eq!(model.get_named_style("greeting").unwrap().font.color, red);
    let d9 = model.get_cell_style(0, 9, 4).unwrap();
    assert!(d9.font.b);
    assert_eq!(d9.font.color, red);
}

#[test]
fn apply_builtin_named_style_undo_redo() {
    let mut model = new_empty_user_model();

    model.on_apply_named_style("Calculation").unwrap();
    assert!(model
        .get_named_style_list()
        .contains(&"Calculation".to_string()));
    assert!(model.get_cell_style(0, 1, 1).unwrap().font.b);

    // Undo removes both the style application and the lazy-added named style
    model.undo().unwrap();
    assert!(!model
        .get_named_style_list()
        .contains(&"Calculation".to_string()));
    assert!(!model.get_cell_style(0, 1, 1).unwrap().font.b);

    // Redo restores it
    model.redo().unwrap();
    assert!(model
        .get_named_style_list()
        .contains(&"Calculation".to_string()));
    assert!(model.get_cell_style(0, 1, 1).unwrap().font.b);
}

fn color(rgb: &str) -> Color {
    Color::Rgb(rgb.to_string())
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

// A model with a named style "colored" that has a blue fill
fn new_model_with_blue_style() -> UserModel<'static> {
    let mut model = new_empty_user_model();
    let mut style = model.get_cell_style(0, 1, 1).unwrap();
    style.fill.color = color("#0000FF");
    model
        .create_named_style("colored", &style, StyleIncludes::default())
        .unwrap();
    model
}

fn apply_colored(model: &mut UserModel, row: i32, column: i32) {
    model.set_selected_cell(row, column).unwrap();
    model.set_selected_range(row, column, row, column).unwrap();
    model.on_apply_named_style("colored").unwrap();
}

fn set_colored_fill(model: &mut UserModel, rgb: &str) {
    let mut style = model.get_named_style("colored").unwrap();
    style.fill.color = color(rgb);
    model
        .update_named_style("colored", "colored", &style, StyleIncludes::default())
        .unwrap();
}

#[test]
fn formatted_cell_still_follows_its_named_style() {
    let mut model = new_model_with_blue_style();
    apply_colored(&mut model, 1, 1);
    model
        .update_range_style(&area(1, 1, 1, 1), "font.b", "true")
        .unwrap();

    set_colored_fill(&mut model, "#00FF00");

    let style = model.get_cell_style(0, 1, 1).unwrap();
    assert_eq!(style.fill.color, color("#00FF00"));
    assert!(style.font.b);
}

#[test]
fn formatted_cell_keeps_what_it_changed() {
    let mut model = new_model_with_blue_style();
    apply_colored(&mut model, 1, 1);
    model
        .update_range_style(&area(1, 1, 1, 1), "fill.color", "#FF0000")
        .unwrap();

    // The fill is the cell's own, the font is still the style's
    let mut style = model.get_named_style("colored").unwrap();
    style.fill.color = color("#00FF00");
    style.font.i = true;
    model
        .update_named_style("colored", "colored", &style, StyleIncludes::default())
        .unwrap();

    let style = model.get_cell_style(0, 1, 1).unwrap();
    assert_eq!(style.fill.color, color("#FF0000"));
    assert!(style.font.i);
}

#[test]
fn undoing_a_format_gives_the_category_back_to_the_named_style() {
    let mut model = new_model_with_blue_style();
    apply_colored(&mut model, 1, 1);
    model
        .update_range_style(&area(1, 1, 1, 1), "fill.color", "#FF0000")
        .unwrap();
    model.undo().unwrap();
    assert_eq!(
        model.get_cell_style(0, 1, 1).unwrap().fill.color,
        color("#0000FF")
    );

    set_colored_fill(&mut model, "#00FF00");
    assert_eq!(
        model.get_cell_style(0, 1, 1).unwrap().fill.color,
        color("#00FF00")
    );
}

#[test]
fn typed_input_keeps_the_named_style() {
    let mut model = new_model_with_blue_style();
    apply_colored(&mut model, 1, 1);
    apply_colored(&mut model, 2, 1);
    // A percentage changes the number format, an apostrophe the quote prefix
    model.set_user_input(0, 1, 1, "10%").unwrap();
    model.set_user_input(0, 2, 1, "'001").unwrap();

    set_colored_fill(&mut model, "#00FF00");

    let style = model.get_cell_style(0, 1, 1).unwrap();
    assert_eq!(style.fill.color, color("#00FF00"));
    assert_eq!(style.num_fmt, "#,##0%");
    let style = model.get_cell_style(0, 2, 1).unwrap();
    assert_eq!(style.fill.color, color("#00FF00"));
    assert!(style.quote_prefix);
}

#[test]
fn formatted_row_and_column_still_follow_their_named_style() {
    let mut model = new_model_with_blue_style();
    model.model.set_sheet_row_style(0, 3, "colored").unwrap();
    model.model.set_sheet_column_style(0, 5, "colored").unwrap();
    model
        .update_range_style(&area(3, 1, LAST_COLUMN, 1), "font.b", "true")
        .unwrap();
    model
        .update_range_style(&area(1, 5, 1, LAST_ROW), "font.b", "true")
        .unwrap();

    set_colored_fill(&mut model, "#00FF00");

    // A cell in the row, and a cell in the column
    for (row, column) in [(3, 2), (8, 5)] {
        let style = model.get_cell_style(0, row, column).unwrap();
        assert_eq!(style.fill.color, color("#00FF00"));
        assert!(style.font.b);
    }
}

#[test]
fn cell_without_a_named_style_owns_what_it_changes() {
    let mut model = new_empty_user_model();
    model
        .update_range_style(&area(1, 1, 1, 1), "font.b", "true")
        .unwrap();

    let styles = &model.model.workbook.styles;
    let index = model.model.workbook.worksheet(0).unwrap().get_style(1, 1);
    let cell_xf = &styles.cell_xfs[index as usize];
    assert_eq!(cell_xf.xf_id, 0);
    assert!(cell_xf.apply_font);
    assert!(!cell_xf.apply_fill);

    // Removing the format gives back the default style
    model
        .update_range_style(&area(1, 1, 1, 1), "font.b", "false")
        .unwrap();
    let index = model.model.workbook.worksheet(0).unwrap().get_style(1, 1);
    assert_eq!(index, 0);
}

// Changes the fill and the font of "colored"
fn restyle_colored(model: &mut UserModel) {
    let mut style = model.get_named_style("colored").unwrap();
    style.fill.color = color("#00FF00");
    style.font.i = true;
    model
        .update_named_style("colored", "colored", &style, StyleIncludes::default())
        .unwrap();
}

// Whether the cell took the changes of `restyle_colored`
fn follows_colored(model: &UserModel, row: i32, column: i32) -> bool {
    let style = model.get_cell_style(0, row, column).unwrap();
    let fill = style.fill.color == color("#00FF00");
    // a cell follows the whole style or nothing of it
    assert_eq!(fill, style.font.i, "cell ({row}, {column})");
    fill
}

fn copy_and_paste(model: &mut UserModel, source: (i32, i32), target: (i32, i32)) {
    model.set_selected_cell(source.0, source.1).unwrap();
    model
        .set_selected_range(source.0, source.1, source.0, source.1)
        .unwrap();
    let clipboard = model.copy_to_clipboard().unwrap();
    model.set_selected_cell(target.0, target.1).unwrap();
    model
        .set_selected_range(target.0, target.1, target.0, target.1)
        .unwrap();
    model
        .paste_from_clipboard(0, clipboard.range, &clipboard.data, false)
        .unwrap();
}

#[test]
fn undo_apply_named_style_gives_back_the_previous_one() {
    let mut model = new_model_with_blue_style();
    let mut style = model.get_cell_style(0, 1, 1).unwrap();
    style.font.b = true;
    model
        .create_named_style("other", &style, StyleIncludes::default())
        .unwrap();
    // A2 goes from "normal" to "colored" and then to "other", A1 to "colored"
    apply_colored(&mut model, 2, 1);
    model.on_apply_named_style("other").unwrap();
    apply_colored(&mut model, 1, 1);
    for _ in 0..2 {
        // A1 is back to "normal" and A2 to "colored"
        model.undo().unwrap();
        model.undo().unwrap();
        assert!(!model.get_cell_style(0, 2, 1).unwrap().font.b);
        model.redo().unwrap();
        model.redo().unwrap();
        assert!(model.get_cell_style(0, 2, 1).unwrap().font.b);
    }
    model.undo().unwrap();
    model.undo().unwrap();

    restyle_colored(&mut model);
    assert!(!follows_colored(&model, 1, 1));
    assert!(follows_colored(&model, 2, 1));
}

#[test]
fn autofill_carries_the_named_style() {
    let mut model = new_model_with_blue_style();
    apply_colored(&mut model, 1, 1);
    model.auto_fill_rows(&area(1, 1, 1, 1), 3).unwrap();
    model.auto_fill_columns(&area(1, 1, 1, 1), 3).unwrap();
    model.undo().unwrap();
    model.redo().unwrap();

    restyle_colored(&mut model);
    for (row, column) in [(2, 1), (3, 1), (1, 2), (1, 3)] {
        assert!(follows_colored(&model, row, column));
    }
}

#[test]
fn undo_autofill_gives_back_the_previous_named_style() {
    let mut model = new_model_with_blue_style();
    apply_colored(&mut model, 2, 1);
    // A1 has no named style and fills A2
    model.auto_fill_rows(&area(1, 1, 1, 1), 2).unwrap();
    model.undo().unwrap();

    restyle_colored(&mut model);
    assert!(follows_colored(&model, 2, 1));
}

#[test]
fn paste_carries_the_named_style() {
    let mut model = new_model_with_blue_style();
    apply_colored(&mut model, 1, 1);
    copy_and_paste(&mut model, (1, 1), (1, 3));
    model.undo().unwrap();
    model.redo().unwrap();

    restyle_colored(&mut model);
    assert!(follows_colored(&model, 1, 3));
}

#[test]
fn paste_replaces_the_named_style() {
    let mut model = new_model_with_blue_style();
    apply_colored(&mut model, 1, 3);
    // A1 has no named style
    model.set_user_input(0, 1, 1, "Hello").unwrap();
    copy_and_paste(&mut model, (1, 1), (1, 3));

    let mut copy = new_empty_user_model();
    copy.apply_external_diffs(&model.flush_send_queue())
        .unwrap();

    restyle_colored(&mut model);
    assert!(!follows_colored(&model, 1, 3));
    restyle_colored(&mut copy);
    assert!(!follows_colored(&copy, 1, 3));

    // The undo gives it back
    model.undo().unwrap();
    model.undo().unwrap();
    restyle_colored(&mut model);
    assert!(follows_colored(&model, 1, 3));
}

#[test]
fn undo_clear_formatting_gives_back_the_named_style() {
    let mut model = new_model_with_blue_style();
    apply_colored(&mut model, 1, 1);
    apply_colored(&mut model, 2, 1);
    model.set_user_input(0, 2, 1, "Hello").unwrap();
    model.range_clear_formatting(&area(1, 1, 1, 1)).unwrap();
    model.range_clear_all(&area(2, 1, 1, 1)).unwrap();
    model.undo().unwrap();
    model.undo().unwrap();

    restyle_colored(&mut model);
    assert!(follows_colored(&model, 1, 1));
    assert!(follows_colored(&model, 2, 1));
}

#[test]
fn named_styles_of_cells_reach_other_users() {
    let mut model = new_empty_user_model();
    let mut copy = new_empty_user_model();
    let mut style = model.get_cell_style(0, 1, 1).unwrap();
    style.fill.color = color("#0000FF");
    model
        .create_named_style("colored", &style, StyleIncludes::default())
        .unwrap();

    apply_colored(&mut model, 1, 1);
    // autofill to A2, paste in C1, merge E1:F2
    model.auto_fill_rows(&area(1, 1, 1, 1), 2).unwrap();
    copy_and_paste(&mut model, (1, 1), (1, 3));
    apply_colored(&mut model, 1, 5);
    model.merge_cells(&area(1, 5, 2, 2)).unwrap();
    // G1 gets the style, and then loses it
    apply_colored(&mut model, 1, 7);
    model.undo().unwrap();
    // H1 loses it with its format
    apply_colored(&mut model, 1, 8);
    model.range_clear_formatting(&area(1, 8, 1, 1)).unwrap();

    copy.apply_external_diffs(&model.flush_send_queue())
        .unwrap();

    for model in [&mut model, &mut copy] {
        restyle_colored(model);
        for (row, column) in [(1, 1), (2, 1), (1, 3), (1, 5), (2, 6)] {
            assert!(
                follows_colored(model, row, column),
                "cell ({row}, {column})"
            );
        }
        assert!(!follows_colored(model, 1, 7));
        assert!(!follows_colored(model, 1, 8));
    }
}

#[test]
fn format_painter_carries_the_named_style() {
    let mut model = new_model_with_blue_style();
    apply_colored(&mut model, 1, 1);
    model
        .update_range_style(&area(1, 1, 1, 1), "num_fmt", "0.00")
        .unwrap();
    // E1 is based on "colored" and gets the format of a cell that is not
    apply_colored(&mut model, 1, 5);

    // paint C1:C2 with A1, and E1 with A2
    model.set_selected_cell(1, 3).unwrap();
    model.set_selected_range(1, 3, 2, 3).unwrap();
    model.paint_format(&area(1, 1, 1, 1)).unwrap();
    model.set_selected_cell(1, 5).unwrap();
    model.set_selected_range(1, 5, 1, 5).unwrap();
    model.paint_format(&area(2, 1, 1, 1)).unwrap();
    model.undo().unwrap();
    model.undo().unwrap();
    model.redo().unwrap();
    model.redo().unwrap();

    let mut copy = new_empty_user_model();
    copy.apply_external_diffs(&model.flush_send_queue())
        .unwrap();

    for model in [&mut model, &mut copy] {
        restyle_colored(model);
        for row in [1, 2] {
            assert!(follows_colored(model, row, 3));
            assert_eq!(model.get_cell_style(0, row, 3).unwrap().num_fmt, "0.00");
        }
        assert!(!follows_colored(model, 1, 5));
    }

    // Undoing gives back the named styles the cells had
    model.undo().unwrap();
    model.undo().unwrap();
    model.undo().unwrap();
    restyle_colored(&mut model);
    assert!(!follows_colored(&model, 1, 3));
    assert!(follows_colored(&model, 1, 5));
}

#[test]
fn undo_clear_formatting_gives_back_the_named_style_of_rows_and_columns() {
    let mut model = new_model_with_blue_style();
    let mut copy = new_model_with_blue_style();
    // Row 3 and column E are based on "colored" in both models
    for model in [&mut model, &mut copy] {
        model.model.set_sheet_row_style(0, 3, "colored").unwrap();
        model.model.set_sheet_column_style(0, 5, "colored").unwrap();
        // drop the diffs that created the named style
        model.flush_send_queue();
    }
    // The row also has a format of its own
    model
        .update_range_style(&area(3, 1, LAST_COLUMN, 1), "num_fmt", "0.00")
        .unwrap();

    model
        .range_clear_formatting(&area(3, 1, LAST_COLUMN, 1))
        .unwrap();
    model
        .range_clear_formatting(&area(1, 5, 1, LAST_ROW))
        .unwrap();
    assert_eq!(model.get_cell_style(0, 3, 2).unwrap().num_fmt, "general");
    model.undo().unwrap();
    model.undo().unwrap();
    model.redo().unwrap();
    model.redo().unwrap();
    model.undo().unwrap();
    model.undo().unwrap();

    copy.apply_external_diffs(&model.flush_send_queue())
        .unwrap();

    for model in [&mut model, &mut copy] {
        restyle_colored(model);
        // A cell in the row, and a cell in the column
        assert!(follows_colored(model, 3, 2));
        assert!(follows_colored(model, 8, 5));
        assert_eq!(model.get_cell_style(0, 3, 2).unwrap().num_fmt, "0.00");
    }
}

#[test]
fn clear_formatting_takes_the_named_style_of_rows_and_columns() {
    let mut model = new_model_with_blue_style();
    model.model.set_sheet_row_style(0, 3, "colored").unwrap();
    model.model.set_sheet_column_style(0, 5, "colored").unwrap();
    model
        .range_clear_formatting(&area(3, 1, LAST_COLUMN, 1))
        .unwrap();
    model
        .range_clear_formatting(&area(1, 5, 1, LAST_ROW))
        .unwrap();

    restyle_colored(&mut model);
    assert!(!follows_colored(&model, 3, 2));
    assert!(!follows_colored(&model, 8, 5));
}

fn full_column(column: i32) -> Area {
    area(1, column, 1, LAST_ROW)
}

fn full_row(row: i32) -> Area {
    area(row, 1, LAST_COLUMN, 1)
}

fn apply_colored_to_range(model: &mut UserModel, range: [i32; 4]) {
    model.set_selected_cell(range[0], range[1]).unwrap();
    model
        .set_selected_range(range[0], range[1], range[2], range[3])
        .unwrap();
    model.on_apply_named_style("colored").unwrap();
}

#[test]
fn apply_named_style_to_whole_columns() {
    let mut model = new_model_with_blue_style();
    // C2 has content and is bold, row 5 has a format
    model.set_user_input(0, 2, 3, "Hello").unwrap();
    model
        .update_range_style(&area(2, 3, 1, 1), "font.b", "true")
        .unwrap();
    model
        .update_range_style(&full_row(5), "num_fmt", "0.00")
        .unwrap();

    // columns C and D
    apply_colored_to_range(&mut model, [1, 3, LAST_ROW, 4]);

    // Only the cells that need a style of their own have one:
    // C2, and C5 and D5 where the columns cross the row
    let worksheet = model.model.workbook.worksheet(0).unwrap();
    assert_eq!(worksheet.sheet_data.rows(), vec![2, 5]);
    assert_eq!(worksheet.sheet_data.columns_in_row(5), vec![3, 4]);

    let blue = color("#0000FF");
    for (row, column) in [(1, 3), (2, 3), (5, 3), (5, 4), (1000, 4)] {
        assert_eq!(
            model.get_cell_style(0, row, column).unwrap().fill.color,
            blue
        );
    }
    // the named style includes the font
    assert!(!model.get_cell_style(0, 2, 3).unwrap().font.b);
    // and the number format
    assert_eq!(model.get_cell_style(0, 5, 3).unwrap().num_fmt, "general");
    // The rest of the row is as it was
    let style = model.get_cell_style(0, 5, 5).unwrap();
    assert_eq!(style.num_fmt, "0.00");
    assert_ne!(style.fill.color, blue);

    model.undo().unwrap();
    for (row, column) in [(1, 3), (2, 3), (5, 3), (5, 4), (1000, 4)] {
        assert_ne!(
            model.get_cell_style(0, row, column).unwrap().fill.color,
            blue
        );
    }
    assert!(model.get_cell_style(0, 2, 3).unwrap().font.b);
    assert_eq!(model.get_cell_style(0, 5, 3).unwrap().num_fmt, "0.00");
    model.redo().unwrap();

    let mut copy = new_empty_user_model();
    copy.apply_external_diffs(&model.flush_send_queue())
        .unwrap();

    for model in [&mut model, &mut copy] {
        restyle_colored(model);
        for (row, column) in [(1, 3), (5, 3), (5, 4), (1000, 4)] {
            assert!(follows_colored(model, row, column));
        }
        assert!(follows_colored(model, 2, 3));
        assert!(!follows_colored(model, 5, 5));
    }

    // Undoing gives the columns back the named style they had
    model.undo().unwrap();
    model.undo().unwrap();
    restyle_colored(&mut model);
    assert!(!follows_colored(&model, 1, 3));
    assert!(!follows_colored(&model, 5, 4));
}

#[test]
fn apply_named_style_to_whole_rows() {
    let mut model = new_model_with_blue_style();
    // B3 has content and is bold, column E has a format
    model.set_user_input(0, 3, 2, "Hello").unwrap();
    model
        .update_range_style(&area(3, 2, 1, 1), "font.b", "true")
        .unwrap();
    model
        .update_range_style(&full_column(5), "num_fmt", "0.00")
        .unwrap();

    // rows 3 and 4
    apply_colored_to_range(&mut model, [3, 1, 4, LAST_COLUMN]);

    // Only the cells that need a style of their own have one:
    // B3, and E3 and E4 where the rows cross the column
    let worksheet = model.model.workbook.worksheet(0).unwrap();
    assert_eq!(worksheet.sheet_data.rows(), vec![3, 4]);
    assert_eq!(worksheet.sheet_data.columns_in_row(3), vec![2, 5]);
    assert_eq!(worksheet.sheet_data.columns_in_row(4), vec![5]);

    let blue = color("#0000FF");
    for (row, column) in [(3, 1), (3, 2), (3, 5), (4, 5), (4, 1000)] {
        assert_eq!(
            model.get_cell_style(0, row, column).unwrap().fill.color,
            blue
        );
    }
    // the named style includes the font
    assert!(!model.get_cell_style(0, 3, 2).unwrap().font.b);
    // and the number format
    assert_eq!(model.get_cell_style(0, 3, 5).unwrap().num_fmt, "general");
    // The rest of the column is as it was
    let style = model.get_cell_style(0, 5, 5).unwrap();
    assert_eq!(style.num_fmt, "0.00");
    assert_ne!(style.fill.color, blue);

    model.undo().unwrap();
    for (row, column) in [(3, 1), (3, 2), (3, 5), (4, 5), (4, 1000)] {
        assert_ne!(
            model.get_cell_style(0, row, column).unwrap().fill.color,
            blue
        );
    }
    assert!(model.get_cell_style(0, 3, 2).unwrap().font.b);
    assert_eq!(model.get_cell_style(0, 3, 5).unwrap().num_fmt, "0.00");
    model.redo().unwrap();

    let mut copy = new_empty_user_model();
    copy.apply_external_diffs(&model.flush_send_queue())
        .unwrap();

    for model in [&mut model, &mut copy] {
        restyle_colored(model);
        for (row, column) in [(3, 1), (3, 5), (4, 5), (4, 1000)] {
            assert!(follows_colored(model, row, column));
        }
        assert!(follows_colored(model, 3, 2));
        assert!(!follows_colored(model, 5, 5));
    }

    // Undoing gives the rows back the named style they had
    model.undo().unwrap();
    model.undo().unwrap();
    restyle_colored(&mut model);
    assert!(!follows_colored(&model, 3, 1));
    assert!(!follows_colored(&model, 4, 5));
}

#[test]
fn apply_named_style_to_a_whole_column_keeps_what_the_style_does_not_include() {
    let mut model = new_empty_user_model();
    model
        .update_range_style(&full_column(3), "fill.color", "#FF0000")
        .unwrap();

    // "Percent" only has a number format
    model.set_selected_cell(1, 3).unwrap();
    model.set_selected_range(1, 3, LAST_ROW, 3).unwrap();
    model.on_apply_named_style("Percent").unwrap();

    assert!(model
        .model
        .workbook
        .worksheet(0)
        .unwrap()
        .sheet_data
        .rows()
        .is_empty());
    let style = model.get_cell_style(0, 7, 3).unwrap();
    assert_eq!(style.fill.color, color("#FF0000"));
    assert_eq!(style.num_fmt, "0%");

    model.undo().unwrap();
    let style = model.get_cell_style(0, 7, 3).unwrap();
    assert_eq!(style.fill.color, color("#FF0000"));
    assert_eq!(style.num_fmt, "general");
}

#[test]
fn undo_delete_named_style_after_formatting_a_cell() {
    let mut model = new_model_with_blue_style();
    apply_colored(&mut model, 1, 1);
    model.delete_named_style("colored").unwrap();
    model
        .update_range_style(&area(1, 1, 1, 1), "num_fmt", "0.00")
        .unwrap();
    model.undo().unwrap();
    model.undo().unwrap();

    restyle_colored(&mut model);
    assert!(follows_colored(&model, 1, 1));
}

#[test]
fn undo_delete_named_style_after_applying_another_one() {
    let mut model = new_model_with_blue_style();
    let style = model.get_cell_style(0, 5, 5).unwrap();
    model
        .create_named_style("other", &style, StyleIncludes::default())
        .unwrap();
    apply_colored(&mut model, 1, 1);
    model.delete_named_style("colored").unwrap();
    model.on_apply_named_style("other").unwrap();
    model.undo().unwrap();
    model.undo().unwrap();

    restyle_colored(&mut model);
    assert!(follows_colored(&model, 1, 1));
}

#[test]
fn undo_delete_named_style_after_clearing_the_format() {
    let mut model = new_model_with_blue_style();
    apply_colored(&mut model, 1, 1);
    model.delete_named_style("colored").unwrap();
    model.range_clear_formatting(&area(1, 1, 1, 1)).unwrap();
    model.undo().unwrap();
    model.undo().unwrap();

    restyle_colored(&mut model);
    assert!(follows_colored(&model, 1, 1));
}

#[test]
fn undo_delete_named_style_reaches_rows_columns_and_other_users() {
    let mut model = new_model_with_blue_style();
    // A1, row 3 and column E are based on "colored"
    apply_colored(&mut model, 1, 1);
    apply_colored_to_range(&mut model, [3, 1, 3, LAST_COLUMN]);
    apply_colored_to_range(&mut model, [1, 5, LAST_ROW, 5]);
    let mut copy = new_empty_user_model();
    copy.apply_external_diffs(&model.flush_send_queue())
        .unwrap();

    model.delete_named_style("colored").unwrap();
    copy.apply_external_diffs(&model.flush_send_queue())
        .unwrap();
    for model in [&model, &copy] {
        assert!(!model
            .get_named_style_list()
            .contains(&"colored".to_string()));
        // They keep their formatting
        for (row, column) in [(1, 1), (3, 2), (8, 5)] {
            assert_eq!(
                model.get_cell_style(0, row, column).unwrap().fill.color,
                color("#0000FF")
            );
        }
    }

    model.undo().unwrap();
    copy.apply_external_diffs(&model.flush_send_queue())
        .unwrap();
    for model in [&mut model, &mut copy] {
        restyle_colored(model);
        for (row, column) in [(1, 1), (3, 2), (8, 5)] {
            assert!(follows_colored(model, row, column));
        }
    }
}
