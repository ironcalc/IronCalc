---
layout: doc
outline: deep
lang: en-US
---

# Using TironCalc

TironCalc is driven by the keyboard. Press **?** at any time to see a list of the keys.

<video src="./using-tironcalc.webm" autoplay loop muted playsinline controls aria-label="Editing a formula, formatting a header row, undoing and adding a sheet in TironCalc"></video>

## The Screen

The screen has a **Sheets** list on the left, the contents of the selected cell at the top, for example `B1: =SUM(A1:A5)`, and the grid of cells. The line at the bottom reminds you that **?** opens the help.

![The TironCalc screen](./using-tironcalc01.png)

## Moving Around

| Key                                      | Action                                         |
| ---------------------------------------- | ---------------------------------------------- |
| **Arrow keys**                           | Move to the next cell                          |
| **PageDown** / **PageUp**                | Jump 10 rows down or up                        |
| **Shift + Arrow keys**                   | Extend the selection                           |

Going up past row 1 selects the whole column, and going left past column A selects the whole row. Doing both selects every cell.

## Editing Cells

1. Move to the cell and press **e**. The input line opens with the current content of the cell.
2. Type a value or a formula, for example `=SUM(A1:A5)`.
3. Press **Enter** to confirm.

To clear the content of the selected cells, press **Delete** or **Backspace**. To undo the last change press **u**, and to redo it press **r**.

## Formatting Cells

Select the cells you want to format first. The format is applied to the whole selection.

| Key                                   | Action                          |
| ------------------------------------- | ------------------------------- |
| **b**                                 | Choose a background color       |
| **c**                                 | Choose a text color             |
| **Ctrl + B** (or **Ctrl + 2**)        | Bold                            |
| **Ctrl + I** (or **Tab**)             | Italic                          |
| **Ctrl + U** (or **Ctrl + 4**)        | Underline                       |
| **Ctrl + 5**                          | Strikethrough                   |

After pressing **b** or **c**, a list of colors appears. Move through it with **Up** and **Down**, press **Enter** to apply the color or **Esc** to close the list without changing anything. Choose **Default** to remove a color. Pressing a style key again toggles the style off.

![The list of background colors](./using-tironcalc02.png)

Which key gives italic depends on your terminal, see [Terminal Support](/tironcalc/installing#terminal-support).

## Rows and Columns

| Key                          | Action                                |
| ---------------------------- | ------------------------------------- |
| **>** (or **.**)             | Make the current column wider         |
| **<** (or **,**)             | Make the current column narrower      |
| **=**                        | Make the current row taller           |
| **-**                        | Make the current row shorter          |
| **f**                        | Freeze or unfreeze rows and columns   |

**f** freezes the rows above and the columns to the left of the current cell, so they stay visible while you scroll. To unfreeze, press **f** again on the same cell, or on A1.

## Merging Cells

Select the cells and press **m** to merge them into one cell, or **M** to merge them and center the content. If the selection already contains merged cells, the same keys unmerge them.

Whole rows and whole columns cannot be merged, and you need to select more than one cell. As in the web application, only one of the merged cells can have content, see [Merge Cells](/features/merge-cells).

## Working with Sheets

| Key                                                         | Action                                |
| ----------------------------------------------------------- | ------------------------------------- |
| **+**                                                       | Add a new sheet                       |
| **Ctrl + PageDown** / **Ctrl + PageUp**                     | Go to the next or previous sheet      |
| **Option + Right** / **Option + Left** (**Alt** on Linux)   | Go to the next or previous sheet      |

## Saving and Quitting

Press **q** to save and quit. TironCalc asks for the name of the file:

- **Enter** saves the file and quits.
- **Esc** goes back to the spreadsheet.
- **Ctrl + Q** quits without saving.

TironCalc asks you to confirm before it saves in two cases: when the file name belongs to a different file that already exists, and when the workbook was created with another application, because saving it with IronCalc may lose features that IronCalc does not support. Press **y** to save anyway, **n** to change the file name, or **Ctrl + Q** to quit without saving.

Saving back to a file that was created by IronCalc does not ask for confirmation.

![The Save as prompt](./using-tironcalc04.png)

## All the Keys

Press **?** to see this list inside TironCalc.

![The keys help](./using-tironcalc03.png)

| Key                                       | Action                                   |
| ----------------------------------------- | ---------------------------------------- |
| **Arrow keys**                            | Navigate cells                           |
| **Shift + Arrow keys**                    | Extend the selection                     |
| **PageUp** / **PageDown**                 | Jump 10 rows                             |
| **e**                                     | Edit the current cell                    |
| **Enter**                                 | Confirm an edit                          |
| **u** / **r**                             | Undo / redo                              |
| **b** / **c**                             | Background / text color                  |
| **Ctrl + B** / **Ctrl + I** / **Ctrl + U** | Bold / italic / underline               |
| **Ctrl + 5**                              | Strikethrough                            |
| **Delete** / **Backspace**                | Clear the selected cells                 |
| **<** / **>**                             | Narrower / wider column                  |
| **-** / **=**                             | Shorter / taller row                     |
| **m** / **M**                             | Merge or unmerge / merge and center      |
| **f**                                     | Freeze or unfreeze panes                 |
| **Ctrl + PageDown** / **Ctrl + PageUp**   | Next / previous sheet                    |
| **Option + Right** / **Option + Left**    | Next / previous sheet (Mac)              |
| **+**                                     | Add a sheet                              |
| **?**                                     | Show the help                            |
| **q**                                     | Save and quit                            |
