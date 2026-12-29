---
layout: doc
outline: deep
lang: en-US
---

# Filters

A filter (known as AutoFilter in Excel) hides the rows of a table that you do not want to see, and can sort the rest. Each sheet can have one filter. Its range includes a header row, and every cell of that header gets a filter button.

## How to Create a Filter

1. Select the table, header row included. If you select a single cell, IronCalc uses the block of data around it.
2. Click **Create filter** in the toolbar or press **Ctrl + Shift + L** (**⌘ + Shift + L** on Mac).

The **Filter** drawer opens on the right. The range of the filter is outlined in the sheet while the drawer is open, and whenever the selected cell is inside the range. To change the range, type it in the **Range** box (for example `A1:D20`) or select it in the sheet and click **Use the selected range**. The first row of the range is always the header.

## Filtering a Column

In the **Filters** section of the drawer, click **+** (**Add filter**), choose the column, and pick how to filter it:

- **By values**: tick the values whose rows you want to see. Use the search box to find a value, and **Select all** or **Clear** to tick or untick all the values that match the search. Empty cells are listed as **(Blanks)**. Values are compared by the text shown in the cell, ignoring upper and lower case.
- **By condition**: choose what to compare, a number, a text or a date, how to compare it, and type a value. You can add a second condition and join the two with **And** (a row must meet both) or **Or** (a row must meet either).

Click **Apply**. A row stays visible only if it passes the filters of all the columns. You can also open the drawer by clicking the filter button in a header cell, which highlights the filter of that column.

![A values filter being edited in the Filter drawer](./filters02.png)

A condition has two parts: what you compare and how.

- **Number...** and **Date...** can be **Equals**, **Does not equal**, **Greater than**, **Greater than or equal to**, **Less than** or **Less than or equal to**. You need to type a number in the first and a date in the second. They compare numbers, so cells with text never pass them, except for **Does not equal**: every cell that is not that number or date passes it.
- **Text...** can be **Contains**, **Does not contain**, **Begins with**, **Ends with**, **Equals** or **Does not equal**. They compare the text shown in the cell, ignoring case, also if you type a number: `10` is not equal to a cell that shows `$10.00`. In **Equals** and **Does not equal**, `*` stands for any run of characters and `?` for a single character.
- **Blanks** and **No Blanks** take no value.

Type numbers and dates the way you type them in a cell, in the locale of the workbook: `1.5` and `1/15/2025` in English, `1,5` and `15.01.2025` in German. Percentages and currencies work too. The filter stores the number or the date, not what you typed, so it keeps working if you change the locale of the workbook, and it is shown in the new locale: a date you typed is always shown as a date. The values ticked in a **By values** filter are also updated to the text the cells show in the new locale.

A date is compared as its [serial number](/features/serial-numbers), so a date that **Equals** another does not match a cell that also has a time of day.

Each filter in the list shows its column and a summary. Use **Edit filter** (the pencil) to change it and **Remove filter** (the trash can) to remove it.

![The Filter drawer with a condition filter and a sort](./filters01.png)

## Sorting

Under **Sort by**, choose a column, then **Ascending** or **Descending**. The rows of the range, except the header, are sorted. In ascending order numbers come first, then text, then TRUE and FALSE, then errors. Descending order reverses that, but empty cells always go last.

Sorting moves only the cells inside the range: cells in other columns, row heights and row styles stay where they are. A range that contains merged cells or an array formula cannot be sorted. Choose **None** to stop sorting; the rows stay in their current order.

## Reapplying a Filter

Filters don't get applied automatically. If you change the cells after a filter is applied, the hidden rows and the order do not change on their own. Click **Reapply** in the drawer, or in the **Filters** menu of the toolbar, to filter and sort the range again.

Unlike Excel, editing a filter in the drawer always filters and sorts the whole range again. Rows inside the range that you hid by hand are shown again, unless the filter hides them.

## The Filters Menu

Once a sheet has a filter, the toolbar button becomes the **Filters** menu. Its icon changes when at least one column is filtered.

- **Clear filter**: removes all the column filters and the sort, so every row is shown. The filter and its header buttons stay.
- **Reapply**: filters and sorts the range again.
- **Delete filter**: removes the filter and shows all its rows. Rows that were sorted stay in their new order.
- **Manage filters**: opens the **Filter** drawer.

![The Filters menu in the toolbar](./filters03.png)

## Good to Know

- [SUBTOTAL](/functions/math_and_trigonometry/subtotal) leaves out the rows that a filter hides, whatever its function number. [AGGREGATE](/functions/math_and_trigonometry/aggregate) leaves them out when its `options` argument is 1, 3, 5 or 7.
- [Conditional formatting](/features/conditional-formatting) rules that compare a cell with the rest of its range, such as top 10, above average, duplicates, color scales and data bars, still count the rows that a filter hides.
- If you insert or delete rows or columns, the filter follows its range. Deleting the header row deletes the filter.
