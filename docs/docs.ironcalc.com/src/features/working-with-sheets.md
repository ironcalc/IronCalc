---
layout: doc
outline: deep
lang: en-US
---

# Working with Sheets

A workbook can have as many sheets as you need. The sheet tabs are at the bottom of the window.

<video src="./working-with-sheets.webm" autoplay loop muted playsinline controls aria-label="Adding, renaming, coloring and hiding sheets"></video>

## Adding a Sheet

Click the **plus icon** on the left of the sheet tabs. In the web application, you can also use **Insert** > **Sheet**.

## Switching Between Sheets

Click a tab to open that sheet. The **sheet list** button, next to the plus icon, lists every sheet in the workbook. It is handy when there are more tabs than fit on the screen. The current sheet is marked with a check, and hidden sheets appear dimmed.

![The sheet list](./working-with-sheets02.png)

To move to the next or the previous sheet with the keyboard, use **Alt + Arrow Down** and **Alt + Arrow Up** (see [Keyboard Shortcuts](/features/keyboard-shortcuts)).

## The Sheet Menu

Open the menu of a sheet with the arrow on its tab.

![The sheet menu](./working-with-sheets01.png)

- **Move left** and **Move right**: change the position of the sheet.
- **Rename**: type a new name for the sheet. You can also rename a sheet by double-clicking its tab.
- **Change Color**: give the tab a color, which helps to tell sheets apart in large workbooks.
- **Duplicate**: create a copy of the sheet.
- **Hide sheet**: hide the sheet, see below.
- **Delete**: remove the sheet. A confirmation dialog will appear, click **Yes, delete sheet** to confirm. The last visible sheet of a workbook cannot be deleted.

## Hiding and Showing Sheets

Hidden sheets are not shown in the tab bar, but formulas can still refer to them. This is useful for lookup tables or settings that you do not want to display.

To hide a sheet, open its menu and click **Hide sheet**. To show it again, open the **sheet list** and select the dimmed sheet: it is shown again and becomes the current sheet. In the web application, you can also click **View** > **Hidden sheets** and select the sheet there. That item is disabled when the workbook has no hidden sheets.
