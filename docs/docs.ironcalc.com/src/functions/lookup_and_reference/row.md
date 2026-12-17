---
layout: doc
outline: deep
lang: en-US
---

# ROW function
## Overview
The ROW function in IronCalc is a lookup & reference formula that is used to query and return the row number of a referenced row or cell.
## Usage
### Syntax
**ROW(<span title="Reference" style="color:#1E88E5">reference</span>) => <span title="Number" style="color:#1E88E5">row</span>**
### Argument descriptions
* *reference* ([cell](/features/value-types#references), [optional](/features/optional-arguments.md)). The cell, row, range, or [Named Range](/features/name-manager.html) for which you wish to find the row number.
### Additional guidance
* When referencing a range that spans several rows, ROW returns the number of each of its rows as one column of values, which [spill](/features/value-types#arrays) into the cells below. A range within a single row returns just that row's number.
* You are also able to reference complete rows instead of individual cells.
* When using a Named Range as a reference, the reference is not case sensitive.
* IronCalc supports the use of both *Absolute* ($A$1) and *Relative* (A1) references.
* Cross-sheet references are also supported.
### Returned value
ROW returns the [number](/features/value-types#numbers) of the specific cell or row which is being referenced. If no reference is included, the row number of the cell where the formula is entered will be returned.
### Error conditions
* A [`#VALUE!`](/features/error-types.html#value) error is returned if the argument is not a reference, for example **=ROW(3)**.
* A [`#REF!`](/features/error-types.html#ref) error is returned if a cell being referenced is deleted.
* A [`#ERROR!`](/features/error-types.html#error) error is returned if more than one argument is given.
## Details
The ROW function returns row numbers, not a count of rows. If you wish to show the number of rows used within a specific range, you can use the [ROWS](/functions/lookup_and_reference/rows) function.
## Examples
### No Cell Reference
When no cell reference is made, the formula uses **=ROW()**. This will output the row number of the cell where the formula is entered.<br><br>For example, if the formula is placed in cell C5, then "5" will be displayed.
### With Cell Reference
When a cell reference is made, the formula uses **=ROW(<span title="Reference" style="color:#1E88E5">Referenced Cell</span>)**. This will then output the row number of the referenced cell, regardless of where the formula is placed in the sheet.<br><br>For example, if F9 is the referenced cell, then "9" will be the output of the formula, regardless of where the formula is placed in the sheet.<br><br>**Note:** references do not have to be specific cells, you can also reference complete rows. For example, **=ROW(9:9)** would also result in an output of "9".
### Range References
The ROW function can also be used to reference a range of cells or rows. When the range spans several rows, the result is one number per row, spilling into the cells below the formula.<br><br>For example, **=ROW(C2:E4)** in A1 will show "2" in A1, "3" in A2 and "4" in A3. To get only the first number, use **=@ROW(C2:E4)**. A range within a single row, such as **=ROW(C7:E7)**, shows just "7".
## Links
* Visit Microsoft Excel's [ROW function](https://support.microsoft.com/en-us/office/row-function-3a63b74a-c4d0-4093-b49a-e76eb49a6d8d) page.
* Both [Google Sheets](https://support.google.com/docs/answer/3093316) and [LibreOffice Calc](https://wiki.documentfoundation.org/Documentation/Calc_Functions/ROW) provide versions of the ROW function.
