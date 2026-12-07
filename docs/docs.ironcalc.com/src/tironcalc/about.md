---
layout: doc
outline: deep
lang: en-US
---

# About TironCalc

**TironCalc**, or **Tiron** for friends, is a TUI (Terminal User Interface) for **IronCalc**. It brings the IronCalc spreadsheet engine to the terminal, so you can open, edit and save Excel files without leaving the command line. It is built with the [**ratatui**](https://github.com/ratatui-org/ratatui) library.

Because it uses the same engine as the [web application](/web-application/about), formulas are calculated in the same way, and it reads and writes the same `.xlsx` files.

![TironCalc showing a workbook in the terminal](./using-tironcalc01.png)

## What You Can Do

- Open an existing `.xlsx` file, or start with an empty workbook.
- Edit values and formulas in any cell, with undo and redo.
- Format cells: background and text colors, **bold**, *italic*, <u>underline</u> and ~~strikethrough~~.
- Resize columns and rows, merge cells and freeze panes.
- Work with several sheets.
- Save the result as an `.xlsx` file.

To get started, see [Installing TironCalc](/tironcalc/installing). To learn how to use it, see [Using TironCalc](/tironcalc/using-tironcalc).

::: info
TironCalc supports the features of IronCalc that are listed in this documentation. When you save a workbook that was created with another application, such as Excel, features that IronCalc does not support yet may be lost. TironCalc warns you before it saves such a file.
:::

## Source Code

TironCalc is open source and lives in its own repository: [github.com/ironcalc/TironCalc](https://github.com/ironcalc/TironCalc). It is also published on [crates.io](https://crates.io/crates/tironcalc).

## Inspiration

TironCalc is inspired by earlier terminal-based spreadsheet tools:

- James Gosling of Java fame created [sc](<https://en.wikipedia.org/wiki/Sc_(spreadsheet_calculator)>), the spreadsheet calculator.
- Andrés Martinelli has been maintaining [sc-im](https://github.com/andmarti1424/sc-im), the spreadsheet calculator improvised.

If you are looking for a similar project, [SheetsUI](https://github.com/zaphar/sheetsui) and [l123](https://github.com/duane1024/l123) are also worth a look.
