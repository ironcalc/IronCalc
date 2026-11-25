// @vitest-environment jsdom

// End to end: the HTML Excel puts in the clipboard, through the parser and
// into a model.

import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { initSync, Model } from "@ironcalc/wasm";
import { beforeAll, expect, test } from "vitest";
import { normalizeClipboardText } from "../../src/components/clipboard";
import { externalClipboardFromHtml } from "../../src/components/richClipboard/externalClipboard";

beforeAll(() => {
  initSync({
    module: readFileSync("node_modules/@ironcalc/wasm/wasm_bg.wasm"),
  });
});

function fixture(name: string): string {
  return readFileSync(
    resolve(import.meta.dirname, "fixtures", `${name}.html`),
    "utf8",
  );
}

// Pastes the fixture at B2 of a new workbook
function pasteFixture(name: string): Model {
  const clipboard = externalClipboardFromHtml(fixture(name));
  if (!clipboard) {
    throw new Error(`No table in ${name}`);
  }
  const model = new Model("workbook", "en", "UTC", "en");
  model.setSelectedCell(2, 2);
  model.pasteExternalClipboard(clipboard);
  return model;
}

test("HTML without a table is not an external clipboard", () => {
  expect(externalClipboardFromHtml("<p>Some <b>text</b></p>")).toBeNull();
  expect(externalClipboardFromHtml("<table></table>")).toBeNull();
});

test("pastes a range copied in Excel for Mac", () => {
  const model = pasteFixture("excel-mac-formats");
  const style = (row: number, column: number) =>
    model.getCellStyle(0, row, column).style;

  // The copied range is 5 columns by 9 rows: it lands in B2:F10
  expect(model.getSelectedView().range).toEqual([2, 2, 10, 6]);

  // Values are numbers, not text
  expect(model.getCellContent(0, 2, 2)).toBe("100");
  expect(model.getFormattedCellValue(0, 2, 2)).toBe("100€");
  expect(model.getCellContent(0, 3, 2)).toBe("0.1");
  expect(style(3, 2).num_fmt).toBe("0%");
  expect(model.getCellContent(0, 4, 2)).toBe("123456");
  expect(model.getCellContent(0, 5, 2)).toBe("-123");
  expect(model.getFormattedCellValue(0, 5, 2)).toBe("(123)");
  expect(style(5, 2).num_fmt).toBe("#,##0_);[Red]\\(#,##0\\)");

  // A plain cell has the default style of the workbook
  expect(style(2, 2).font.b).toBeFalsy();
  expect(style(2, 2).fill.color).toBeUndefined();

  // Fills, also in cells without text
  expect(style(2, 5).fill.color).toBe("#FCE4D6");
  expect(model.getFormattedCellValue(0, 2, 5)).toBe("");
  expect(style(9, 5).fill.color).toBe("#FFF2CC");

  // The merged cell, with its dashed top border
  expect(model.getMergedCells(0)).toEqual([
    { row: 5, column: 4, width: 2, height: 2 },
  ]);
  expect(model.getFormattedCellValue(0, 5, 4)).toBe("Merged, dashed border");
  expect(style(5, 4).border.top).toEqual({
    style: "mediumdashed",
    color: "#000000",
  });
  expect(style(5, 4).alignment?.horizontal).toBe("center");

  expect(style(6, 3).border.left).toEqual({ style: "thick", color: "#000000" });

  expect(model.getCellLink(0, 8, 2)).toMatchObject({
    type: "External",
    target: "https://www.ironcalc.com/",
  });

  // One undo takes everything back
  model.undo();
  expect(model.getFormattedCellValue(0, 2, 2)).toBe("");
  expect(model.getMergedCells(0)).toEqual([]);
  expect(style(2, 5).fill.color).toBeUndefined();
  expect(model.getCellLink(0, 8, 2)).toBeUndefined();
});

test("pastes a range copied in Excel for the web and in Google Sheets", () => {
  let model = pasteFixture("excel-web-basic");
  expect(model.getCellContent(0, 2, 2)).toBe("1");
  expect(model.getFormattedCellValue(0, 3, 3)).toBe("TRUE");
  expect(model.getCellStyle(0, 4, 3).style.font.sz).toBe(20);
  const mama = model.getCellStyle(0, 4, 4).style;
  expect(mama.font.b).toBe(true);
  expect(mama.font.color).toBe("#FF0000");
  expect(mama.fill.color).toBe("#FFFF00");
  expect(mama.border.bottom).toEqual({ style: "thin", color: "#000000" });

  model = pasteFixture("google-sheets-basic");
  // The copied range starts with two empty rows and an empty column
  expect(model.getCellContent(0, 4, 3)).toBe("1");
  expect(model.getCellStyle(0, 4, 3).style.font.name).toBe("Calibri");
  expect(model.getCellStyle(0, 6, 5).style.fill.color).toBe("#FFFF00");
});

test("clipboard text is compared without platform differences", () => {
  expect(normalizeClipboardText("1\t2\r\n3\t4\r\n")).toBe("1\t2\n3\t4");
  expect(normalizeClipboardText("1\t2\n3\t4")).toBe("1\t2\n3\t4");
});
