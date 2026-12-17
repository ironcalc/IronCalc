---
layout: doc
outline: deep
lang: en-US
---

# ROWS function
## Overview
The ROWS function in IronCalc is a lookup & reference formula that is used to query and return the number of rows in a particular range or array.
## Usage
### Syntax
**ROWS(<span title="Reference" style="color:#1E88E5">reference</span>) => <span title="Number" style="color:#1E88E5">rows</span>**
### Argument descriptions
* *reference* ([cell](/features/value-types#references)). The cells, rows, range, [Named Range](/features/name-manager.html) or [array](/features/value-types#arrays) which you wish to evaluate.
### Additional guidance
* When using ROWS a reference must be included.
* You are able to reference complete rows, complete columns or individual cells.
* Arrays are also accepted, including the result of another function. For example, **=ROWS(SEQUENCE(3))** returns "3". Any other single value counts as one row.
* When using a Named Range as a reference, the reference is not case sensitive.
* IronCalc supports the use of both *Absolute* ($A$1) and *Relative* (A1) references.
* Cross-sheet references are also supported.
* When referencing a range of rows or cells, if a cell or row within the range is deleted the count will automatically adjust. However, if the cell or row that is explicitly referenced is deleted an error will be thrown.
### Returned value
ROWS returns the [number](/features/value-types#numbers) of rows in the reference or array.
### Error conditions
* [`#ERROR!`](/features/error-types.html#error) is returned if no reference, or more than one, is included.
* [`#REF!`](/features/error-types.html#ref) is returned if a cell or row being referenced is deleted.
* An error in the argument is passed through. For example, **=ROWS(1/0)** returns [`#DIV/0!`](/features/error-types.html#div-0).
## Details
The ROWS function returns a count of rows. If you wish to show the row numbers themselves, you can use the [ROW](/functions/lookup_and_reference/row) function.
## Examples
### Basic Range
When a range of cells is referenced, only the number of rows will display.<br><br>For example **=ROWS(A1:A3)** and **=ROWS(C5:E7)** will both output a value of "3".
### Named Ranges
A Named Range is counted like the range it refers to.<br><br>For example, if **Range1** refers to B2:D5, **=ROWS(Range1)** will output "4".
### Arrays
An array counts its own rows. For example, **=ROWS({1;2;3})** will output "3", and **=ROWS(FILTER(A1:A3,A1:A3>1))** counts only the rows that FILTER keeps.
### Single Cell & Single Row References
When a single cell is referenced, such as **=ROWS(G1)**, an Output of "1" will always be the result. This result will also return when referencing single rows, for example **=ROWS(7:7)**.
## Links
* Visit Microsoft Excel's [ROWS function](https://support.microsoft.com/en-us/office/rows-function-b592593e-3fc2-47f2-bec1-bda493811597) page.
* Both [Google Sheets](https://support.google.com/docs/answer/3093382) and [LibreOffice Calc](https://wiki.documentfoundation.org/Documentation/Calc_Functions/ROWS) provide versions of the ROWS function.
