import { readFile } from "node:fs/promises";
import { initSync, Model } from "@ironcalc/wasm";
import { beforeAll, expect, test } from "vitest";
import {
  addCondition,
  CONDITION_KINDS,
  coveredHeaderColumns,
  dataRegionAround,
  dropMissingValues,
  filterOfAllValues,
  filterRangeToString,
  fromUiCondition,
  listColumnValues,
  MAX_CONDITIONS,
  MAX_LISTED_VALUES,
  parseFilterRange,
  searchValues,
  tickValues,
  toUiCondition,
} from "../src/components/RightDrawer/AutoFilter/autoFilterUtil";

beforeAll(async () => {
  const buffer = await readFile("node_modules/@ironcalc/wasm/wasm_bg.wasm");
  initSync({ module: buffer });
});

test("parseFilterRange", () => {
  expect(parseFilterRange("B4:L28")).toEqual({
    rowStart: 4,
    columnStart: 2,
    rowEnd: 28,
    columnEnd: 12,
  });
  expect(parseFilterRange(" $a$1:$aa$10 ")).toEqual({
    rowStart: 1,
    columnStart: 1,
    rowEnd: 10,
    columnEnd: 27,
  });
  // a single cell
  expect(parseFilterRange("C3")).toEqual({
    rowStart: 3,
    columnStart: 3,
    rowEnd: 3,
    columnEnd: 3,
  });
  // not ranges
  expect(parseFilterRange("")).toBeNull();
  expect(parseFilterRange("Hello")).toBeNull();
  expect(parseFilterRange("A1:")).toBeNull();
  expect(parseFilterRange("Sheet1!A1:B2")).toBeNull();
  // reversed or out of the sheet
  expect(parseFilterRange("B2:A1")).toBeNull();
  expect(parseFilterRange("A0:B2")).toBeNull();
  expect(parseFilterRange("A1:B1048577")).toBeNull();
  expect(parseFilterRange("A1:XFE2")).toBeNull();
});

test("filterRangeToString is the inverse of parseFilterRange", () => {
  for (const range of ["A1:A1", "B4:L28", "AA10:XFD1048576"]) {
    const parsed = parseFilterRange(range);
    expect(parsed).not.toBeNull();
    if (parsed) {
      expect(filterRangeToString(parsed)).toBe(range);
    }
  }
});

test("dataRegionAround", () => {
  // Data in B2:D5 and, apart from it, in F2
  const cells = new Set<string>();
  for (let row = 2; row <= 5; row += 1) {
    for (let column = 2; column <= 4; column += 1) {
      cells.add(`${row},${column}`);
    }
  }
  cells.add("2,6");
  // a hole in the block does not matter
  cells.delete("3,3");
  const isEmpty = (row: number, column: number) =>
    !cells.has(`${row},${column}`);

  const block = { rowStart: 2, columnStart: 2, rowEnd: 5, columnEnd: 4 };
  expect(dataRegionAround(2, 2, isEmpty)).toEqual(block);
  expect(dataRegionAround(5, 4, isEmpty)).toEqual(block);
  expect(dataRegionAround(3, 3, isEmpty)).toEqual(block);
  // next to the block
  expect(dataRegionAround(6, 3, isEmpty)).toEqual({ ...block, rowEnd: 6 });
  // the other block
  expect(dataRegionAround(2, 6, isEmpty)).toEqual({
    rowStart: 2,
    columnStart: 6,
    rowEnd: 2,
    columnEnd: 6,
  });
  // nothing around
  expect(dataRegionAround(10, 10, isEmpty)).toEqual({
    rowStart: 10,
    columnStart: 10,
    rowEnd: 10,
    columnEnd: 10,
  });
  // the corner of the sheet
  expect(dataRegionAround(1, 1, () => true)).toEqual({
    rowStart: 1,
    columnStart: 1,
    rowEnd: 1,
    columnEnd: 1,
  });
});

test("dataRegionAround does not look at the same cells again and again", () => {
  // A long column with nothing at its sides
  const rows = 10_000;
  let calls = 0;
  const range = dataRegionAround(1, 2, (row, column) => {
    calls += 1;
    return column !== 2 || row > rows;
  });
  expect(filterRangeToString(range)).toBe(`B1:B${rows}`);
  // Each cell of the column and of the two next to it
  expect(calls).toBeLessThanOrEqual(3 * rows);
});

test("conditions are written as the model wants them", () => {
  expect(fromUiCondition({ kind: "equal", value: "a" })).toEqual({
    operator: "Equal",
    value: "a",
  });
  expect(fromUiCondition({ kind: "greater_than", value: "10" })).toEqual({
    operator: "GreaterThan",
    value: "10",
  });
  expect(fromUiCondition({ kind: "contains", value: "e" })).toEqual({
    operator: "Equal",
    value: "*e*",
  });
  expect(fromUiCondition({ kind: "does_not_contain", value: "e" })).toEqual({
    operator: "NotEqual",
    value: "*e*",
  });
  expect(fromUiCondition({ kind: "begins_with", value: "e" })).toEqual({
    operator: "Equal",
    value: "e*",
  });
  expect(fromUiCondition({ kind: "ends_with", value: "e" })).toEqual({
    operator: "Equal",
    value: "*e",
  });
  expect(fromUiCondition({ kind: "is_blank", value: "" })).toEqual({
    operator: "Equal",
    value: "",
  });
  expect(fromUiCondition({ kind: "is_not_blank", value: "" })).toEqual({
    operator: "NotEqual",
    value: "",
  });
  // wildcards in the text are escaped
  expect(fromUiCondition({ kind: "contains", value: "50*2?~" })).toEqual({
    operator: "Equal",
    value: "*50~*2~?~~*",
  });
});

test("conditions survive a round trip", () => {
  const values = ["", "e", "10", "a b", "50*2?~", "*", "~"];
  for (const kind of CONDITION_KINDS) {
    for (const value of values) {
      const needsValue = kind !== "is_blank" && kind !== "is_not_blank";
      if (!needsValue && value !== "") {
        continue;
      }
      // "equals nothing" is how "is blank" is written
      if ((kind === "equal" || kind === "not_equal") && value === "") {
        continue;
      }
      // these read as wildcards when they are not escaped
      if ((kind === "equal" || kind === "not_equal") && /[*]/.test(value)) {
        continue;
      }
      // "ends with nothing" and "begins with nothing" are the same pattern
      if (kind === "begins_with" && value === "") {
        continue;
      }
      const condition = { kind, value };
      expect(toUiCondition(fromUiCondition(condition))).toEqual(condition);
    }
  }
});

test("a column has at most two conditions, like in an xlsx file", () => {
  expect(MAX_CONDITIONS).toBe(2);
  const one = [{ kind: "equal" as const, value: "a" }];
  const two = addCondition(one);
  expect(two).toEqual([...one, { kind: "contains", value: "" }]);
  expect(addCondition(two)).toEqual(two);
});

test("conditions from a file are shown in the simplest way", () => {
  expect(toUiCondition({ operator: "Equal", value: "*e*" })).toEqual({
    kind: "contains",
    value: "e",
  });
  // Excel writes "is not blank" with a space
  expect(toUiCondition({ operator: "NotEqual", value: " " })).toEqual({
    kind: "is_not_blank",
    value: "",
  });
  // a pattern we have no name for stays as it is
  expect(toUiCondition({ operator: "Equal", value: "a*b" })).toEqual({
    kind: "equal",
    value: "a*b",
  });
  expect(toUiCondition({ operator: "Equal", value: "?a*" })).toEqual({
    kind: "equal",
    value: "?a*",
  });
  expect(toUiCondition({ operator: "NotEqual", value: "a*" })).toEqual({
    kind: "not_equal",
    value: "a*",
  });
  expect(toUiCondition({ operator: "LessThanOrEqual", value: "3" })).toEqual({
    kind: "less_than_or_equal",
    value: "3",
  });
});

test("searching values and ticking the matches", () => {
  const all = ["North", "south", "Northeast", ""].map((value) => ({
    value,
    hidden: false,
  }));
  const search = (text: string) =>
    searchValues(all, text, "(Blanks)").map((v) => v.value);
  expect(search("")).toEqual(["North", "south", "Northeast", ""]);
  expect(search(" NORTH ")).toEqual(["North", "Northeast"]);
  expect(search("blank")).toEqual([""]);
  expect(search("west")).toEqual([]);

  // Only the matches change
  const matches = searchValues(all, "north", "(Blanks)");
  const filter = {
    type: "Values" as const,
    values: ["north", "south"],
    blanks: true,
  };
  expect(tickValues(filter, matches, true)).toEqual({
    type: "Values",
    values: ["south", "North", "Northeast"],
    blanks: true,
  });
  expect(tickValues(filter, matches, false)).toEqual({
    type: "Values",
    values: ["south"],
    blanks: true,
  });
  expect(tickValues(filter, all, false)).toEqual({
    type: "Values",
    values: [],
    blanks: false,
  });
});

test("listColumnValues", () => {
  const value = (text: string, hidden = false) => ({ value: text, hidden });
  // sorted ignoring the case, numbers in order, the blanks apart
  expect(
    listColumnValues([
      value("b"),
      value("A", true),
      value("", true),
      value("10"),
      value("9"),
    ]),
  ).toEqual({
    values: [value("9"), value("10"), value("A", true), value("b")],
    blanks: value("", true),
    truncated: false,
  });

  expect(listColumnValues([])).toEqual({
    values: [],
    blanks: null,
    truncated: false,
  });

  const many = listColumnValues(
    Array.from({ length: MAX_LISTED_VALUES + 5 }, (_, i) => value(`${i}`)),
  );
  expect(many.values.length).toBe(MAX_LISTED_VALUES);
  expect(many.truncated).toBe(true);
});

test("blanks are only in a values filter if the column has them", () => {
  const model = new Model("workbook", "en", "UTC", "en");
  ["Name", "apple", "Pear", "cherry"].forEach((name, index) => {
    model.setUserInput(0, index + 1, 1, name);
  });
  model.setAutoFilter(0, { range: "A1:A4", columns: [] });
  const noBlanks = model.getAutoFilterColumnValues(0, 0);
  const all = filterOfAllValues(noBlanks);
  expect(all.blanks).toBe(false);
  expect(all.values.length).toBe(3);

  // Values and blanks that are not in the column are dropped
  expect(
    dropMissingValues(
      { type: "Values", values: ["pear", "plum"], blanks: true },
      noBlanks,
    ),
  ).toEqual({ type: "Values", values: ["pear"], blanks: false });

  model.setUserInput(0, 4, 1, "");
  const withBlanks = model.getAutoFilterColumnValues(0, 0);
  const allWithBlanks = filterOfAllValues(withBlanks);
  expect(allWithBlanks.blanks).toBe(true);
  expect(allWithBlanks.values.length).toBe(2);
  expect(dropMissingValues(allWithBlanks, withBlanks)).toEqual(allWithBlanks);
  // Blanks that are not ticked stay that way
  expect(
    dropMissingValues({ ...allWithBlanks, blanks: false }, withBlanks).blanks,
  ).toBe(false);
});

test("a filter built with the helpers works in the model", () => {
  const model = new Model("workbook", "en", "UTC", "en");
  const rows = [
    ["Name", "Amount"],
    ["cherry", "30"],
    ["apple", "10"],
    ["pear", "20"],
  ];
  rows.forEach(([name, amount], index) => {
    model.setUserInput(0, index + 2, 2, name);
    model.setUserInput(0, index + 2, 3, amount);
  });
  // The data around a cell of the table
  const region = dataRegionAround(
    4,
    3,
    (row, column) => model.getFormattedCellValue(0, row, column) === "",
  );
  const range = filterRangeToString(region);
  expect(range).toBe("B2:C5");

  // Setting the filter applies it
  model.setAutoFilter(0, {
    range,
    sort: { column: 0, descending: false },
    columns: [
      {
        column: 0,
        filter: {
          type: "Custom",
          and: true,
          conditions: [fromUiCondition({ kind: "contains", value: "e" })],
        },
      },
    ],
  });
  expect(
    listColumnValues(model.getAutoFilterColumnValues(0, 0)).values.map(
      (v) => v.value,
    ),
  ).toEqual(["apple", "cherry", "pear"]);
  const visible = [3, 4, 5]
    .filter((row) => model.getRowHeight(0, row) > 0)
    .map((row) => model.getFormattedCellValue(0, row, 2));
  expect(visible).toEqual(["apple", "cherry", "pear"]);

  // "does not contain" hides them
  const autoFilter = model.getAutoFilter(0);
  expect(autoFilter).toBeDefined();
  if (autoFilter) {
    autoFilter.columns[0].filter = {
      type: "Custom",
      and: true,
      conditions: [fromUiCondition({ kind: "does_not_contain", value: "pp" })],
    };
    model.setAutoFilter(0, autoFilter);
  }
  expect(
    [3, 4, 5]
      .filter((row) => model.getRowHeight(0, row) > 0)
      .map((row) => model.getFormattedCellValue(0, row, 2)),
  ).toEqual(["cherry", "pear"]);
  // The filter of the other column hides "apple"
  expect(
    model
      .getAutoFilterColumnValues(0, 1)
      .filter((v) => v.hidden)
      .map((v) => v.value),
  ).toEqual(["10"]);
});

test("coveredHeaderColumns", () => {
  const range = { rowStart: 2, columnStart: 2, rowEnd: 10, columnEnd: 8 };
  const covered = coveredHeaderColumns(range, [
    // C2:E2, in the header: D and E are covered
    { row: 2, column: 3, width: 3, height: 1 },
    // A1:B3 reaches the header from outside: B is its first column in the range
    { row: 1, column: 1, width: 2, height: 3 },
    // H2:J2 leaves the range: nothing in it is covered
    { row: 2, column: 8, width: 3, height: 1 },
    // F4:G4, in the data
    { row: 4, column: 6, width: 2, height: 1 },
  ]);
  expect([...covered].sort()).toEqual([2, 3]);
  expect(coveredHeaderColumns(range, []).size).toBe(0);
});
