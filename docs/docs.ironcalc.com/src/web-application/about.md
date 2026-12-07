---
layout: doc
outline: deep
lang: en-US
---

# About the Web Application

The IronCalc web application is a spreadsheet that runs in your browser, built on the open source [IronCalc engine](https://github.com/ironcalc/IronCalc). Open it at [app.ironcalc.com](https://app.ironcalc.com).

You can use it to explore what IronCalc can do, to test its features, or as a **lightweight alternative** to traditional spreadsheet software.

## The Web Application and the Widget

IronCalc comes in two parts that are easy to confuse:

- The **widget** is the spreadsheet itself: the toolbar, the formula bar, the grid, the sheet tabs and the side drawers (named ranges, cell styles, themes, conditional formatting and settings). It is a component that you can embed in your own product, see [Embedding IronCalc](/programming/embedding).
- The **web application** is the widget plus everything around it that makes a complete product: the top bar with the file name, the **Share** button and the File, Edit, View, Insert, Format and Help menus, and the browser of your workbooks. It is the application at [app.ironcalc.com](https://app.ironcalc.com).

| | Web application | Widget |
| --- | :---: | :---: |
| Toolbar, formula bar, grid and sheet tabs | Yes | Yes |
| Side drawers: named ranges, cell styles, themes, conditional formatting, settings | Yes | Yes |
| Context menus and keyboard shortcuts | Yes | Yes |
| Top bar: file name, **Share** and the File, Edit, View, Insert, Format and Help menus | Yes | No |
| Workbook browser, with your workbooks stored in the browser | Yes | No |
| Welcome dialog and templates | Yes | No |
| Opening and saving `.xlsx` files | Yes | The product that embeds it decides |
| Sharing | Yes | No |
| Language | **File** > **Default language** | The product that embeds it chooses, see [Languages](/features/languages) |
| Light and dark appearance | **File** > **Appearance** | The product that embeds it chooses, see [Embedding IronCalc](/programming/embedding) |

In the sidebar, the **Web Application** section describes what only the web application has. The **Spreadsheet Widget** section describes the spreadsheet, and applies to both.

## Getting Started

1. Open [app.ironcalc.com](https://app.ironcalc.com). A welcome dialog appears.
2. Choose how to start:
   - **Blank workbook** for an empty spreadsheet.
   - **Import .xlsx** to open an Excel file, see [Importing Files](/web-application/importing-files).
   - **Examples & Templates** to start from a ready-made workbook, see [Templates](/web-application/templates).

## What You Can Do

- **Work with Excel files**: [import](/web-application/importing-files) and [export](/web-application/exporting-files) `.xlsx` files, and [share](/web-application/sharing-files) a read-only copy of a workbook.
- **Organize your work**: keep several [workbooks](/web-application/managing-workbooks) and [sheets](/features/working-with-sheets).
- **Format your data**: [formatting values](/features/formatting-values), [styles](/features/using-styles), [cell styles](/features/cell-styles), [themes](/features/themes) and [conditional formatting](/features/conditional-formatting).
- **Use formulas**: hundreds of [functions](/functions/math-and-trigonometry), in English, Spanish, French, German and Italian, see [Language selector](/web-application/language-selector).
- **Name things and link them**: [named ranges](/features/name-manager), [links](/features/links) and [merged cells](/features/merge-cells).
- **Make it yours**: [dark mode](/web-application/appearance), [regional settings](/features/settings) and [keyboard shortcuts](/features/keyboard-shortcuts).

## Where Your Data Lives

Your workbooks are stored in your browser's IndexedDB, on your own computer, and they are saved automatically as you work, see [Managing Workbooks](/web-application/managing-workbooks). The server is used only when you share a workbook: a shared workbook is saved on our server so that others can open it.

::: warning
IronCalc is still before version 1.0, so we cannot guarantee that shared workbooks will be kept. We recommend that you [download your workbooks](/web-application/exporting-files) to keep your own copy, and that you avoid putting sensitive or private data in a workbook that you share.
:::

## Other Ways to Use IronCalc

- [Hamilton](/hamilton/about) runs without a server and can open very large spreadsheets.
- [TironCalc](/tironcalc/about) is IronCalc in the terminal.
- The [desktop application](/desktop/about) is planned for 2027.
- To use the engine in your own code, see [Programming](/programming/about).

## Limits and Updates

IronCalc is a **work in progress**, and new features and improvements are added regularly. Some important features are not available yet, see [Unsupported Features](/features/unsupported-features). To follow the latest changes and announcements, see [Stay Updated](/#stay-updated).
