---
layout: doc
outline: deep
lang: en-US
---

# AGGREGATE function

## Overview

AGGREGATE is a function of the Math and Trigonometry category that applies one of 19 functions (such as SUM, AVERAGE or LARGE) to a list of values, and can leave out hidden rows, error values and other subtotals.

## Usage

### Syntax

AGGREGATE has two forms. The reference form is used for function numbers 1 to 13:

**AGGREGATE(<span title="Number" style="color:#1E88E5">function_num</span>, <span title="Number" style="color:#1E88E5">options</span>, <span title="Reference" style="color:#1E88E5">ref1</span>, <span title="Reference" style="color:#1E88E5">[ref2]</span>, ...) => <span title="Number" style="color:#1E88E5">aggregate</span>**

The array form is used for function numbers 14 to 19:

**AGGREGATE(<span title="Number" style="color:#1E88E5">function_num</span>, <span title="Number" style="color:#1E88E5">options</span>, <span title="Array" style="color:#1E88E5">array</span>, <span title="Number" style="color:#1E88E5">k</span>) => <span title="Number" style="color:#1E88E5">aggregate</span>**

### Argument descriptions

* *function_num* ([number](/features/value-types#numbers), required). A number from 1 to 19 that selects the function to apply. A value with a fractional part is truncated.

| function_num | Function | Form |
|---|---|---|
| 1 | [AVERAGE](/functions/statistical/average) | reference |
| 2 | [COUNT](/functions/statistical/count) | reference |
| 3 | [COUNTA](/functions/statistical/counta) | reference |
| 4 | [MAX](/functions/statistical/max) | reference |
| 5 | [MIN](/functions/statistical/min) | reference |
| 6 | [PRODUCT](/functions/math_and_trigonometry/product) | reference |
| 7 | [STDEV.S](/functions/statistical/stdev.s) | reference |
| 8 | [STDEV.P](/functions/statistical/stdev.p) | reference |
| 9 | [SUM](/functions/math_and_trigonometry/sum) | reference |
| 10 | [VAR.S](/functions/statistical/var.s) | reference |
| 11 | [VAR.P](/functions/statistical/var.p) | reference |
| 12 | [MEDIAN](/functions/statistical/median) | reference |
| 13 | [MODE.SNGL](/functions/statistical/mode.sngl) | reference |
| 14 | [LARGE](/functions/statistical/large) | array |
| 15 | [SMALL](/functions/statistical/small) | array |
| 16 | [PERCENTILE.INC](/functions/statistical/percentile.inc) | array |
| 17 | [QUARTILE.INC](/functions/statistical/quartile.inc) | array |
| 18 | [PERCENTILE.EXC](/functions/statistical/percentile.exc) | array |
| 19 | [QUARTILE.EXC](/functions/statistical/quartile.exc) | array |

* *options* ([number](/features/value-types#numbers), required). A number from 0 to 7 that selects what is left out. A value with a fractional part is truncated. If the argument is empty, 0 is used.

| options | Leaves out |
|---|---|
| 0 | Nested SUBTOTAL and AGGREGATE functions |
| 1 | Hidden rows, nested SUBTOTAL and AGGREGATE functions |
| 2 | Error values, nested SUBTOTAL and AGGREGATE functions |
| 3 | Hidden rows, error values, nested SUBTOTAL and AGGREGATE functions |
| 4 | Nothing |
| 5 | Hidden rows |
| 6 | Error values |
| 7 | Hidden rows and error values |

* *ref1*, *ref2*, ... (reference, at least one required). The references whose values are aggregated. They must be references: an array or a number gives the [`#VALUE!`](/features/error-types.md#value) error.
* *array* (array or reference, required). The values for function numbers 14 to 19.
* *k* ([number](/features/value-types#numbers), required). The second argument of the selected function: the position for LARGE and SMALL, the percentile for PERCENTILE.INC and PERCENTILE.EXC, and the quartile for QUARTILE.INC and QUARTILE.EXC.

### Nested SUBTOTAL and AGGREGATE

A nested SUBTOTAL or AGGREGATE is a cell in the reference whose own formula contains a SUBTOTAL or an AGGREGATE function. With options 0 to 3 those cells are left out, so a grand total does not count the group totals twice.

For example, a column with two group totals:

| | A | B |
|---|---|---|
| 1 | Apples | 10 |
| 2 | Pears | 20 |
| 3 | Fruit total | `=SUBTOTAL(9,B1:B2)` (30) |
| 4 | Carrots | 5 |
| 5 | Leeks | 15 |
| 6 | Vegetable total | `=AGGREGATE(9,4,B4:B5)` (20) |

* `=SUM(B1:B6)` returns 100: the two totals are counted again.
* `=AGGREGATE(9,0,B1:B6)` returns 50: B3 and B6 are left out.
* `=AGGREGATE(9,4,B1:B6)` returns 100: options 4 to 7 do not leave them out.

A cell is left out if either function appears anywhere in its formula, even in a part that is not evaluated. `=SUBTOTAL(9,B1:B2)+1` and `=IF(FALSE,SUBTOTAL(9,B1:B2),10)` are both left out.

Only the formula of the cell itself matters. A cell that refers to another cell with a SUBTOTAL, such as `=B3`, is not left out, and neither is one that uses a defined name whose formula is a SUBTOTAL.

### Additional guidance

* Hidden rows are left out only in references. An array has no rows to hide, so `=AGGREGATE(14,5,A1:A10*1,1)` takes every value.
* Hidden columns are never left out.
* Error values can be left out of both references and arrays.
* Text, logical values and empty cells in a reference are ignored, except by COUNTA (3), which counts text and logical values.

### Returned value

AGGREGATE returns a [number](/features/value-types#numbers): the result of the selected function over the values that are not left out.

### Error conditions

* If fewer than three arguments are supplied, then AGGREGATE returns the [`#ERROR!`](/features/error-types.md#error) error.
* If *function_num* is not between 1 and 19, or *options* is not between 0 and 7, then AGGREGATE returns the [`#VALUE!`](/features/error-types.md#value) error.
* An error in *function_num* or *options* is propagated.
* For function numbers 1 to 13, an argument that is not a reference gives the [`#VALUE!`](/features/error-types.md#value) error.
* For function numbers 14 to 19, if *k* is missing, is an error or is not a number, then AGGREGATE returns the [`#VALUE!`](/features/error-types.md#value) error.
* If the values contain an error that is not left out, AGGREGATE returns the first of them. COUNT (2) and COUNTA (3) do not return it.
* Otherwise the errors are those of the selected function. For example, AVERAGE of no values is [`#DIV/0!`](/features/error-types.md#div-0) and LARGE with *k* greater than the number of values is [`#NUM!`](/features/error-types.md#num).

<!--@include: ../markdown-snippets/error-type-details.txt-->

## Links

* See also IronCalc's [SUBTOTAL](/functions/math_and_trigonometry/subtotal) function.
* Visit Microsoft Excel's [AGGREGATE function](https://support.microsoft.com/en-us/excel/functions/aggregate-function) page.
* See also the documentation from the Document foundation: [AGGREGATE](https://wiki.documentfoundation.org/Documentation/Calc_Functions/AGGREGATE) and LibreOffice [AGGREGATE](https://help.libreoffice.org/latest/ug/text/scalc/01/func_aggregate.html)
