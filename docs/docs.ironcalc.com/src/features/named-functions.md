---
layout: doc
outline: deep
lang: en-US
---

# Named Functions

A **named function** is a formula you write once, give a name and arguments, and then call from any cell like a built-in function. For example, a function `PROFIT(revenue, cost)` with the formula `(revenue - cost) / revenue` lets you write `=PROFIT(200, 150)` instead of repeating the calculation, and gives `0.25`.

<video src="./named-functions.webm" autoplay loop muted playsinline controls aria-label="Creating a PROFIT named function and calling it from a cell"></video>

A named function is a [LAMBDA](/functions/logical/lambda) saved under a name, the same as in Excel's Name Manager. IronCalc's editor is, then, only a friendlier way to write one. Creating a [named range](/features/name-manager) called `PROFIT` with the formula `=LAMBDA(revenue, cost, (revenue - cost) / revenue)` gives exactly the same function.

## Creating a Named Function

1. Click the **Named functions** button in the toolbar. A drawer opens on the right side of the screen.
2. In the footer of the drawer, click **Add new**.
3. Enter a **Function name**. Names are written in upper case as you type.
4. Set the **Scope**:
   - **Workbook (Global)**: the function can be called from every sheet.
   - **A sheet**: the function can only be called from that sheet.
5. Optionally, add a **Description**. It is shown when someone types the function in a cell.
6. Under **Arguments**, click the **+** button once for each argument, and give each one a **Name** and, optionally, a description.
7. Write the **Formula**, using the argument names where the values go: `(revenue - cost) / revenue`.
8. Click **Apply changes** to save, or **Cancel**. <kbd>Ctrl</kbd>+<kbd>Enter</kbd> (<kbd>Cmd</kbd>+<kbd>Enter</kbd> on Mac) also saves.

![The named function editor with PROFIT filled in](./named-functions01.png)

The editor checks the function as you type and shows each problem next to its field. **Apply changes** stays disabled until the function is valid.

::: info
Named ranges and named functions share one drawer. When you click **Add new** from the Name Manager, use the **Range** / **Function** toggle at the top of the form to create a function instead.
:::

## Using a Named Function

Call it in a cell like any other function: `=PROFIT(B2, C2)`. While you type, the Formula Helper suggests it and shows its description and arguments.

![The Formula Helper showing the description and arguments of PROFIT](./named-functions03.png)

A named function can also be passed to functions that take a `LAMBDA`, such as [MAP](/functions/logical/map) or [REDUCE](/functions/logical/reduce): `=MAP(B2:B10, C2:C10, PROFIT)`.

A named function can call itself. With an argument `n`, the formula `IF(n <= 1, 1, n * FACT2(n - 1))` defines `FACT2`, and `=FACT2(5)` gives `120`. Keep the recursion shallow, though: a deep one easily overflows the stack.

## Optional Arguments

Tick the **Optional** checkbox next to an argument to make it optional. Every argument after an optional one is optional too, because arguments are matched by position. In the list, optional arguments are shown in brackets: `GROSS(price, [tax])`.

An argument that is left out is empty. Use [ISOMITTED](/functions/information/isomitted) to give it a default value. With the formula `IF(ISOMITTED(tax), price * 1.21, price * (1 + tax))`, `=GROSS(100)` gives `121` and `=GROSS(100, 0.1)` gives `110`.

## Rules

- A name starts with a letter and contains only letters, numbers and underscores. It cannot look like a cell reference (like `AB12`), and it cannot be the name of a built-in function.
- Named ranges and named functions share their names: a function cannot be called like an existing named range in the same scope.
- Each argument needs a different name. Argument names follow the same rules as function names, and they are case-sensitive in the formula.
- Every name in the formula must be an argument or a function. An argument that the formula does not use is shown as a warning, but the function can still be saved.
- References to cells must include the sheet: `Sheet1!A1`, not `A1`.

## Managing Named Functions

The drawer lists every named function with its arguments, scope, formula and description.

![The Named Functions drawer listing PROFIT](./named-functions02.png)

For each one:

- Click the **pencil button** to edit it. The editor shows how many cells use the function. If you rename it, every formula that calls it is updated.
- Click the **copy button** to duplicate it.
- Click the **trashcan icon** to delete it. Cells that use a deleted function show a [#NAME?](/features/error-types) error.

Use the **search input** to find a function by its name, description or arguments. The **Scope** menu next to it filters by scope, and also chooses whether named ranges, named functions or both are listed.

## Excel Compatibility

Named functions are saved in `.xlsx` files as names with a `LAMBDA` formula, which is how Excel stores them. When you import a workbook from Excel, its `LAMBDA` names appear as named functions. Note that Excel has no place for argument descriptions, so they are lost when a workbook goes through it and back.
