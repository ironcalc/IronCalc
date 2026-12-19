import ironcalc as ic
import pytest


def test_focus_on_open_defaults_to_none(um, rm):
    assert um.get_focus_on_open() is None
    assert rm.get_focus_on_open() is None


def test_set_and_get_focus_on_open(um):
    um.new_sheet()
    um.set_focus_on_open((1, 5, 3))
    assert um.get_focus_on_open() == (1, 5, 3)

    um.set_focus_on_open(None)
    assert um.get_focus_on_open() is None


def test_set_and_get_focus_on_open_raw(rm):
    rm.add_sheet("Results")
    rm.set_focus_on_open((1, 5, 3))
    assert rm.get_focus_on_open() == (1, 5, 3)

    rm.set_focus_on_open(None)
    assert rm.get_focus_on_open() is None


@pytest.mark.parametrize(
    "focus",
    [
        (99, 1, 1),  # the sheet does not exist
        (0, 0, 1),  # rows start at 1
        (0, 1, 0),  # columns start at 1
        (0, 1_048_577, 1),  # past the last row
        (0, 1, 16_385),  # past the last column
    ],
)
def test_invalid_focus_on_open_raises(um, rm, focus):
    with pytest.raises(ic.WorkbookError):
        um.set_focus_on_open(focus)
    with pytest.raises(ic.WorkbookError):
        rm.set_focus_on_open(focus)
    assert um.get_focus_on_open() is None
    assert rm.get_focus_on_open() is None


def test_undo_redo_focus_on_open(um):
    um.new_sheet()
    um.set_focus_on_open((1, 5, 3))

    um.undo()
    assert um.get_focus_on_open() is None

    um.redo()
    assert um.get_focus_on_open() == (1, 5, 3)


def test_focus_on_open_survives_icalc_roundtrip(um, rm):
    um.new_sheet()
    um.set_focus_on_open((1, 10, 4))
    assert ic.UserModel.from_bytes(um.to_bytes()).get_focus_on_open() == (1, 10, 4)

    rm.add_sheet("Results")
    rm.set_focus_on_open((1, 10, 4))
    assert ic.load_from_bytes(rm.to_bytes()).get_focus_on_open() == (1, 10, 4)


def test_opened_workbook_selects_focus_cell(um):
    um.new_sheet()
    um.set_focus_on_open((1, 10, 4))

    loaded = ic.UserModel.from_bytes(um.to_bytes())
    assert loaded.get_selected_sheet() == 1
    assert loaded.get_selected_cell() == (1, 10, 4)
