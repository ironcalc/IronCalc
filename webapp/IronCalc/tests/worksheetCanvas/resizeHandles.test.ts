// The column and row headers have resize handles only when the workbook can
// be edited: dragging one changes the model and adds to its undo history.

import { expect, test } from "vitest";
import { newModel, renderWorksheet } from "./harness";

async function countHandles(canResize?: boolean) {
  const model = await newModel();
  const { worksheet } = await renderWorksheet(model, { canResize });
  const columnHandles = worksheet.columnHeaders.querySelectorAll(
    ".column-resize-handle",
  ).length;
  const rowHandles =
    worksheet.canvas.parentElement?.querySelectorAll(".row-resize-handle")
      .length ?? 0;
  return { columnHandles, rowHandles };
}

test("an editable workbook has resize handles", async () => {
  const { columnHandles, rowHandles } = await countHandles();
  expect(columnHandles).toBeGreaterThan(0);
  expect(rowHandles).toBeGreaterThan(0);
});

test("a read-only workbook has no resize handles", async () => {
  expect(await countHandles(false)).toEqual({
    columnHandles: 0,
    rowHandles: 0,
  });
});
