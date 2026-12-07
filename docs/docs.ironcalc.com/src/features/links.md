---
layout: doc
outline: deep
lang: en-US
---

# Links

You can turn the content of a cell into a link that opens a web page, jumps to another cell, or starts an email.

## How to Add a Link

1. Select the cell.
2. Click the **Insert link** button in the toolbar. The **Add link** dialog will open. In the web application, **Insert** > **Link** does the same.
3. Choose the type of link with the tabs at the top of the dialog:
   - **External**: type the **URL** of a web page.
   - **Document**: type a **cell reference** to jump to another place in the workbook, for example `Sheet2!A1`.
   - **Email**: type an **email address**, and optionally a **subject** and a **body** for the message.
4. Optionally, set a **Tooltip** that appears when you hover over the link. The **Label** is the text shown in the cell, and it starts with the current text of the cell.
5. Click **Save**.

![The Add link dialog](./links01.png)

If a value is not valid, the dialog tells you so: *Please enter a valid URL*, *Please enter a valid cell reference* or *Please enter a valid email address*.

## Editing and Removing a Link

Hover over a cell that has a link to open its tooltip. It shows the address of the link and three buttons:

- **Copy link**: copy the address to the clipboard.
- **Edit link**: open the dialog again to change the link.
- **Break link**: remove the link from the cell.

The **Edit link** dialog also has a **Delete** button.

![The tooltip of a link](./links02.png)

## Links in Formulas

You can also create links with a formula, using the [HYPERLINK](/functions/lookup_and_reference/hyperlink) function. Links created this way can be copied from the tooltip, but they can only be changed by editing the formula.
