---
layout: doc
outline: deep
lang: en-US
---

# Formatting Values

You can format numbers in **scientific notation**, as **currencies**, **percentages**, or **dates**.

<video src="./formatting-values.webm" autoplay loop muted playsinline controls aria-label="Formatting a column as currency, another as percentages and a third as dates"></video>

## How to Format Values

To change the format of the values:

- Click on the **currency** button (it shows the symbol of your locale's currency, for example **$**) or the **%** button in the toolbar for quick access. The two buttons next to them increase or decrease the number of decimal places.
- Alternatively, click on the **123 dropdown** to select one of the predefined formats:
  - Auto
  - Number
  - Percentage
  - Euro (EUR)
  - Dollar (USD)
  - British Pound (GBP)
  - Short date
  - Long date

![The number format dropdown](./formatting-values01.png)

You can also **create a custom format** directly from the dropdown: choose **Custom**, type the format code and click **Save**.

## Creating Custom Formats

To create a custom format, you need to use a specific formatting string. Here's an example:

![The custom number format dialog](./formatting-values02.png)

- **`"$"#,##0.00`**
  - **`$`**: Displays the dollar symbol. You can replace this with another currency symbol like **€** or **£**.
  - **`#,##0`**: Formats numbers with a thousands separator (`,`).
  - **`.00`**: Ensures two decimal places are always displayed.

### Common Custom Format Examples

- **`"€"#,##0.00`**: Formats numbers as Euros with two decimal places.
- **`0.00%`**: Formats numbers as percentages with two decimal places.
- **`yyyy-mm-dd`**: Displays dates in the year-month-day format.

### Colors

A format can color the value it shows. Put the color name in square brackets at the start of the format: `[Blue]0.00` shows `3` as `3.00` in blue.

A format can have up to four sections separated by semicolons, for positive numbers, negative numbers, zero and text, and each section can have its own color. This is most often used to show negative numbers in red:

- **`#,##0;[Red]-#,##0`**: shows `-1234` as `-1,234` in red, and positive numbers in the normal font color.
- **`0;[Red](0)`**: shows `-4` as `(4)` in red.

The color names are **Black**, **White**, **Red**, **Green**, **Blue**, **Yellow**, **Magenta** and **Cyan**, in upper or lower case. For other colors, use `[Color1]` to `[Color56]`, the numbers of Excel's color palette: `[Color10]` is green.

The color of a format takes precedence over the font color of the cell. A [conditional format](/features/conditional-formatting) that sets the font color takes precedence over both.

For more advanced options, refer to standard number formatting guides.
