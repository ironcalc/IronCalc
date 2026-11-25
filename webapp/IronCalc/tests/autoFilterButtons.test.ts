import type { AutoFilter } from "@ironcalc/wasm";
import { expect, test } from "vitest";
import {
  type AutoFilterButton,
  autoFilterButtonAt,
  autoFilterButtonKind,
  autoFilterButtonRect,
  autoFilterButtonReservedWidth,
} from "../src/components/WorksheetCanvas/autoFilterButtons";

test("autoFilterButtonKind", () => {
  const autoFilter: AutoFilter = {
    range: "B2:E5",
    sort: { column: 2, descending: true },
    columns: [
      { column: 1, filter: { type: "Values", values: [], blanks: true } },
      { column: 2, filter: { type: "Values", values: [], blanks: true } },
    ],
  };
  expect(autoFilterButtonKind(autoFilter, 0)).toBe("none");
  expect(autoFilterButtonKind(autoFilter, 1)).toBe("filter");
  expect(autoFilterButtonKind(autoFilter, 2)).toBe("both");
  expect(autoFilterButtonKind({ ...autoFilter, columns: [] }, 2)).toBe("sort");
  expect(autoFilterButtonKind({ ...autoFilter, sort: null }, 2)).toBe("filter");
});

test("autoFilterButtonRect stays inside the cell", () => {
  for (const kind of ["none", "filter", "sort", "both"] as const) {
    for (const [width, height] of [
      [100, 25],
      [100, 80],
      [20, 25],
      [10, 10],
      [100, 12],
    ]) {
      const rect = autoFilterButtonRect(kind, 50, 30, width, height);
      expect(rect).not.toBeNull();
      if (!rect) {
        continue;
      }
      expect(rect.x).toBeGreaterThan(50);
      expect(rect.y).toBeGreaterThan(30);
      expect(rect.x + rect.width).toBeLessThan(50 + width);
      expect(rect.y + rect.height).toBeLessThan(30 + height);
    }
  }
  // In a cell with room the button is at the right, close to the bottom,
  // and the text leaves it free
  const rect = autoFilterButtonRect("none", 0, 0, 100, 80);
  expect(rect).toEqual({ x: 81, y: 60, width: 16, height: 16 });
  expect(autoFilterButtonReservedWidth("none")).toBe(19);
  expect(autoFilterButtonReservedWidth("both")).toBeGreaterThan(19);
  // Tiny (or hidden) cells have no button
  expect(autoFilterButtonRect("none", 0, 0, 0, 25)).toBeNull();
  expect(autoFilterButtonRect("none", 0, 0, 100, 5)).toBeNull();
});

test("autoFilterButtonAt", () => {
  const button: AutoFilterButton = {
    x: 80,
    y: 40,
    width: 16,
    height: 16,
    row: 2,
    column: 3,
    offset: 1,
    kind: "filter",
    // The pane cuts the button: only its right half can be clicked
    clip: [88, 0, 300, 300],
  };
  expect(autoFilterButtonAt([button], 90, 48)).toBe(button);
  expect(autoFilterButtonAt([button], 84, 48)).toBeNull();
  expect(autoFilterButtonAt([button], 90, 60)).toBeNull();
  expect(autoFilterButtonAt([], 90, 48)).toBeNull();
});
