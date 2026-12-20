// The list of sheets offers hidden sheets only when the workbook can be
// edited: choosing a hidden sheet unhides it.

import { createElement } from "react";
import { renderToString } from "react-dom/server";
import { expect, test } from "vitest";
import SheetListMenu from "../src/components/SheetTabBar/SheetListMenu";

const sheets = [
  { name: "Summary", color: "", sheetId: 1, state: "visible" },
  { name: "Lookup", color: "", sheetId: 2, state: "hidden" },
  { name: "Scratch", color: "", sheetId: 3, state: "veryHidden" },
  { name: "Detail", color: "", sheetId: 4, state: "visible" },
];

function listedNames(canEdit: boolean): string[] {
  const html = renderToString(
    createElement(SheetListMenu, {
      sheetOptionsList: sheets,
      onSheetSelected: () => {},
      selectedIndex: 3,
      canEdit,
    }),
  );
  return sheets.map(({ name }) => name).filter((name) => html.includes(name));
}

test("an editable workbook lists every sheet", () => {
  expect(listedNames(true)).toEqual(["Summary", "Lookup", "Scratch", "Detail"]);
});

test("a read-only workbook lists only the visible sheets", () => {
  expect(listedNames(false)).toEqual(["Summary", "Detail"]);
});
