#![allow(clippy::unwrap_used)]

// Ctrl/Cmd+Shift+Arrow (extend the selection to the edge of the data) and
// Ctrl/Cmd+Home/End (to A1 / to the last used cell, Shift extends).

use crate::{test::util::new_empty_model, worksheet::NavigationDirection, UserModel};

// A block of data in B2:D6 and a lone value in F9
fn model_with_data() -> UserModel<'static> {
    let mut model = UserModel::from_model(new_empty_model());
    for row in 2..=6 {
        for column in 2..=4 {
            model.set_user_input(0, row, column, "1").unwrap();
        }
    }
    model.set_user_input(0, 9, 6, "x").unwrap();
    model
}

#[test]
fn shift_to_edge_down_keeps_the_anchor() {
    let mut model = model_with_data();
    model.set_selected_cell(2, 2).unwrap();
    model
        .on_expand_selected_range_to_edge(NavigationDirection::Down)
        .unwrap();
    let view = model.get_selected_view();
    assert_eq!(view.range, [2, 2, 6, 2]);
    assert_eq!((view.row, view.column), (2, 2));
}

#[test]
fn shift_to_edge_continues_from_the_moving_corner() {
    let mut model = model_with_data();
    model.set_selected_cell(2, 2).unwrap();
    model
        .on_expand_selected_range_to_edge(NavigationDirection::Down)
        .unwrap();
    model
        .on_expand_selected_range_to_edge(NavigationDirection::Right)
        .unwrap();
    let view = model.get_selected_view();
    assert_eq!(view.range, [2, 2, 6, 4]);
    assert_eq!((view.row, view.column), (2, 2));
}

#[test]
fn shift_to_edge_shrinks_back_towards_the_anchor() {
    let mut model = model_with_data();
    model.set_selected_cell(2, 2).unwrap();
    model
        .on_expand_selected_range_to_edge(NavigationDirection::Down)
        .unwrap();
    model
        .on_expand_selected_range_to_edge(NavigationDirection::Up)
        .unwrap();
    let view = model.get_selected_view();
    assert_eq!(view.range, [2, 2, 2, 2]);
}

#[test]
fn ctrl_end_goes_to_the_last_used_cell() {
    let mut model = model_with_data();
    model.set_selected_cell(3, 3).unwrap();
    model.on_navigate_to_sheet_corner(true, false).unwrap();
    let view = model.get_selected_view();
    assert_eq!((view.row, view.column), (9, 6));
    assert_eq!(view.range, [9, 6, 9, 6]);
}

#[test]
fn ctrl_home_goes_to_a1() {
    let mut model = model_with_data();
    model.set_selected_cell(9, 6).unwrap();
    model.on_navigate_to_sheet_corner(false, false).unwrap();
    let view = model.get_selected_view();
    assert_eq!((view.row, view.column), (1, 1));
    assert_eq!(view.range, [1, 1, 1, 1]);
}

#[test]
fn ctrl_home_scrolls_back_to_the_top_left() {
    let mut model = model_with_data();
    model.set_user_input(0, 200, 30, "far").unwrap();
    model.on_navigate_to_sheet_corner(true, false).unwrap();
    let view = model.get_selected_view();
    assert_eq!((view.row, view.column), (200, 30));
    assert!(view.top_row > 1);
    assert!(view.left_column > 1);
    model.on_navigate_to_sheet_corner(false, false).unwrap();
    let view = model.get_selected_view();
    assert_eq!((view.top_row, view.left_column), (1, 1));
}

#[test]
fn ctrl_shift_end_extends_from_the_anchor() {
    let mut model = model_with_data();
    model.set_selected_cell(3, 3).unwrap();
    model.on_navigate_to_sheet_corner(true, true).unwrap();
    let view = model.get_selected_view();
    assert_eq!((view.row, view.column), (3, 3));
    assert_eq!(view.range, [3, 3, 9, 6]);
}

#[test]
fn ctrl_shift_home_extends_to_a1() {
    let mut model = model_with_data();
    model.set_selected_cell(3, 3).unwrap();
    model.on_navigate_to_sheet_corner(false, true).unwrap();
    let view = model.get_selected_view();
    assert_eq!((view.row, view.column), (3, 3));
    assert_eq!(view.range, [1, 1, 3, 3]);
}
