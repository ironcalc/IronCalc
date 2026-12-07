---
layout: doc
outline: deep
lang: en-US
---

# Value Types

Every value in IronCalc, whether you type it in a cell or a formula calculates it, is one of the types below.

| Type                         | Examples                      | [`TYPE`](/functions/information/type) returns |
| ---------------------------- | ----------------------------- | --------------------------------------------- |
| [Number](#numbers)           | `42`, `3.14`, `50%`, a date   | 1                                             |
| [Text](#text)                | `"Hello"`, `'123`             | 2                                             |
| [Boolean](#booleans)         | `TRUE`, `FALSE`               | 4                                             |
| [Error](#errors)             | `#DIV/0!`, `#N/A`             | 16                                            |
| [Array](#arrays)             | `{1,2;3,4}`, `SEQUENCE(3)`    | 64                                            |

A cell that has nothing in it is [empty](#empty-cells). [Ranges](#ranges) and [references](#references) are not values stored in a cell, but they are what you pass to many functions.

## Numbers

Numbers in IronCalc are [IEEE 754 double-precision](https://en.wikipedia.org/wiki/Double-precision_floating-point_format). The largest number is about 1.8 × 10<sup>308</sup>, and a calculation that goes beyond it gives the `#NUM!` error, for example `=1E308*2`.

Numbers keep 15 significant figures when they are converted to text, so `=(1/3)&""` gives `0.333333333333333`, and numbers are compared up to 15 significant figures too. That is why `=0.1+0.2` gives `0.3` and `=IF(0.1+0.2=0.3, "Valid", "Invalid")` gives `Valid`.

The result of a calculation can still contain a tiny difference. `=0.3-0.2-0.1` is shown as `-2.77556E-17` and not as exactly `0`, although `=(0.3-0.2-0.1)=0` is `TRUE`.

When you type a number in a cell, IronCalc recognizes several forms:

- `1e3` is the number 1000, `007` is the number 7, and `50%` is the number 0.5 formatted as a percentage.
- A date such as `12/25/2025` is a number too, see [Dates and Times](#dates).
- How a value is recognized depends on the [locale](/features/settings). For example, with the English locale `1,5` is text and not a number.

### Casting into Numbers

Operators such as `+` and `*`, and most functions, convert their arguments to numbers when they can:

| Value                | As a number                                                         |
| -------------------- | ------------------------------------------------------------------- |
| A number             | The same number                                                     |
| A boolean            | `TRUE` is 1 and `FALSE` is 0: `=TRUE+TRUE` gives `2`                |
| An empty cell        | 0: if `B7` is empty, `=B7+1` gives `1`                              |
| Text that looks like a number | The number: `="123"+1` gives `124`                         |
| Any other text       | The `#VALUE!` error: `="abc"+1` and `=""+1`                         |

Text is converted when it looks like a number, a percentage, a currency amount, a date or a time of the day. Spaces around it are ignored:

- `=" 5 "+0` gives `5`, and `="1e3"+0` gives `1000`.
- `="50%"+1` gives `1.5`, and `="$5"+1` gives `6`.
- `="12:00"+0` gives `0.5`, and `="12/25/2025"+0` gives `46016`.

Some functions are stricter than others. `=SQRT("4")` is `2` and `=SQRT(TRUE)` is `1`, but `=BIN2DEC(TRUE)` gives the `#VALUE!` error.

Functions that add up values, such as [`SUM`](/functions/math_and_trigonometry/sum), treat arguments typed in the formula differently from values that come from cells. A boolean or text typed directly in the formula is converted: `=SUM(1,TRUE)` and `=SUM(1,"1")` both give `2`. A boolean or text in a cell is ignored: if `A1` contains `TRUE`, then `=SUM(1,A1)` gives `1`. In the same way, `=COUNT(A1:A4)` counts only the numbers in the range.

### Dates and Times {#dates}

IronCalc uses numbers to represent dates and times.

The integer part of the number represents the date, as a count of days since the fixed starting date of December 30, 1899.

The fractional part of the number represents the time of day. 0.0 corresponds to 00:00:00 (midnight) and 0.5 corresponds to 12:00:00 (noon).

When you type a date in a cell, it is stored as a number and shown with a date format. Adding 1 to it gives the next day. See [Serial Numbers and Date Systems](/features/serial-numbers) for the details.

## Text

<a id="strings"></a>

Text, also called a string, is a sequence of characters. Write it between double quotes in a formula, such as `="Hello"`. Any character is allowed, and each one counts as one character: `=LEN("héllo")` is `5` and `=LEN("😀")` is `1`.

When you type something in a cell that is not a formula, a number, a boolean or an error, it becomes text. To store something that looks like a number as text, start it with an apostrophe: `'123` is the text `123`.

### Joining and Converting

The `&` operator joins values as text. Numbers and booleans are converted first:

- `="a"&1` gives `a1`.
- `=1&TRUE` gives `1TRUE`.
- `=TRUE&""` gives `TRUE`.

Text is converted to a number when you use it in a calculation, see [Casting into Numbers](#casting-into-numbers).

### Comparing

Text is compared without taking the case into account, and in alphabetical order. `="a"="A"` is `TRUE` and `="apple"<"Banana"` is `TRUE`. To compare the case too, use [`EXACT`](/functions/text/exact): `=EXACT("a","A")` is `FALSE`.

Empty text is not the same as an empty cell. `=ISTEXT("")` is `TRUE`, but `=ISTEXT(B20)` is `FALSE` when `B20` is empty. They do compare as equal: `=""=B20` is `TRUE`.

### Complex Numbers

IronCalc stores a complex number as text, in the form `"1+3i"`. The suffix can also be `j`, as in `"1+3j"`. The functions of the engineering category work with them:

- `=COMPLEX(1,3)` gives `1+3i`, and `=COMPLEX(1,3,"j")` gives `1+3j`.
- `=IMSUM("1+3i","2+i")` gives `3+4i`.

## Booleans

A boolean is a logical value: `TRUE` or `FALSE`. You can type `true` or `False` in a cell, in any case, and it becomes a boolean. The result of a comparison is a boolean as well, for example `=1>0`. The `TRUE()` function gives `TRUE`.

### Casting into Booleans

Functions that expect a condition, such as `IF`, `NOT` and `AND`, convert their arguments:

- A number is `FALSE` when it is 0 and `TRUE` otherwise: `=IF(2,"yes","no")` gives `yes`, `=IF(0,"yes","no")` gives `no` and `=NOT(5)` gives `FALSE`.
- The text `"TRUE"` and `"FALSE"` are converted: `=IF("TRUE","yes","no")` gives `yes`. Any other text gives the `#VALUE!` error: `=IF("abc","yes","no")`.

To turn a boolean into a number, see [Casting into Numbers](#casting-into-numbers).

### Comparing Different Types

Values of different types are never equal: `=TRUE=1` is `FALSE`, and `=1="1"` is `FALSE`. When you compare them with `<` or `>`, numbers come before text, and text comes before booleans: `=1<"a"` is `TRUE`, `="a"<TRUE` is `TRUE` and `=TRUE>1000` is `TRUE`.

## Errors

An error is a value too. Examples are `#DIV/0!`, `#VALUE!` and `#N/A`. All of them are described in [Error Types](/features/error-types).

Errors spread. A formula that uses an error value gives an error: `=1/0+1` gives `#DIV/0!`, and a [`SUM`](/functions/math_and_trigonometry/sum) over a range that contains `#N/A` gives `#N/A`. To handle an error, use [`IFERROR`](/functions/logical/iferror) or one of the `IS` functions: `=IFERROR(1/0,"oops")` gives `oops` and `=ISERROR(1/0)` is `TRUE`. The [`ERROR.TYPE`](/functions/information/error.type) function gives a number for each kind of error, for example `=ERROR.TYPE(1/0)` gives `2`.

### Errors and Text

If you type `#N/A` in a cell, the cell contains the error `#N/A`. A formula that gives the text `"#N/A"` does not give the error: `="#N/A"+0` gives `#VALUE!`.

## Empty Cells

An empty cell is neither the number 0 nor empty text, but it behaves as both when it is used in a formula. If `B7` is empty:

- `=B7+1` gives `1`, `=B7=0` is `TRUE`.
- `=B7&"x"` gives `x`, `=B7=""` is `TRUE`.
- `=ISBLANK(B7)` is `TRUE`, while `=ISBLANK("")` is `FALSE`.

## Arrays

An array is a grid of values, with rows and columns. It can hold values of different types, and you can write one directly in a formula. Separate the columns with commas, and the rows with semicolons:

- `={1,2,3}` is one row with three values.
- `={1,2;3,4}` is a grid of two rows and two columns.
- `={1,"a",TRUE}` mixes a number, text and a boolean.

Functions can return arrays too, for example `=SEQUENCE(3)`, which gives the numbers 1, 2 and 3 in a column. When a formula gives an array, its values **spill** into the neighbouring cells. If one of those cells is not empty, or the array would not fit in the sheet, the result is the `#SPILL!` error. To refer to a whole spilled array, write `#` after the cell that holds the formula: if `Z7` contains `=SEQUENCE(3)`, then `=SUM(Z7#)` gives `6`.

Operators work on arrays value by value. `={1,2,3}+1` gives `2`, `3` and `4`. When the sizes are different, a row or a column is repeated: `={1,2,3}+{10;20}` gives a grid of two rows, `11, 12, 13` and `21, 22, 23`. Comparisons work in the same way: `={1,2}={1,3}` gives `TRUE` and `FALSE`.

## Ranges

A range is a rectangular block of cells, for example `A1:B3`. You pass ranges to functions: `=SUM(A1:A3)` adds up the cells of the range, `=ROWS(A1:B3)` gives `3` and `=COLUMNS(A1:C2)` gives `3`.

A range can come from another sheet, such as `Sheet2!A1:A3`. A range that spans several sheets, like `Sheet1:Sheet2!A1`, is not supported and gives an error.

When a formula gives a range as its result, the values spill like an array and keep their types. If `A1` contains `TRUE`, `A2` the text `1` and `A3` the number 5, then `=A1:A3` shows a boolean, a text and a number. Operators work on ranges value by value: `=A1:A3*2` gives `2`, `2` and `10`.

## References

A reference points to a cell or a range. When a formula uses a reference as a value, such as `=A3+1`, it reads the value stored there. Some functions work with the reference itself:

- `=ROW(A3)` gives `3`, and `=ISREF(A1)` is `TRUE` while `=ISREF(1)` is `FALSE`.
- `=INDIRECT("A3")` builds a reference from text, so `=INDIRECT("A3")+1` is the value of `A3` plus one.
- `=OFFSET(A3,0,0,2,1)` gives a reference to a range of two cells that starts at `A3`.

A [named range](/features/name-manager) is a name for a reference. A reference to a cell on another sheet is written with the name of the sheet, as in `=Sheet2!A1`.

## Lambda Functions

A `LAMBDA` is a value that holds a calculation. You call it by writing its arguments after it: `=LAMBDA(x,x+1)(2)` gives `3`. A `LAMBDA` that is not called cannot be shown in a cell, so `=LAMBDA(x,x+1)` gives the `#CALC!` error. See [Error Types](/features/error-types).
