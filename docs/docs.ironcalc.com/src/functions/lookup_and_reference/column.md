---
layout: doc
outline: deep
lang: en-US
---

# COLUMN function
## Overview
The COLUMN function in IronCalc is a lookup & reference formula that is used to query and return the column number of a referenced column or cell.
## Usage
### Syntax
**COLUMN(<span title="Reference" style="color:#1E88E5">reference</span>) => <span title="Number" style="color:#1E88E5">column</span>**
### Argument descriptions
* *reference* ([cell](/features/value-types#references), [optional](/features/optional-arguments.md)). The cell, column, range, or [Named Range](/features/name-manager.html) for which you wish to find the column number.
### Additional guidance
* When referencing a range that spans several columns, COLUMN returns the number of each of its columns as one row of values, which [spill](/features/value-types#arrays) into the neighbouring cells to the right. A range within a single column returns just that column's number.
* You are also able to reference complete columns instead of individual cells.
* When using a Named Range as a reference, the reference is not case sensitive.
* IronCalc supports the use of both *Absolute* ($A$1) and *Relative* (A1) references.
* Cross-sheet references are also supported.
### Returned value
COLUMN returns the [number](/features/value-types#numbers) of the specific cell or column which is being referenced. If no reference is included, the column number of the cell where the formula is entered will be returned.
### Error conditions
* A [`#NAME?`](/features/error-types.html#name) error is returned if a Named Range being referenced is deleted.
* A [`#REF!`](/features/error-types.html#ref) error is returned if a cell being referenced is deleted.
* A [`#VALUE!`](/features/error-types.html#value) error is returned if a column being referenced is deleted.
## Details
The COLUMN function returns column numbers, not a count of columns. If you wish to show the number of columns used within a specific range, you can use the [COLUMNS](/functions/lookup_and_reference/columns) function.
## Examples
### No Cell Reference
When no cell reference is made, the formula uses **=COLUMN()**. This will output the column number of the cell where the formula is entered.<br><br>For example, if the formula is placed in cell A1, then "1" will be displayed.
### With Cell Reference
When a cell reference is made, the formula uses **=COLUMN(<span title="Reference" style="color:#1E88E5">Referenced Cell</span>)**. This will then output the column number of the referenced cell, regardless of where the formula is placed in the sheet.<br><br>For example, if B1 is the referenced cell, then "2" will be the output of the formula, regardless of where the formula is placed in the sheet.<br><br>**Note:** references do not have to be specific cells, you can also reference complete columns. For example, **=COLUMN(B:B)** would also result in an output of "2".
### Range References
The COLUMN function can also be used to reference a range of cells or columns. When the range spans several columns, the result is one number per column, spilling into the cells to the right of the formula.<br><br>For example, **=COLUMN(A1:J1)** in A1 will show "1" in A1, "2" in B1, and so on up to "10" in J1. To get only the first number, use **=@COLUMN(A1:J1)**. A range within a single column, such as **=COLUMN(C2:C4)**, shows just "3".
## Links
* Visit Microsoft Excel's [Column function](https://support.microsoft.com/en-us/office/column-function-44e8c754-711c-4df3-9da4-47a55042554b) page.
* Both [Google Sheets](https://support.google.com/docs/answer/3093373) and [LibreOffice Calc](https://wiki.documentfoundation.org/Documentation/Calc_Functions/COLUMN) provide versions of the COLUMN function.