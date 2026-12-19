// Visual regression tests for WorksheetCanvas. Each scenario builds a model,
// renders it through the real renderer onto a real canvas, and compares the
// PNG with the committed golden in screenshots/ — open those files to see
// exactly what each test protects.
//
// On failure, <name>.new.png and <name>.diff.png land next to the golden.
// To accept an intended change: UPDATE_SCREENSHOTS=1 npx vitest run

import { BorderStyle, BorderType, type Model } from "@ironcalc/wasm";
import { test } from "vitest";
import { testDarkThemeVars, testThemeVars } from "./fakeDom";
import { newModel, renderToCanvas } from "./harness";
import { expectScreenshot } from "./screenshot";

function cell(row: number, column: number, width = 1, height = 1) {
  return { sheet: 0, row, column, width, height };
}

// The screenshots are cropped to the cell area (no row/column headers), so
// every scenario labels its top-left visible cell with a formula that
// resolves to the cell's own reference ("A1", "E1", ...): the screenshot
// tells you where in the sheet you are, and it exercises the formula engine.
function labelTopLeftCell(model: Model, row = 1, column = 1): void {
  model.setUserInput(0, row, column, "=ADDRESS(ROW(),COLUMN(),4)");
}

test("text spills right and is blocked by a non-empty neighbour", async () => {
  const model = await newModel();
  labelTopLeftCell(model);
  // B2 spills over the empty C2 and D2
  model.setUserInput(0, 2, 2, "A very long text that spills right");
  // B4 has the same text but C4 is occupied: it must clip at the cell edge
  model.setUserInput(0, 4, 2, "A very long text that spills right");
  model.setUserInput(0, 4, 3, "STOP");
  // B6 is right-aligned, so it spills into the empty A6 to its left
  model.setUserInput(0, 6, 2, "Spills to the left");
  model.updateRangeStyle(cell(6, 2), "alignment.horizontal", "right");

  await expectScreenshot(
    await renderToCanvas(model),
    "spill-right-and-blocked",
  );
});

test("text spills in from a cell scrolled out of the viewport", async () => {
  const model = await newModel();
  labelTopLeftCell(model, 1, 5);
  // Long text in B2; the viewport starts at column E, so column B is off
  // screen to the left but its text must still spill into view
  model.setUserInput(
    0,
    2,
    2,
    "A very long text that starts off screen and spills into the viewport",
  );
  // Same, but here D4 is non-empty: the spill must stop before the viewport
  model.setUserInput(0, 4, 2, "A very long text that starts off screen");
  model.setUserInput(0, 4, 4, "STOP");
  model.setTopLeftVisibleCell(1, 5);

  await expectScreenshot(
    await renderToCanvas(model),
    "spill-from-off-viewport",
  );
});

test("wrapped text, font sizes and vertical alignment", async () => {
  const model = await newModel();
  labelTopLeftCell(model);
  model.setRowsHeight(0, 2, 2, 80);
  // B2 wraps inside the cell
  model.setUserInput(0, 2, 2, "Wrapped text with quite a few words in it");
  model.updateRangeStyle(cell(2, 2), "alignment.wrap_text", "true");
  // C2 does not wrap: with the taller row it sits at the bottom by default
  model.setUserInput(0, 2, 3, "bottom");
  // D2 is centered vertically
  model.setUserInput(0, 2, 4, "center");
  model.updateRangeStyle(cell(2, 4), "alignment.vertical", "center");
  // B4 has a bigger font than the row: larger metrics, spills further
  model.setUserInput(0, 4, 2, "Large font text");
  model.updateRangeStyle(cell(4, 2), "font.size", "24");

  await expectScreenshot(await renderToCanvas(model), "wrap-and-font-sizes");
});

test("merged cells with frozen rows and columns", async () => {
  const model = await newModel();
  labelTopLeftCell(model);
  model.setFrozenRowsCount(0, 2);
  model.setFrozenColumnsCount(0, 1);
  // A merged range in the scrolling pane, with a fill and centered text
  model.setUserInput(0, 4, 3, "Merged C4:E5");
  model.updateRangeStyle(cell(4, 3, 3, 2), "fill.color", "#FFF2CC");
  model.updateRangeStyle(cell(4, 3, 3, 2), "alignment.horizontal", "center");
  model.mergeCells(cell(4, 3, 3, 2));
  // A vertical merge that straddles the frozen-rows boundary (rows 2-4)
  model.setUserInput(0, 2, 2, "Straddles");
  model.mergeCells(cell(2, 2, 1, 3));
  // Text next to the merged range must not spill into it
  model.setUserInput(0, 5, 2, "Text that would spill into the merge");

  await expectScreenshot(await renderToCanvas(model), "merged-and-frozen");
});

test("merged range renders when its anchor is scrolled out of view", async () => {
  const model = await newModel();
  labelTopLeftCell(model, 4, 1);
  // Anchor at B2, merged down to row 6; scrolling to row 4 hides the anchor
  // but the visible part of the range must still paint its fill and text
  model.setUserInput(0, 2, 2, "Tall merge");
  model.updateRangeStyle(cell(2, 2, 2, 5), "fill.color", "#D9EAD3");
  model.mergeCells(cell(2, 2, 2, 5));
  model.setTopLeftVisibleCell(4, 1);

  await expectScreenshot(await renderToCanvas(model), "merged-anchor-off-view");
});

test("right-aligned text spills in from a cell right of the viewport", async () => {
  const model = await newModel();
  labelTopLeftCell(model);
  // Columns A-D are visible; F2 is off screen to the right but its
  // right-aligned text must spill left into the viewport
  model.setUserInput(
    0,
    2,
    6,
    "A long right-aligned text that enters the viewport from the right",
  );
  model.updateRangeStyle(cell(2, 6), "alignment.horizontal", "right");
  // Same, but E4 is non-empty: the spill must stop before the viewport
  model.setUserInput(
    0,
    4,
    6,
    "A long right-aligned text that is blocked by E4",
  );
  model.updateRangeStyle(cell(4, 6), "alignment.horizontal", "right");
  model.setUserInput(0, 4, 5, "STOP");

  await expectScreenshot(await renderToCanvas(model), "spill-from-the-right");
});

test("bold text, colors and borders", async () => {
  const model = await newModel();
  labelTopLeftCell(model);
  // B2: bold text at a larger font size
  model.setUserInput(0, 2, 2, "Bold 18px");
  model.updateRangeStyle(cell(2, 2), "font.b", "true");
  model.updateRangeStyle(cell(2, 2), "font.size", "18");
  // B4: colored text on a colored background
  model.setUserInput(0, 4, 2, "Colored");
  model.updateRangeStyle(cell(4, 2), "font.color", "#C0392B");
  model.updateRangeStyle(cell(4, 2), "fill.color", "#FDEBD0");
  // D2: a double outer border on a single cell
  model.setAreaWithBorder(cell(2, 4), {
    item: { style: BorderStyle.Double, color: "#000000" },
    type: BorderType.Outer,
  });
  // C6:D7: medium borders on every edge, inner ones included
  model.setAreaWithBorder(cell(6, 3, 2, 2), {
    item: { style: BorderStyle.Medium, color: "#1F618D" },
    type: BorderType.All,
  });

  await expectScreenshot(await renderToCanvas(model), "bold-colors-borders");
});

test("number format colors", async () => {
  const model = await newModel();
  labelTopLeftCell(model);
  const negativeInRed = "#,##0.00;[Red]\\-#,##0.00";
  // B2 is negative: red. B3 is positive: the first section sets no color
  model.setUserInput(0, 2, 2, "-42.1");
  model.setUserInput(0, 3, 2, "42.1");
  model.updateRangeStyle(cell(2, 2, 1, 2), "num_fmt", negativeInRed);
  // B4 has a blue font, but the number format color wins
  model.setUserInput(0, 4, 2, "-42.1");
  model.updateRangeStyle(cell(4, 2), "num_fmt", negativeInRed);
  model.updateRangeStyle(cell(4, 2), "font.color", "#0000FF");
  // B5: a numbered color on a fill
  model.setUserInput(0, 5, 2, "7");
  model.updateRangeStyle(cell(5, 2), "num_fmt", "[Color10]0");
  model.updateRangeStyle(cell(5, 2), "fill.color", "#FFF2CC");

  await expectScreenshot(await renderToCanvas(model), "number-format-colors");
});

test("number format color of a merged range whose anchor is out of view", async () => {
  const model = await newModel();
  labelTopLeftCell(model, 4, 1);
  // The anchor B2 is scrolled out of view: its text and color come from the
  // engine, not from the blocks of the frame
  model.setUserInput(0, 2, 2, "-5");
  model.updateRangeStyle(cell(2, 2), "num_fmt", "0;[Blue]-0");
  model.mergeCells(cell(2, 2, 2, 5));
  model.setTopLeftVisibleCell(4, 1);

  await expectScreenshot(
    await renderToCanvas(model),
    "number-format-color-merged-anchor-off-view",
  );
});

test("merging cells with different fills paints only the anchor fill", async () => {
  const model = await newModel();
  labelTopLeftCell(model);
  // B2 is yellow and C2 red; merging B2:C2 with the yellow B2 as anchor
  // must paint the whole merged rectangle yellow — no red from the covered
  // cell may bleed through at the edges
  model.setUserInput(0, 2, 2, "Merged B2:C2");
  model.updateRangeStyle(cell(2, 2), "fill.color", "#FFFF00");
  model.updateRangeStyle(cell(2, 3), "fill.color", "#FF0000");
  model.mergeCells(cell(2, 2, 2, 1));
  // The same vertically: B4 yellow over a red B5
  model.setUserInput(0, 4, 2, "Merged B4:B5");
  model.updateRangeStyle(cell(4, 2), "fill.color", "#FFFF00");
  model.updateRangeStyle(cell(5, 2), "fill.color", "#FF0000");
  model.mergeCells(cell(4, 2, 1, 2));

  await expectScreenshot(await renderToCanvas(model), "merge-covers-fills");
});

test("wrapped text inside a merged range", async () => {
  const model = await newModel();
  labelTopLeftCell(model);
  // B2:C4 merged with wrapping: the text must wrap at the merged width
  // (not the cell width) and never spill outside the merged rectangle
  model.setUserInput(
    0,
    2,
    2,
    "A wrapped paragraph inside a merged range stays within its rectangle",
  );
  model.updateRangeStyle(cell(2, 2, 2, 3), "alignment.wrap_text", "true");
  model.updateRangeStyle(cell(2, 2, 2, 3), "fill.color", "#E8EAF6");
  model.mergeCells(cell(2, 2, 2, 3));

  await expectScreenshot(await renderToCanvas(model), "wrap-inside-merge");
});

// Cells and borders without a color follow the theme's default text color,
// so they stay readable in dark mode
test.each([
  ["light", testThemeVars],
  ["dark", testDarkThemeVars],
])("default text and border colors in %s mode", async (mode, themeVars) => {
  const model = await newModel();
  labelTopLeftCell(model);
  // B2: never styled
  model.setUserInput(0, 2, 2, "Default text");
  // B4: colored, then reset to default like the color picker does
  model.setUserInput(0, 4, 2, "Reset to default");
  model.updateRangeStyle(cell(4, 2), "font.color", "#C0392B");
  model.updateRangeStyle(cell(4, 2), "font.color", "");
  // B6: an explicit color keeps its hue; in dark mode its lightness flips
  model.setUserInput(0, 6, 2, "Red text");
  model.updateRangeStyle(cell(6, 2), "font.color", "#C0392B");
  // D2:D3: a colored border, then D5:D6 with no color, which must not
  // inherit the previous stroke color
  model.setAreaWithBorder(cell(2, 4, 1, 2), {
    item: { style: BorderStyle.Medium, color: "#1F618D" },
    type: BorderType.Outer,
  });
  model.setAreaWithBorder(cell(5, 4, 1, 2), {
    item: { style: BorderStyle.Medium },
    type: BorderType.Outer,
  });

  await expectScreenshot(
    await renderToCanvas(model, { themeVars }),
    `default-colors-${mode}`,
  );
});

// Every border style, with and without a fill, in both themes: wide lines
// meet at their corners, double borders are two nested rectangles, the
// band between them and the gaps of the dashed styles show the fill (or
// the background, never the grid line or the page behind the canvas), and
// free ends are squared off over the grid line. Borders without a colour
// follow the theme's default text color.
test.each([
  ["light", testThemeVars],
  ["dark", testDarkThemeVars],
])("borders of every style in %s mode", async (mode, themeVars) => {
  const model = await newModel();
  labelTopLeftCell(model);
  const border = (
    range: ReturnType<typeof cell>,
    style: BorderStyle,
    type: BorderType,
    color?: string,
  ) => model.setAreaWithBorder(range, { item: { style, color }, type });
  // B2: thin outline in the default colour; D2: medium outline on a fill
  border(cell(2, 2), BorderStyle.Thin, BorderType.Outer);
  model.updateRangeStyle(cell(2, 4), "fill.color", "#FDEBD0");
  border(cell(2, 4), BorderStyle.Medium, BorderType.Outer, "#1F618D");
  // B4:C5: double outline on a filled range, crossed by its inner grid
  // lines; E4:F5: every border double, so the doubles share edges
  model.updateRangeStyle(cell(4, 2, 2, 2), "fill.color", "#E8C04A");
  border(cell(4, 2, 2, 2), BorderStyle.Double, BorderType.Outer, "#2E3B4E");
  border(cell(4, 5, 2, 2), BorderStyle.Double, BorderType.All);
  // Row 7: a thick top border with free ends, then the dashed styles
  border(cell(7, 2), BorderStyle.Thick, BorderType.Top, "#C0392B");
  border(cell(7, 3), BorderStyle.Dotted, BorderType.Outer, "#7D3C98");
  border(cell(7, 4), BorderStyle.MediumDashed, BorderType.Outer, "#1E8449");
  border(cell(7, 5), BorderStyle.MediumDashDot, BorderType.Outer, "#B9770E");
  border(cell(7, 6), BorderStyle.MediumDashDotDot, BorderType.Outer);
  // Row 9: a slanted dash-dot outline on a fill, a double top border with
  // free ends, and a thick border between two different fills
  model.updateRangeStyle(cell(9, 2), "fill.color", "#D9EAD3");
  border(cell(9, 2), BorderStyle.SlantDashDot, BorderType.Outer, "#1F618D");
  border(cell(9, 3), BorderStyle.Double, BorderType.Top, "#2E3B4E");
  model.updateRangeStyle(cell(9, 4), "fill.color", "#D6EAF8");
  model.updateRangeStyle(cell(9, 5), "fill.color", "#FADBD8");
  border(cell(9, 4), BorderStyle.Thick, BorderType.Right, "#2E3B4E");

  await expectScreenshot(
    await renderToCanvas(model, { themeVars, width: 610, height: 280 }),
    `borders-${mode}`,
  );
});

// The same sheet at 50% and 150%: a 750x450 CSS viewport shows 1500x900
// sheet pixels at 50% and 500x300 at 150%. The canvas renders at the zoomed
// resolution (text is drawn at the zoomed size, not scaled up as pixels), so
// the screenshots are sharp at both levels and show the usual styles: fills,
// colored and bold text, links, borders, a merge and wrapped text.
test.each([
  ["50", 0.5, 1500, 900],
  ["150", 1.5, 500, 300],
])(
  "colors, links and borders at %s%% zoom",
  async (name, zoom, width, height) => {
    const model = await newModel();
    labelTopLeftCell(model);
    // B2: bold colored text on a fill
    model.setUserInput(0, 2, 2, "Bold on fill");
    model.updateRangeStyle(cell(2, 2), "font.b", "true");
    model.updateRangeStyle(cell(2, 2), "font.color", "#C0392B");
    model.updateRangeStyle(cell(2, 2), "fill.color", "#FDEBD0");
    // C2: a number formatted as a percentage, right-aligned by default
    model.setUserInput(0, 2, 3, "0.4567");
    model.updateRangeStyle(cell(2, 3), "num_fmt", "0.00%");
    // B4: an external link with a label, C4: an internal one
    model.setCellLink(
      0,
      4,
      2,
      { type: "External", target: "https://www.ironcalc.com" },
      "IronCalc",
    );
    model.setCellLink(
      0,
      4,
      3,
      { type: "Internal", location: "A1" },
      "Go to A1",
    );
    // D2: a double border; B6:C7: medium borders on every edge
    model.setAreaWithBorder(cell(2, 4), {
      item: { style: BorderStyle.Double, color: "#000000" },
      type: BorderType.Outer,
    });
    model.setAreaWithBorder(cell(6, 2, 2, 2), {
      item: { style: BorderStyle.Medium, color: "#1F618D" },
      type: BorderType.All,
    });
    // D4:E5: a merged range with a fill and centered text
    model.setUserInput(0, 4, 4, "Merged");
    model.updateRangeStyle(cell(4, 4, 2, 2), "fill.color", "#D9EAD3");
    model.updateRangeStyle(cell(4, 4, 2, 2), "alignment.horizontal", "center");
    model.updateRangeStyle(cell(4, 4, 2, 2), "alignment.vertical", "center");
    model.mergeCells(cell(4, 4, 2, 2));
    // D6: wrapped text in a taller row
    model.setRowsHeight(0, 6, 7, 40);
    model.setUserInput(0, 6, 4, "Wrapped text in a taller row");
    model.updateRangeStyle(cell(6, 4), "alignment.wrap_text", "true");

    await expectScreenshot(
      await renderToCanvas(model, { width, height, zoom }),
      `zoom-${name}`,
    );
  },
);

test("autofilter header buttons", async () => {
  const model = await newModel();
  labelTopLeftCell(model);
  // B2:E5 with one header of each kind: no criteria (gray list filter), a
  // filter (list filter with a dot), the sort column (A-Z arrow) and both
  const headers = ["Name", "A long header that is clipped", "Amount", "Total"];
  headers.forEach((text, index) => {
    model.setUserInput(0, 2, 2 + index, text);
  });
  // A right-aligned header: its text ends before the button
  model.updateRangeStyle(cell(2, 4), "alignment.horizontal", "right");
  for (let row = 3; row <= 5; row += 1) {
    model.setUserInput(0, row, 2, `item ${row}`);
    model.setUserInput(0, row, 4, `${row * 10}`);
  }
  // Sorted by "Amount"; "Total" has a filter and "A long header" too
  model.setAutoFilter(0, {
    range: "B2:E5",
    sort: { column: 2, descending: false },
    columns: [
      { column: 1, filter: { type: "Values", values: [], blanks: true } },
    ],
  });
  await expectScreenshot(await renderToCanvas(model), "auto-filter-buttons");

  model.setAutoFilter(0, {
    range: "B2:E5",
    sort: { column: 3, descending: false },
    columns: [
      { column: 3, filter: { type: "Values", values: [], blanks: true } },
    ],
  });
  // The header row is frozen and the sheet scrolled: the buttons stay
  model.setFrozenRowsCount(0, 2);
  model.setTopLeftVisibleCell(4, 3);
  await expectScreenshot(
    await renderToCanvas(model),
    "auto-filter-buttons-frozen",
  );
});

test("autofilter header buttons with merged cells", async () => {
  const model = await newModel();
  labelTopLeftCell(model);
  // B2:E5 where C2:D2 is a merged header cell: it has a single button, at
  // its end, that is the one of column C (which has a filter)
  ["Name", "A merged header", "", "Total"].forEach((text, index) => {
    model.setUserInput(0, 2, 2 + index, text);
  });
  model.mergeCells(cell(2, 3, 2, 1));
  for (let row = 3; row <= 5; row += 1) {
    model.setUserInput(0, row, 2, `item ${row}`);
    model.setUserInput(0, row, 3, `${row * 10}`);
  }
  model.setAutoFilter(0, {
    range: "B2:E5",
    sort: null,
    columns: [
      { column: 1, filter: { type: "Values", values: [], blanks: true } },
    ],
  });
  await expectScreenshot(
    await renderToCanvas(model),
    "auto-filter-buttons-merged",
  );
});
