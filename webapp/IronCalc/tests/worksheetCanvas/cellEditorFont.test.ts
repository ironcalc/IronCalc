// The in-cell editor takes the font of the cell being edited (bold, italic,
// color), as the canvas draws it once the edit is committed.

import { expect, test } from "vitest";
import { newModel, renderWorksheet } from "./harness";

const edit = {
  sheet: 0,
  row: 2,
  column: 2,
  text: "hello",
  cursorStart: 5,
  cursorEnd: 5,
  referencedRange: null,
  focus: "cell" as const,
  activeRanges: [],
  mode: "edit" as const,
  editorWidth: 90,
  editorHeight: 25,
};

const area = { sheet: 0, row: 2, column: 2, width: 1, height: 1 };

test("the editor wrapper gets the cell's font", async () => {
  const model = await newModel();
  model.setUserInput(0, 2, 2, "hello");
  model.updateRangeStyle(area, "font.b", "true");
  model.updateRangeStyle(area, "font.i", "true");
  model.updateRangeStyle(area, "font.color", "#FF0000");
  model.setSelectedCell(2, 2);
  const { worksheet } = await renderWorksheet(model);

  worksheet.workbookState.setEditingCell(edit);
  worksheet.renderSheet();

  const { style } = worksheet.editor;
  expect(style.fontWeight).toBe("bold");
  expect(style.fontStyle).toBe("italic");
  expect(style.color.toLowerCase()).toBe("#ff0000");
  expect(style.fontFamily).toBe(worksheet.theme.cellFontFamily);
});

test("a plain cell gets a regular, upright font and the default color", async () => {
  const model = await newModel();
  model.setUserInput(0, 2, 2, "hello");
  model.setSelectedCell(2, 2);
  const { worksheet } = await renderWorksheet(model);

  worksheet.workbookState.setEditingCell(edit);
  worksheet.renderSheet();

  const { style } = worksheet.editor;
  expect(style.fontWeight).toBe("400");
  expect(style.fontStyle).toBe("normal");
  expect(style.color).toBe("");
});
