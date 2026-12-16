// Unit tests for the geometry of the DOM overlays (the selection outline,
// the area outline and the autofill handle). These are HTML elements laid on
// top of the canvas, so the screenshot tests never see them; here the real
// WorksheetCanvas renders against the fake DOM and the tests assert the
// exact pixel geometry it assigned to the overlay styles.
//
// The interesting cases are frozen panes: overlays must be laid out in
// *screen* geometry, where rows/columns scrolled behind the frozen separator
// take no space, not in sheet geometry (the plain sum of cell sizes).

import { readFile } from "node:fs/promises";
import { expect, test, vi } from "vitest";
import {
  headerColumnWidth,
  headerRowHeight,
} from "../../src/components/WorksheetCanvas/constants";
import { newModel, renderWorksheet } from "./harness";

// Default cell geometry (base/src/constants.rs) and the frozen-pane
// separator (worksheetCanvas.ts, not importable here: that module needs the
// fake DOM installed before it loads)
const COLUMN_WIDTH = 90;
const ROW_HEIGHT = 25;
const FROZEN_SEPARATOR = 3;

const px = (value: string): number => {
  expect(value).toMatch(/^-?[\d.]+px$/);
  return Number(value.slice(0, -2));
};

const rect = (element: HTMLElement) => ({
  left: px(element.style.left),
  top: px(element.style.top),
  width: px(element.style.width),
  height: px(element.style.height),
});

// The handle div is centered on its corner: left = x - width / 2 - 1, and
// the fake getBoundingClientRect reports a 6x6 handle
const handleCorner = (element: HTMLElement) => ({
  x: px(element.style.left) + 4,
  y: px(element.style.top) + 4,
});

function cell(row: number, column: number, width = 1, height = 1) {
  return { sheet: 0, row, column, width, height };
}

// Screen x of the left edge of a column in the top-left pane
const columnX = (column: number): number =>
  headerColumnWidth + (column - 1) * COLUMN_WIDTH;
// Screen y of the top edge of a row in the top-left pane
const rowY = (row: number): number => headerRowHeight + (row - 1) * ROW_HEIGHT;

test("a single selected cell: outline hugs the cell, handle on its corner", async () => {
  const model = await newModel();
  model.setSelectedCell(2, 2);
  const { worksheet } = await renderWorksheet(model);

  const [x, y] = [columnX(2), rowY(2)];
  expect(rect(worksheet.cellOutline)).toEqual({
    left: x - 1,
    top: y - 1,
    width: COLUMN_WIDTH - 1,
    height: ROW_HEIGHT - 1,
  });
  // A single cell shows no area outline
  expect(worksheet.areaOutline.style.visibility).toBe("hidden");
  expect(handleCorner(worksheet.cellOutlineHandle)).toEqual({
    x: x + COLUMN_WIDTH,
    y: y + ROW_HEIGHT,
  });
});

test("a selected merged cell: outline covers the merged rectangle", async () => {
  const model = await newModel();
  // B2:C3 merged, 2 columns by 2 rows
  model.mergeCells(cell(2, 2, 2, 2));
  model.setSelectedCell(2, 2);
  const { worksheet } = await renderWorksheet(model);

  const [x, y] = [columnX(2), rowY(2)];
  expect(rect(worksheet.cellOutline)).toEqual({
    left: x - 1,
    top: y - 1,
    width: 2 * COLUMN_WIDTH - 1,
    height: 2 * ROW_HEIGHT - 1,
  });
  expect(worksheet.areaOutline.style.visibility).toBe("hidden");
  expect(handleCorner(worksheet.cellOutlineHandle)).toEqual({
    x: x + 2 * COLUMN_WIDTH,
    y: y + 2 * ROW_HEIGHT,
  });
});

// Five frozen rows, scrolled down so rows 6-14 are hidden behind the frozen
// separator, and B3:B18 merged across the frozen line. On screen the merged
// cell spans rows 3-5 (frozen), the separator and rows 15-18 — NOT the sum
// of its sixteen row heights.
test("a merged cell across the frozen line: outline spans only the visible rows", async () => {
  const model = await newModel();
  model.setFrozenRowsCount(0, 5);
  model.setTopLeftVisibleCell(15, 1);
  model.mergeCells(cell(3, 2, 1, 16));
  model.setSelectedCell(3, 2);
  const { worksheet } = await renderWorksheet(model, { height: 300 });

  const [x, y] = [columnX(2), rowY(3)];
  // Rows 3-5 in the frozen pane, then the separator, then rows 15-18
  const heightOnScreen = 3 * ROW_HEIGHT + FROZEN_SEPARATOR + 4 * ROW_HEIGHT;
  expect(rect(worksheet.cellOutline)).toEqual({
    left: x - 1,
    top: y - 1,
    width: COLUMN_WIDTH - 1,
    height: heightOnScreen - 1,
  });
  expect(worksheet.areaOutline.style.visibility).toBe("hidden");
  // The handle sits on the on-screen bottom-right corner of B18
  expect(handleCorner(worksheet.cellOutlineHandle)).toEqual({
    x: x + COLUMN_WIDTH,
    y: y + heightOnScreen,
  });
});

// Six frozen rows, scrolled down to row 35, and B4:B34 merged: the merge
// starts in the frozen pane and disappears into the hidden band behind the
// separator. Selecting it must show the outline over the frozen part (rows
// 4-6 down to the separator), with no bottom edge (the cell continues under
// the separator) and no handle (its corner is not on screen).
test("a merged cell reaching from the frozen pane into the hidden band keeps its outline", async () => {
  const model = await newModel();
  model.setFrozenRowsCount(0, 6);
  model.setTopLeftVisibleCell(35, 1);
  model.mergeCells(cell(4, 2, 1, 31));
  model.setSelectedCell(4, 2);
  const { worksheet } = await renderWorksheet(model);

  const [x, y] = [columnX(2), rowY(4)];
  // Rows 4-6 in the frozen pane plus the separator the merge vanishes under
  const heightOnScreen = 3 * ROW_HEIGHT + FROZEN_SEPARATOR;
  expect(worksheet.cellOutline.style.visibility).toBe("visible");
  expect(rect(worksheet.cellOutline)).toEqual({
    left: x - 1,
    top: y - 1,
    width: COLUMN_WIDTH - 1,
    height: heightOnScreen - 1,
  });
  expect(worksheet.cellOutline.style.borderBottom).toBe("none");
  expect(worksheet.cellOutline.style.borderRight).toBe("");
  expect(worksheet.cellOutlineHandle.style.visibility).toBe("hidden");
});

// A merged cell that lies entirely in the hidden band shows no outline at all
test("a merged cell entirely scrolled behind the frozen pane hides its outline", async () => {
  const model = await newModel();
  model.setFrozenRowsCount(0, 6);
  model.setTopLeftVisibleCell(35, 1);
  model.mergeCells(cell(10, 2, 1, 11));
  model.setSelectedCell(10, 2);
  const { worksheet } = await renderWorksheet(model);

  expect(worksheet.cellOutline.style.visibility).toBe("hidden");
  expect(worksheet.cellOutlineHandle.style.visibility).toBe("hidden");
});

// The same geometry for a plain (unmerged) selection B3:B18 across the
// frozen line, drawn by the area outline
test("a selected area across the frozen line: area outline spans only the visible rows", async () => {
  const model = await newModel();
  model.setFrozenRowsCount(0, 5);
  model.setTopLeftVisibleCell(15, 1);
  model.setSelectedCell(3, 2);
  model.setSelectedRange(3, 2, 18, 2);
  const { worksheet } = await renderWorksheet(model, { height: 300 });

  const [x, y] = [columnX(2), rowY(3)];
  const heightOnScreen = 3 * ROW_HEIGHT + FROZEN_SEPARATOR + 4 * ROW_HEIGHT;
  expect(worksheet.areaOutline.style.visibility).toBe("visible");
  expect(rect(worksheet.areaOutline)).toEqual({
    left: x,
    top: y,
    width: COLUMN_WIDTH - 1,
    height: heightOnScreen - 1,
  });
  expect(handleCorner(worksheet.cellOutlineHandle)).toEqual({
    x: x + COLUMN_WIDTH,
    y: y + heightOnScreen,
  });
});

// The geometry above assumes the content-box model: the outline sizes are
// the cell size minus the border, so a host page with a global
// `* { box-sizing: border-box }` reset would shrink the overlays. The fake
// DOM has no stylesheet, so check the rules themselves.
test.each([
  ".ironcalc-cell-handle",
  ".ic-worksheet-cell-outline",
  ".ic-worksheet-area-outline",
  ".ic-worksheet-extend-to-outline",
  ".ic-worksheet-editor-wrapper",
])("%s declares box-sizing: content-box", async (selector) => {
  const css = await readFile("src/components/Worksheet/worksheet.css", "utf8");
  const start = css.search(new RegExp(`^${selector} \\{`, "m"));
  expect(start).toBeGreaterThanOrEqual(0);
  const rule = css.slice(start, css.indexOf("}", start));
  expect(rule).toContain("box-sizing: content-box;");
});

// The outline of the autofilter is painted in the canvas, after the rest of
// the sheet: the last rectangle that is stroked in a render
async function autoFilterOutline(
  range: string,
  topLeft: { row: number; column: number },
) {
  const model = await newModel();
  model.setFrozenRowsCount(0, 3);
  model.setFrozenColumnsCount(0, 2);
  model.setAutoFilter(0, { range, columns: [] });
  model.setSelectedCell(1, 1);
  model.setTopLeftVisibleCell(topLeft.row, topLeft.column);
  const { worksheet } = await renderWorksheet(model, { height: 300 });
  const strokeRect = vi.spyOn(worksheet.ctx, "strokeRect");
  worksheet.renderSheet();
  const [x, y, width, height] = strokeRect.mock.lastCall ?? [];
  return { x, y, width, height };
}

test("autofilter that ends in the last frozen row and column: the outline does not move with the scroll", async () => {
  const outline = {
    x: columnX(1),
    y: rowY(1),
    width: 2 * COLUMN_WIDTH,
    height: 3 * ROW_HEIGHT,
  };
  for (const topLeft of [
    { row: 4, column: 3 },
    { row: 5, column: 4 },
    { row: 20, column: 10 },
  ]) {
    expect(await autoFilterOutline("A1:B3", topLeft)).toEqual(outline);
  }
});

test("autofilter across the frozen line: the outline ends where its last cell is", async () => {
  // Rows 1-3 and columns A-B, the separators, and rows 6-8 and column D
  expect(await autoFilterOutline("A1:D8", { row: 6, column: 4 })).toEqual({
    x: columnX(1),
    y: rowY(1),
    width: 2 * COLUMN_WIDTH + FROZEN_SEPARATOR + COLUMN_WIDTH,
    height: 3 * ROW_HEIGHT + FROZEN_SEPARATOR + 3 * ROW_HEIGHT,
  });
  // The end of the range is behind the frozen cells: only those are outlined
  expect(await autoFilterOutline("A1:D8", { row: 20, column: 10 })).toEqual({
    x: columnX(1),
    y: rowY(1),
    width: 2 * COLUMN_WIDTH,
    height: 3 * ROW_HEIGHT,
  });
});

// The other outlines of a range. The sheet has three frozen rows and two frozen
// columns.
interface Corners {
  rowStart: number;
  columnStart: number;
  rowEnd: number;
  columnEnd: number;
}

async function frozenSheet(topLeft: { row: number; column: number }) {
  const model = await newModel();
  model.setFrozenRowsCount(0, 3);
  model.setFrozenColumnsCount(0, 2);
  model.setUserInput(0, 1, 1, "=SEQUENCE(3,2)");
  model.setSelectedCell(1, 1);
  model.setTopLeftVisibleCell(topLeft.row, topLeft.column);
  return renderWorksheet(model, { height: 300 });
}

async function cutOutline(
  range: Corners,
  topLeft: { row: number; column: number },
) {
  const { worksheet } = await frozenSheet(topLeft);
  worksheet.workbookState.setCutRange({ sheet: 0, ...range });
  const strokeRect = vi.spyOn(worksheet.ctx, "strokeRect");
  worksheet.renderSheet();
  return strokeRect.mock.lastCall;
}

// The range of a reference in the formula that is being edited
async function activeRangeOutline(
  range: Corners,
  topLeft: { row: number; column: number },
) {
  const { worksheet } = await frozenSheet(topLeft);
  vi.spyOn(worksheet.workbookState, "getActiveRanges").mockReturnValue([
    { sheet: 0, ...range, color: "#FF0000" },
  ]);
  const strokeRect = vi.spyOn(worksheet.ctx, "strokeRect");
  const fillRect = vi.spyOn(worksheet.ctx, "fillRect");
  worksheet.renderSheet();
  const outline = strokeRect.mock.lastCall;
  if (outline) {
    expect(fillRect.mock.lastCall).toEqual(outline);
  }
  return outline;
}

const FROZEN_CELLS = { rowStart: 1, columnStart: 1, rowEnd: 3, columnEnd: 2 };
const SCROLLS = [
  { row: 4, column: 3 },
  { row: 5, column: 4 },
  { row: 20, column: 10 },
];

test("outlines of a range that ends in the last frozen row and column do not move with the scroll", async () => {
  const [x, y] = [columnX(1), rowY(1)];
  const [width, height] = [2 * COLUMN_WIDTH, 3 * ROW_HEIGHT];
  for (const topLeft of SCROLLS) {
    const outline = [x, y, width, height];
    expect(await cutOutline(FROZEN_CELLS, topLeft)).toEqual(outline);
    expect(await activeRangeOutline(FROZEN_CELLS, topLeft)).toEqual(outline);
    // The array in A1:B3
    const { worksheet } = await frozenSheet(topLeft);
    expect(worksheet.cellArrayStructure.style.visibility).toBe("visible");
    expect(rect(worksheet.cellArrayStructure)).toEqual({
      left: x,
      top: y,
      width,
      height,
    });
  }
});

test("outlines of a range across the frozen line end where its last cell is", async () => {
  const range = { rowStart: 2, columnStart: 2, rowEnd: 8, columnEnd: 4 };
  const topLeft = { row: 6, column: 4 };
  const outline = [
    columnX(2),
    rowY(2),
    COLUMN_WIDTH + FROZEN_SEPARATOR + COLUMN_WIDTH,
    2 * ROW_HEIGHT + FROZEN_SEPARATOR + 3 * ROW_HEIGHT,
  ];
  expect(await cutOutline(range, topLeft)).toEqual(outline);
  expect(await activeRangeOutline(range, topLeft)).toEqual(outline);
});

test("the range of a reference that is scrolled out of view has no outline", async () => {
  const range = { rowStart: 5, columnStart: 4, rowEnd: 8, columnEnd: 5 };
  expect(await activeRangeOutline(range, { row: 20, column: 10 })).toBe(
    undefined,
  );
});

// A cell in a hidden row has no size. The outline used to get a negative height,
// that browsers ignore, so it kept the height of the previously drawn one.
test("a selected cell in a hidden row: no outline and no negative sizes", async () => {
  const model = await newModel();
  model.setRowsHeight(0, 3, 3, 80);
  model.setRowsHidden(0, 3, 3, true);
  model.setSelectedCell(3, 2);
  const { worksheet } = await renderWorksheet(model);

  expect(worksheet.cellOutline.style.visibility).toBe("hidden");
  expect(worksheet.cellOutlineHandle.style.visibility).toBe("hidden");
  expect(rect(worksheet.cellOutline).height).toBe(0);

  // An area with all its rows hidden
  model.setSelectedRange(3, 2, 3, 4);
  worksheet.renderSheet();
  expect(worksheet.areaOutline.style.visibility).toBe("hidden");
  expect(worksheet.cellOutlineHandle.style.visibility).toBe("hidden");
  expect(rect(worksheet.areaOutline).height).toBe(0);

  // Some of the area is visible
  model.setSelectedRange(3, 2, 4, 2);
  worksheet.renderSheet();
  expect(worksheet.cellOutline.style.visibility).toBe("hidden");
  expect(worksheet.areaOutline.style.visibility).toBe("visible");
  expect(rect(worksheet.areaOutline).height).toBe(ROW_HEIGHT - 1);
});
