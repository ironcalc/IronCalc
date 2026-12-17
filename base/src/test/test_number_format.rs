#![allow(clippy::unwrap_used)]

use crate::expressions::types::Area;
use crate::number_format::format_number;
use crate::test::util::new_empty_model;
use crate::types::DateSystem;
use crate::UserModel;

#[test]
fn test_simple_format() {
    let formatted = format_number(2.3, "General", "en", DateSystem::IronCalc);
    assert_eq!(formatted.text, "2.3".to_string());
}

#[test]
fn test_maximum_zeros() {
    let formatted = format_number(
        1.0 / 3.0,
        "#,##0.0000000000000000000",
        "en",
        DateSystem::IronCalc,
    );
    assert_eq!(formatted.text, "0.3333333333333330000".to_string());

    let formatted = format_number(
        1234.0 + 1.0 / 3.0,
        "#,##0.0000000000000000000",
        "en",
        DateSystem::IronCalc,
    );
    assert_eq!(formatted.text, "1,234.3333333333300000000".to_string());
}

#[test]
fn test_leading_comma_text() {
    let model = new_empty_model();
    let mut model = UserModel::from_model(model);
    model.set_user_input(0, 1, 1, ",10").unwrap(); // A1
    model.set_user_input(0, 2, 1, ",100").unwrap(); // A2
    model.set_user_input(0, 3, 1, ",1000").unwrap(); // A3

    assert_eq!(
        model.get_formatted_cell_value(0, 1, 1),
        Ok(",10".to_string())
    );
    assert_eq!(
        model.get_formatted_cell_value(0, 2, 1),
        Ok(",100".to_string())
    );
    assert_eq!(
        model.get_formatted_cell_value(0, 3, 1),
        Ok(",1000".to_string())
    );
}

#[test]
fn test_wrong_locale() {
    let formatted = format_number(2.3, "General", "ens", DateSystem::IronCalc);
    assert_eq!(formatted.text, "#ERROR!".to_string());
}

// A time shows its nearest second, in a cell's format and in TEXT: 18:58, as
// Ctrl+Shift+; stores it (0.7902777777777777, a hair under 18:58), is 6:58 PM.
#[test]
fn test_cell_format_and_text_round_time_to_the_second() {
    let model = new_empty_model();
    let mut model = UserModel::from_model(model);
    model.set_user_input(0, 1, 1, "0.7902777777777777").unwrap(); // A1
    model
        .set_user_input(0, 2, 1, "=TEXT(A1,\"h:mm AM/PM\")")
        .unwrap(); // A2
    model
        .set_user_input(0, 3, 1, "=TEXT(A1,\"h:mm:ss\")")
        .unwrap(); // A3
    let range = Area {
        sheet: 0,
        row: 1,
        column: 1,
        width: 1,
        height: 1,
    };
    model
        .update_range_style(&range, "num_fmt", "h:mm AM/PM")
        .unwrap();

    let formatted = |row| model.get_formatted_cell_value(0, row, 1).unwrap();
    assert_eq!(formatted(1), "6:58 PM");
    assert_eq!(formatted(2), "6:58 PM");
    assert_eq!(formatted(3), "18:58:00");
}

// A cell's number format and TEXT round as Excel does, half away from zero on
// the 15-digit decimal, as ROUND already did: 1.25 is 1.3 in "0.0", and 1.005
// (1.00499999999999989... in binary) is 1.01 in "0.00".
#[test]
fn test_cell_format_and_text_round_half_away() {
    let model = new_empty_model();
    let mut model = UserModel::from_model(model);
    model.set_user_input(0, 1, 1, "1.25").unwrap(); // A1
    model.set_user_input(0, 2, 1, "-1.25").unwrap(); // A2
    model.set_user_input(0, 3, 1, "0.125").unwrap(); // A3
    model
        .set_user_input(0, 4, 1, "=TEXT(1.25,\"0.0\")")
        .unwrap(); // A4
    model
        .set_user_input(0, 5, 1, "=TEXT(1.005,\"0.00\")")
        .unwrap(); // A5
    model.set_user_input(0, 6, 1, "=ROUND(1.25,1)").unwrap(); // A6
    let range = Area {
        sheet: 0,
        row: 1,
        column: 1,
        width: 1,
        height: 3,
    };
    model.update_range_style(&range, "num_fmt", "0.0").unwrap();

    let formatted = |row| model.get_formatted_cell_value(0, row, 1).unwrap();
    assert_eq!(formatted(1), "1.3");
    assert_eq!(formatted(2), "-1.3");
    assert_eq!(formatted(3), "0.1");
    assert_eq!(formatted(4), "1.3");
    assert_eq!(formatted(5), "1.01");
    assert_eq!(formatted(6), "1.3");
}

fn set_num_fmt(model: &mut UserModel, row: i32, column: i32, num_fmt: &str) {
    let area = Area {
        sheet: 0,
        row,
        column,
        width: 1,
        height: 1,
    };
    model.update_range_style(&area, "num_fmt", num_fmt).unwrap();
}

#[test]
fn formatted_cell_has_the_color_of_the_section() {
    let mut model = UserModel::from_model(new_empty_model());
    let num_fmt = r"#,##0.00;[Red]\-#,##0.00";
    model.set_user_input(0, 1, 1, "-42.1").unwrap();
    model.set_user_input(0, 2, 1, "42.1").unwrap();
    set_num_fmt(&mut model, 1, 1, num_fmt);
    set_num_fmt(&mut model, 2, 1, num_fmt);

    let negative = model.get_formatted_cell(0, 1, 1).unwrap();
    assert_eq!(negative.text, "-42.10");
    assert_eq!(negative.color, Some("#FF0000".to_string()));

    // The first section sets no color
    let positive = model.get_formatted_cell(0, 2, 1).unwrap();
    assert_eq!(positive.text, "42.10");
    assert_eq!(positive.color, None);

    // The text is the same as the one of get_formatted_cell_value
    assert_eq!(
        model.get_formatted_cell_value(0, 1, 1).unwrap(),
        negative.text
    );
}

#[test]
fn formatted_cell_color_follows_the_value() {
    let mut model = UserModel::from_model(new_empty_model());
    model.set_user_input(0, 1, 1, "=B1").unwrap();
    model.set_user_input(0, 1, 2, "-1").unwrap();
    set_num_fmt(&mut model, 1, 1, "[Blue]0;[Color10]0");
    assert_eq!(
        model.get_formatted_cell(0, 1, 1).unwrap().color,
        Some("#008000".to_string())
    );
    model.set_user_input(0, 1, 2, "1").unwrap();
    assert_eq!(
        model.get_formatted_cell(0, 1, 1).unwrap().color,
        Some("#0000FF".to_string())
    );
}

#[test]
fn formatted_cell_without_a_number_has_no_color() {
    let mut model = UserModel::from_model(new_empty_model());
    model.set_user_input(0, 1, 1, "TRUE").unwrap();
    model.set_user_input(0, 2, 1, "=1/0").unwrap();
    for row in 1..=3 {
        set_num_fmt(&mut model, row, 1, "[Red]0");
    }
    for (row, text) in [(1, "TRUE"), (2, "#DIV/0!"), (3, "")] {
        let formatted = model.get_formatted_cell(0, row, 1).unwrap();
        assert_eq!(formatted.text, text, "row {row}");
        assert_eq!(formatted.color, None, "row {row}");
    }
}

#[test]
fn formatted_cell_with_a_named_color() {
    let mut model = UserModel::from_model(new_empty_model());
    let cases = [
        ("[Black]0", "#000000"),
        ("[White]0", "#FFFFFF"),
        ("[Red]0", "#FF0000"),
        ("[Green]0", "#00FF00"),
        ("[Blue]0", "#0000FF"),
        ("[Yellow]0", "#FFFF00"),
        ("[Magenta]0", "#FF00FF"),
        ("[Cyan]0", "#00FFFF"),
        ("[color 3]0", "#FF0000"),
    ];
    for (index, (num_fmt, color)) in cases.iter().enumerate() {
        let row = index as i32 + 1;
        model.set_user_input(0, row, 1, "7").unwrap();
        set_num_fmt(&mut model, row, 1, num_fmt);
        let formatted = model.get_formatted_cell(0, row, 1).unwrap();
        assert_eq!(formatted.text, "7", "{num_fmt}");
        assert_eq!(formatted.color.as_deref(), Some(*color), "{num_fmt}");
    }
}
