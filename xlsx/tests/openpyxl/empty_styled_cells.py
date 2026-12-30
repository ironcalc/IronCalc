"""Creates empty_styled_cells.xlsx, used in ../empty_typed_cell_import.rs

openpyxl writes a cell that only has a style with a type and no value:

    <c r="B1" s="1" t="n" />

The xlsx in this folder was created with openpyxl 3.1.5. The tests read that
file, they do not run this script. To create it again, from this folder:

    pip install openpyxl==3.1.5
    python empty_styled_cells.py
"""

from pathlib import Path

from openpyxl import Workbook
from openpyxl.styles import Font, PatternFill

wb = Workbook()
ws = wb.active

ws["A1"] = "Hello"

# Cells with a style and no value
ws["B1"].font = Font(bold=True)
ws["B2"].number_format = "0.0%"
ws["B3"].fill = PatternFill("solid", fgColor="FFFF00")

# A real 0, with a style
ws["B4"] = 0
ws["B4"].number_format = "0.0%"

ws["C1"] = "=ISBLANK(B1)"
ws["C2"] = "=COUNT(B1:B4)"
ws["C3"] = "=COUNTA(B1:B4)"
ws["C4"] = "=ISBLANK(B4)"

wb.save(Path(__file__).with_name("empty_styled_cells.xlsx"))
