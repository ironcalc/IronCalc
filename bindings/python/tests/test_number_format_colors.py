NEGATIVE_IN_RED = r"#,##0.00;[Red]\-#,##0.00"


def test_raw_model_number_format_color(rm):
    rm.set_user_input(0, 1, 1, "-42.1")
    style = rm.get_cell_style(0, 1, 1)
    style["num_fmt"] = NEGATIVE_IN_RED
    rm.set_cell_style(0, 1, 1, style)
    assert rm.get_formatted_cell(0, 1, 1) == {"text": "-42.10", "color": "#FF0000"}
    assert rm.get_formatted_cell_value(0, 1, 1) == "-42.10"


def test_user_model_number_format_color(um):
    um.set_user_input(0, 1, 1, "-42.1")
    um.set_user_input(0, 2, 1, "42.1")
    um.update_range_style(0, 1, 1, 2, 1, "num_fmt", NEGATIVE_IN_RED)
    assert um.get_formatted_cell(0, 1, 1) == {"text": "-42.10", "color": "#FF0000"}
    # The first section sets no color
    assert um.get_formatted_cell(0, 2, 1) == {"text": "42.10", "color": None}


def test_formatted_cell_of_an_empty_cell(um):
    assert um.get_formatted_cell(0, 1, 1) == {"text": "", "color": None}
