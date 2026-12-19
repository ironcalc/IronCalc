import type { Model } from "@ironcalc/wasm";
import { createElement, type PointerEvent } from "react";
import { renderToString } from "react-dom/server";
import { expect, test, vi } from "vitest";
import usePointer from "../src/components/Worksheet/usePointer";
import type WorksheetCanvas from "../src/components/WorksheetCanvas/worksheetCanvas";
import type { WorkbookState } from "../src/components/workbookState";

/** Clicks on the autofilter button that is in the cell B3 */
function clickFilterButton(
  onAutoFilterButton?: (column: number) => void,
): ReturnType<typeof vi.fn> {
  const onCellSelected = vi.fn();
  const worksheet = {
    width: 500,
    height: 500,
    eventCoordinates: () => ({ x: 200, y: 100 }),
    getAutoFilterButtonAt: () => ({ offset: 1 }),
    setHoveredAutoFilterButton: () => {},
    getCellByCoordinates: () => ({ row: 3, column: 2 }),
  };
  let pointer: ReturnType<typeof usePointer> | undefined;
  const Sheet = () => {
    pointer = usePointer({
      canvasElement: { current: {} as HTMLCanvasElement },
      worksheetCanvas: { current: worksheet as unknown as WorksheetCanvas },
      worksheetElement: {
        current: { setPointerCapture: () => {} } as unknown as HTMLDivElement,
      },
      onCellSelected,
      onRowSelected: () => {},
      onColumnSelected: () => {},
      onAllSheetSelected: () => {},
      onAreaSelecting: () => {},
      onAreaSelected: () => {},
      onAutoFilterButton,
      model: {} as Model,
      workbookState: {
        getEditingCell: () => null,
      } as unknown as WorkbookState,
      refresh: () => {},
    });
    return null;
  };
  // There is no DOM in the tests: this runs the hook without one
  renderToString(createElement(Sheet));
  pointer?.onPointerDown({
    pointerType: "mouse",
    pointerId: 1,
    button: 0,
    target: { className: "" },
    preventDefault: () => {},
    stopPropagation: () => {},
  } as unknown as PointerEvent);
  return onCellSelected;
}

test("a click on an autofilter button opens its filter", () => {
  const onAutoFilterButton = vi.fn();
  const onCellSelected = clickFilterButton(onAutoFilterButton);
  expect(onAutoFilterButton).toHaveBeenCalledExactlyOnceWith(1);
  expect(onCellSelected).not.toHaveBeenCalled();
});

test("in a read-only workbook it selects the cell", () => {
  const onCellSelected = clickFilterButton(undefined);
  expect(onCellSelected).toHaveBeenCalledOnce();
  expect(onCellSelected.mock.calls[0][0]).toEqual({ row: 3, column: 2 });
});
