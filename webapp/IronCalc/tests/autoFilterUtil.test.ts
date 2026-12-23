import { readFile } from "node:fs/promises";
import { type FilterCondition, initSync, Model } from "@ironcalc/wasm";
import { beforeAll, expect, test } from "vitest";
import {
  addCondition,
  CONDITION_TYPES,
  conditionNeedsValue,
  conditionOperators,
  coveredHeaderColumns,
  dataRegionAround,
  dropMissingValues,
  filterOfAllValues,
  filterRangeToString,
  fromUiCondition,
  isConditionComplete,
  isConditionInvalid,
  listColumnValues,
  MAX_CONDITIONS,
  MAX_LISTED_VALUES,
  type NumberFormatter,
  type NumberParser,
  parseFilterRange,
  searchValues,
  tickValues,
  toUiCondition,
  type UiCondition,
  withConditionType,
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

// Numbers and dates as they are typed in English and in German. The serial
// number of a date is the days since the last day of 1899.
const serial = (year: number, month: number, day: number) =>
  Math.round((Date.UTC(year, month - 1, day) - Date.UTC(1899, 11, 30)) / 864e5);
const fromSerial = (value: number) =>
  new Date(Date.UTC(1899, 11, 30) + value * 864e5);
const parseEnglish: NumberParser = (text) => {
  const date = text.match(/^(\d+)\/(\d+)\/(\d{4})$/);
  if (date) {
    return { type: "Date", value: serial(+date[3], +date[1], +date[2]) };
  }
  return /^-?\d+(\.\d+)?$/.test(text.trim())
    ? { type: "Number", value: Number(text) }
    : undefined;
};
const parseGerman: NumberParser = (text) => {
  const date = text.match(/^(\d+)\.(\d+)\.(\d{4})$/);
  if (date) {
    return { type: "Date", value: serial(+date[3], +date[2], +date[1]) };
  }
  return /^-?\d+(,\d+)?$/.test(text.trim())
    ? { type: "Number", value: Number(text.replace(",", ".")) }
    : undefined;
};
const formatEnglish: NumberFormatter = {
  number: (value) => `${value}`,
  date: (value) => {
    const date = fromSerial(value);
    return `${date.getUTCMonth() + 1}/${date.getUTCDate()}/${date.getUTCFullYear()}`;
  },
};
const formatGerman: NumberFormatter = {
  number: (value) => `${value}`.replace(".", ","),
  date: (value) => {
    const date = fromSerial(value);
    const pad = (n: number) => `${n}`.padStart(2, "0");
    return `${pad(date.getUTCDate())}.${pad(date.getUTCMonth() + 1)}.${date.getUTCFullYear()}`;
  },
};

// All the conditions that can be picked
const allConditions = (value: string): UiCondition[] =>
  CONDITION_TYPES.flatMap((type) =>
    conditionNeedsValue(type)
      ? conditionOperators(type).map((operator) => ({ type, operator, value }))
      : [{ type, operator: "equals" as const, value: "" }],
  );

test("a condition is a type and an operator", () => {
  expect(CONDITION_TYPES).toEqual([
    "number",
    "text",
    "date",
    "blanks",
    "no_blanks",
  ]);
  expect(conditionOperators("number")).toEqual([
    "equals",
    "does_not_equal",
    "greater_than",
    "greater_than_or_equal",
    "less_than",
    "less_than_or_equal",
  ]);
  expect(conditionOperators("date")).toEqual(conditionOperators("number"));
  expect(conditionOperators("text")).toEqual([
    "contains",
    "does_not_contain",
    "begins_with",
    "ends_with",
    "equals",
    "does_not_equal",
  ]);
  expect(conditionOperators("blanks")).toEqual([]);
  expect(conditionOperators("no_blanks")).toEqual([]);
  expect(allConditions("a").length).toBe(20);
});

test("picking another type keeps what it can", () => {
  const condition: UiCondition = {
    type: "number",
    operator: "greater_than",
    value: "10",
  };
  expect(withConditionType(condition, "date")).toEqual({
    type: "date",
    operator: "greater_than",
    value: "10",
  });
  // a text is not greater than another
  expect(withConditionType(condition, "text")).toEqual({
    type: "text",
    operator: "contains",
    value: "10",
  });
  expect(
    withConditionType({ ...condition, operator: "equals" }, "text"),
  ).toEqual({ type: "text", operator: "equals", value: "10" });
  expect(withConditionType(condition, "blanks")).toEqual({
    type: "blanks",
    operator: "equals",
    value: "",
  });
});

test("conditions are written as the model wants them", () => {
  const from = (condition: UiCondition) =>
    fromUiCondition(condition, parseEnglish);
  const text = (operator: UiCondition["operator"], value: string) =>
    from({ type: "text", operator, value });
  expect(text("equals", "a")).toEqual({ type: "TextEquals", value: "a" });
  expect(text("does_not_equal", "a")).toEqual({
    type: "TextNotEquals",
    value: "a",
  });
  expect(text("contains", "e")).toEqual({ type: "TextEquals", value: "*e*" });
  expect(text("does_not_contain", "e")).toEqual({
    type: "TextNotEquals",
    value: "*e*",
  });
  expect(text("begins_with", "e")).toEqual({ type: "TextEquals", value: "e*" });
  expect(text("ends_with", "e")).toEqual({ type: "TextEquals", value: "*e" });
  // wildcards in the text are escaped
  expect(text("contains", "50*2?~")).toEqual({
    type: "TextEquals",
    value: "*50~*2~?~~*",
  });
  // a number typed in a condition with a text is a text
  expect(text("equals", "1.5")).toEqual({ type: "TextEquals", value: "1.5" });
  expect(text("contains", "1.5")).toEqual({
    type: "TextEquals",
    value: "*1.5*",
  });
  expect(from({ type: "blanks", operator: "equals", value: "" })).toEqual({
    type: "TextEquals",
    value: "",
  });
  expect(from({ type: "no_blanks", operator: "equals", value: "" })).toEqual({
    type: "TextNotEquals",
    value: "",
  });
  const types = {
    equals: "Equals",
    does_not_equal: "NotEquals",
    greater_than: "GreaterThan",
    greater_than_or_equal: "GreaterThanOrEqual",
    less_than: "LessThan",
    less_than_or_equal: "LessThanOrEqual",
  } as const;
  for (const operator of conditionOperators("number")) {
    const name = types[operator as keyof typeof types];
    expect(from({ type: "number", operator, value: "1.5" })).toEqual({
      type: `Number${name}`,
      value: 1.5,
    });
    expect(from({ type: "date", operator, value: "1/15/2024" })).toEqual({
      type: `Date${name}`,
      value: 45306,
    });
    // a date is not a number and a number is not a date
    expect(from({ type: "number", operator, value: "1/15/2024" })).toBeNull();
    expect(from({ type: "date", operator, value: "45306" })).toBeNull();
    expect(from({ type: "number", operator, value: "1.5*" })).toBeNull();
  }
});

test("numbers and dates are needed where they are", () => {
  for (const condition of allConditions("abc")) {
    const { type } = condition;
    const needsNumber = type === "number" || type === "date";
    const good = {
      ...condition,
      value: type === "date" ? "1/15/2024" : type === "number" ? "2" : "abc",
    };
    const empty = { ...condition, value: "" };
    expect(fromUiCondition(condition, parseEnglish) === null).toBe(needsNumber);
    expect(isConditionInvalid(condition, parseEnglish)).toBe(needsNumber);
    expect(isConditionComplete(condition, parseEnglish)).toBe(!needsNumber);
    expect(isConditionInvalid(good, parseEnglish)).toBe(false);
    expect(isConditionComplete(good, parseEnglish)).toBe(true);
    // nothing typed yet is not wrong, but it is not ready either
    expect(isConditionInvalid(empty, parseEnglish)).toBe(false);
    expect(isConditionComplete(empty, parseEnglish)).toBe(
      !conditionNeedsValue(type),
    );
  }
});

test("numbers are typed and shown in the locale", () => {
  const typed: UiCondition = {
    type: "number",
    operator: "greater_than",
    value: "1,5",
  };
  // In English "1,5" is not a number
  expect(fromUiCondition(typed, parseEnglish)).toBeNull();
  const condition = fromUiCondition(typed, parseGerman);
  expect(condition).toEqual({ type: "NumberGreaterThan", value: 1.5 });
  if (condition) {
    expect(toUiCondition(condition, formatGerman)).toEqual(typed);
    expect(toUiCondition(condition, formatEnglish)).toEqual({
      ...typed,
      value: "1.5",
    });
  }
});

test("conditions survive a round trip", () => {
  const values = ["e", "10", "1/15/2024", "a b", "50*2?~", "*", "~"];
  for (const value of ["", ...values]) {
    for (const condition of allConditions(value)) {
      const { type, operator } = condition;
      const isEquals = operator === "equals" || operator === "does_not_equal";
      if (type === "text" && isEquals) {
        // "equals nothing" is how "blanks" is written, and `*` reads as a
        // wildcard when it is not escaped
        if (value === "" || /[*]/.test(value)) {
          continue;
        }
      }
      // "ends with nothing" and "begins with nothing" are the same pattern
      if (operator === "begins_with" && value === "") {
        continue;
      }
      const stored = fromUiCondition(condition, parseEnglish);
      const isWrong =
        (type === "number" && value !== "10") ||
        (type === "date" && value !== "1/15/2024");
      if (isWrong) {
        expect(stored).toBeNull();
        continue;
      }
      expect(stored).not.toBeNull();
      if (stored) {
        expect(toUiCondition(stored, formatEnglish)).toEqual(condition);
      }
    }
  }
});

test("a column has at most two conditions, like in an xlsx file", () => {
  expect(MAX_CONDITIONS).toBe(2);
  const one: UiCondition[] = [{ type: "text", operator: "equals", value: "a" }];
  const two = addCondition(one);
  expect(two).toEqual([
    ...one,
    { type: "text", operator: "contains", value: "" },
  ]);
  expect(addCondition(two)).toEqual(two);
});

test("conditions from a file are shown in the simplest way", () => {
  const to = (condition: FilterCondition) =>
    toUiCondition(condition, formatEnglish);
  expect(to({ type: "TextEquals", value: "*e*" })).toEqual({
    type: "text",
    operator: "contains",
    value: "e",
  });
  // Excel writes "is not blank" with a space
  expect(to({ type: "TextNotEquals", value: " " })).toEqual({
    type: "no_blanks",
    operator: "equals",
    value: "",
  });
  // a pattern we have no name for stays as it is
  expect(to({ type: "TextEquals", value: "a*b" })).toEqual({
    type: "text",
    operator: "equals",
    value: "a*b",
  });
  expect(to({ type: "TextEquals", value: "?a*" })).toEqual({
    type: "text",
    operator: "equals",
    value: "?a*",
  });
  expect(to({ type: "TextNotEquals", value: "a*" })).toEqual({
    type: "text",
    operator: "does_not_equal",
    value: "a*",
  });
  expect(to({ type: "NumberLessThanOrEqual", value: 3 })).toEqual({
    type: "number",
    operator: "less_than_or_equal",
    value: "3",
  });
  expect(to({ type: "NumberNotEquals", value: 1.5 })).toEqual({
    type: "number",
    operator: "does_not_equal",
    value: "1.5",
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
          conditions: [{ type: "TextEquals", value: "*e*" }],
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
      conditions: [{ type: "TextNotEquals", value: "*pp*" }],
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

test("dates are stored as dates and shown as dates", () => {
  const day = serial(2024, 1, 15);
  expect(day).toBe(45306);
  for (const operator of conditionOperators("date")) {
    const typed: UiCondition = { type: "date", operator, value: "15.01.2024" };
    const condition = fromUiCondition(typed, parseGerman);
    expect(condition?.type.startsWith("Date")).toBe(true);
    expect(condition?.value).toBe(day);
    if (condition) {
      expect(toUiCondition(condition, formatGerman)).toEqual(typed);
      expect(toUiCondition(condition, formatEnglish)).toEqual({
        ...typed,
        value: "1/15/2024",
      });
    }
  }
  // The same number that is not a date is shown as a number
  expect(
    toUiCondition({ type: "NumberGreaterThan", value: day }, formatGerman),
  ).toEqual({ type: "number", operator: "greater_than", value: "45306" });
});

test("conditions typed in a locale keep working in another", () => {
  const model = new Model("Workbook1", "de", "UTC", "en");
  // The second column is not a column of dates: its first number is not one
  const rows = [
    ["Amount", "Day"],
    ["1,5", "45306"],
    ["2,5", "20.03.2024"],
    ["0,5", "01.12.2023"],
  ];
  rows.forEach(([amount, day], index) => {
    model.setUserInput(0, index + 1, 1, amount);
    model.setUserInput(0, index + 1, 2, day);
  });
  const parseNumber: NumberParser = (text) => model.parseAutoFilterNumber(text);
  const format: NumberFormatter = {
    number: (value) => model.formatAutoFilterNumber(value),
    date: (value) => model.formatAutoFilterDate(value),
  };
  const typed: UiCondition[] = [
    { type: "number", operator: "greater_than", value: "1,2" },
    { type: "date", operator: "greater_than_or_equal", value: "01.01.2024" },
  ];
  const conditions = typed.map((c) => fromUiCondition(c, parseNumber));
  expect(conditions).toEqual([
    { type: "NumberGreaterThan", value: 1.2 },
    { type: "DateGreaterThanOrEqual", value: 45292 },
  ]);
  model.setAutoFilter(0, {
    range: "A1:B4",
    columns: conditions.map((condition, column) => ({
      column,
      filter: {
        type: "Custom",
        and: false,
        conditions: condition ? [condition] : [],
      },
    })),
  });
  const visible = () =>
    [2, 3, 4].filter((row) => model.getRowHeight(0, row) > 0);
  expect(visible()).toEqual([2, 3]);
  const shown = () =>
    (model.getAutoFilter(0)?.columns ?? []).map(({ filter }) =>
      filter.type === "Custom"
        ? toUiCondition(filter.conditions[0], format)
        : null,
    );
  expect(shown()).toEqual(typed);

  model.setLocale("en");
  model.applyAutoFilter(0);
  expect(visible()).toEqual([2, 3]);
  expect(shown()).toEqual([
    { type: "number", operator: "greater_than", value: "1.2" },
    { type: "date", operator: "greater_than_or_equal", value: "1/1/2024" },
  ]);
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
