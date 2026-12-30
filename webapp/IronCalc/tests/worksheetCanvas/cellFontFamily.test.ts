// A cell is drawn with its own font, and with the theme's font when the
// browser does not have it.

import { expect, test } from "vitest";
import { cellFontFamily } from "../../src/components/WorksheetCanvas/util";
import { testThemeVars } from "./fakeDom";
import { newModel, renderWorksheet } from "./harness";

const themeFontFamily =
  testThemeVars["--palette-sheet-default-cell-font-family"];

test("a cell's text is drawn with the cell's font, then the theme's", async () => {
  const model = await newModel();
  model.setUserInput(0, 2, 2, "serif");
  model.setUserInput(0, 3, 2, "default");
  model.updateRangeStyle(
    { sheet: 0, row: 2, column: 2, width: 1, height: 1 },
    "font.name",
    "Times New Roman",
  );
  const { worksheet } = await renderWorksheet(model);
  const fontOf = (row: number) =>
    worksheet.cells.find((cell) => cell.row === row && cell.column === 2)?.font;
  expect(fontOf(2)).toContain(`"Times New Roman", ${themeFontFamily}`);
  // A new workbook's font is Inter, the theme's own
  expect(fontOf(3)).toContain(`"Inter", ${themeFontFamily}`);
});

test("the font name is a valid CSS string", () => {
  expect(cellFontFamily('Odd "Font" \\ Name', "sans-serif")).toBe(
    '"Odd \\"Font\\" \\\\ Name", sans-serif',
  );
  expect(cellFontFamily("", "sans-serif")).toBe("sans-serif");
});
