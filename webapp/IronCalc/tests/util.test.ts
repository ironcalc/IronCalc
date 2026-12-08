import { readFile } from "node:fs/promises";
import { initSync, type SelectedView } from "@ironcalc/wasm";
import { expect, test } from "vitest";
import {
  decreaseDecimalPlaces,
  increaseDecimalPlaces,
} from "../src/components/FormatMenu/formatUtil";
import { getFullRangeToString, isNavigationKey } from "../src/components/util";
import { darkModeColor } from "../src/components/WorksheetCanvas/util";

test("darkModeColor turns dark text light and keeps the hue", () => {
  expect(darkModeColor("#000000")).toBe("#FFFFFF");
  expect(darkModeColor("#002060")).toBe("#9FBFFF");
  expect(darkModeColor("#FFFF00")).toBe("#FFFF00");
  // too dark after the flip: mixed with white
  expect(darkModeColor("#0000FF")).toBe("#7676FF");
  expect(darkModeColor("#ff0000")).toBe("#FF5E5E");
  expect(darkModeColor("#FFFFFF")).toBe("#808080");
  expect(darkModeColor("")).toBe("");
});

test("checks arrow left is a navigation key", () => {
  expect(isNavigationKey("ArrowLeft")).toBe(true);
  expect(isNavigationKey("Arrow")).toBe(false);
});

test("increase decimals", () => {
  expect(increaseDecimalPlaces('"€"#,##0.00'), '"€"#,##0.000');
  expect(increaseDecimalPlaces("general"), "#,##0.000");
  expect(
    increaseDecimalPlaces('dddd"," mmmm dd"," yyyy'),
    'dddd"," mmmm dd"," yyyy',
  );
});

test("decrease decimals", () => {
  expect(decreaseDecimalPlaces('"€"#,##0.00'), '"€"#,##0.0');
  expect(decreaseDecimalPlaces("general"), "#,##0.0");
  expect(
    decreaseDecimalPlaces('dddd"," mmmm dd"," yyyy'),
    'dddd"," mmmm dd"," yyyy',
  );
});

test("format range to get the full formula", async () => {
  const buffer = await readFile("node_modules/@ironcalc/wasm/wasm_bg.wasm");
  initSync({ module: buffer });

  const selectedView: SelectedView = {
    sheet: 0,
    row: 1,
    column: 8,
    range: [1, 8, 1, 8],
    top_row: 1,
    left_column: 8,
  };
  const worksheetNames = ["Sheet1", "Notes"];

  expect(getFullRangeToString(selectedView, worksheetNames)).toBe(
    "Sheet1!$H$1",
  );
});
