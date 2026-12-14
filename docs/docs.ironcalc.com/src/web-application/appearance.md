---
layout: doc
outline: deep
lang: en-US
---

# Appearance

::: info
The **Appearance** menu is part of the IronCalc web application. In an embedded [widget](/web-application/about#the-web-application-and-the-widget), the product that embeds it chooses the light or dark theme, see [Embedding IronCalc](/programming/embedding).
:::

IronCalc comes with a light and a dark appearance. It starts in light mode, and you can switch to dark mode if you find it more comfortable, for example when working at night or in a dim room.

## How to Change the Appearance

1. Click **File**.
2. Hover over **Appearance**.
3. Click **Light** or **Dark**.

![The Appearance menu](./appearance01.png)

The change is instant and applies to the whole interface.

![IronCalc in dark mode](./appearance02.png)

Your choice is stored in your browser's **local storage**, so it is remembered every time you open IronCalc in that browser. It applies to **all workbooks**.

## Cell Colors in Dark Mode

A workbook stores a single set of colors, so IronCalc adapts some of them when it displays the workbook in dark mode:

| What | In dark mode |
| --- | --- |
| Text with the automatic color, on a cell without fill | Uses the light text color of the dark theme |
| Text with a color you chose, on a cell without fill | Keeps its hue with the lightness inverted: black becomes white, dark blue becomes light blue. Colors that would still be too dark are lightened further |
| Borders between cells without fill | Adapted in the same way as text |
| Fill colors | Shown as they are |
| Text with a color you chose, on a filled cell | Shown as it is |
| Borders next to a filled cell | A chosen color is shown as it is |

Text with the automatic color on a filled cell is dark on light fills and light on dark fills, in both appearances.

**These changes only affect what you see. The colors saved in your workbook stay the same, so it looks as before in light mode.**

### How the Color Is Calculated

For text and borders that are adapted, each of the red, green and blue values $c$ (0 to 255) goes through two steps.

1. Invert the lightness, keeping the hue:

   $$c' = c + 255 - \max(R, G, B) - \min(R, G, B)$$

2. Measure how bright the new color is:

   $$Y = 0.2126\,R' + 0.7152\,G' + 0.0722\,B'$$

   If $Y < 128$, mix it with white until its brightness reaches 128:

   $$c'' = c' + t \times (255 - c') \qquad \text{where} \qquad t = \dfrac{128 - Y}{255 - Y}$$

For example, this is how some common text and border colors look on a cell without fill:

| In your workbook | In dark mode |
| --- | --- |
| Black `#000000` | `#FFFFFF` |
| Navy `#1F4E79` | `#86B5E0` |
| Red `#FF0000` | `#FF5E5E` |
| Blue `#0000FF` | `#7676FF` |

### Choosing Colors That Work in Both Modes

- Leave the text color automatic unless the color means something, especially on filled cells.
- Do not use a white fill to get the default look: it stays white in dark mode. Remove the fill instead.
- If you set both the fill and the text color of a cell, make sure that they contrast with each other.
