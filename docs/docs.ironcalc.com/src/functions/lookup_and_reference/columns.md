---
layout: doc
outline: deep
lang: en-US
---

# COLUMNS function
## Overview
The COLUMNS function in IronCalc is a lookup & reference formula that is used to query and return the number of columns in a particular range or array.
## Usage
### Syntax
**COLUMNS(<span title="Reference" style="color:#1E88E5">reference</span>) => <span title="Number" style="color:#1E88E5">columns</span>**
### Argument descriptions
* *reference* ([cell](/features/value-types#references)). The cells, columns, range, [Named Range](/features/name-manager.html) or [array](/features/value-types#arrays) which you wish to evaluate.
### Additional guidance
* When using COLUMNS a reference must be included.
* You are able to reference complete columns, complete rows or individual cells.
* Arrays are also accepted, including the result of another function. For example, **=COLUMNS(SEQUENCE(1,4))** returns "4". Any other single value counts as one column.
* When using a Named Range as a reference, the reference is not case sensitive.
* IronCalc supports the use of both *Absolute* ($A$1) and *Relative* (A1) references.
* Cross-sheet references are also supported.
* When referencing a range of columns or cells, if a cell or column within the range is deleted the count will automatically adjust. However, if the cell or column that is explicitly referenced is deleted an error will be thrown.
### Returned value
COLUMNS returns the [number](/features/value-types#numbers) of columns in the reference or array.
### Error conditions
* [`#ERROR!`](/features/error-types.html#error) is returned if no reference, or more than one, is included.
* [`#REF!`](/features/error-types.html#ref) is returned if a cell or column being referenced is deleted.
* An error in the argument is passed through. For example, **=COLUMNS(1/0)** returns [`#DIV/0!`](/features/error-types.html#div-0).
## Details
The COLUMNS function returns a count of columns. If you wish to show the column numbers themselves, you can use the [COLUMN](/functions/lookup_and_reference/column) function.
## Examples
### Basic Range
When a range of cells is referenced, only the number of columns will display.<br><br>For example **=COLUMNS(A1:C1)** and **=COLUMNS(C1:E1)** will both output a value of "3".
### Named Ranges
A Named Range is counted like the range it refers to.<br><br>For example, if **Range1** refers to B2:D5, **=COLUMNS(Range1)** will output "3".
### Arrays
An array counts its own columns. For example, **=COLUMNS({1,2,3,4})** will output "4".
### Single Cell & Single Column References
When a single cell is referenced, such as **=COLUMNS(G1)**, an Output of "1" will always be the result. This result will also return when referencing single columns, for example **=COLUMNS(G:G)**.
## Links
* Visit Microsoft Excel's [COLUMNS function](https://support.microsoft.com/en-us/office/columns-function-4e8e7b4e-e603-43e8-b177-956088fa48ca) page.
* Both [Google Sheets](https://support.google.com/docs/answer/3093374) and [LibreOffice Calc](https://wiki.documentfoundation.org/Documentation/Calc_Functions/COLUMNS) provide versions of the COLUMNS function.
