import type {
  AutoFilter,
  Filter,
  FilterCondition,
  FilterOperator,
  FilterValue,
  MergedCell,
  Model,
} from "@ironcalc/wasm";
import { columnNameFromNumber } from "@ironcalc/wasm";

const LAST_ROW = 1_048_576;
const LAST_COLUMN = 16_384;

// The guess of the range of a new filter does not look further than this
const MAX_GUESS_ROWS = 10_000;
const MAX_GUESS_COLUMNS = 200;

// At most this many different values are listed in the values filter
export const MAX_LISTED_VALUES = 1000;

// An xlsx file cannot have more conditions in a column: the filter of a column
// with more of them is lost when the workbook is exported
export const MAX_CONDITIONS = 2;

export interface FilterRange {
  rowStart: number;
  columnStart: number;
  rowEnd: number;
  columnEnd: number;
}

function columnNumberFromName(name: string): number {
  let column = 0;
  for (const char of name.toUpperCase()) {
    column = column * 26 + (char.charCodeAt(0) - 64);
  }
  return column;
}

/** Parses a range like "B4:L28" (or a single cell like "B4") */
export function parseFilterRange(range: string): FilterRange | null {
  const match = range
    .trim()
    .match(
      /^\$?([A-Za-z]{1,3})\$?(\d{1,7})(?::\$?([A-Za-z]{1,3})\$?(\d{1,7}))?$/,
    );
  if (!match) {
    return null;
  }
  const columnStart = columnNumberFromName(match[1]);
  const rowStart = Number(match[2]);
  const columnEnd = match[3] ? columnNumberFromName(match[3]) : columnStart;
  const rowEnd = match[4] ? Number(match[4]) : rowStart;
  const isValid =
    rowStart >= 1 &&
    columnStart >= 1 &&
    rowStart <= rowEnd &&
    columnStart <= columnEnd &&
    rowEnd <= LAST_ROW &&
    columnEnd <= LAST_COLUMN;
  return isValid ? { rowStart, columnStart, rowEnd, columnEnd } : null;
}

export function filterRangeToString(range: FilterRange): string {
  const start = `${columnNameFromNumber(range.columnStart)}${range.rowStart}`;
  const end = `${columnNameFromNumber(range.columnEnd)}${range.rowEnd}`;
  return `${start}:${end}`;
}

/** The range of the autofilter of the sheet, if there is one */
export function getAutoFilterRange(
  autoFilter: AutoFilter | undefined | null,
): FilterRange | null {
  return autoFilter ? parseFilterRange(autoFilter.range) : null;
}

/**
 * The columns of the autofilter (the first one is 0) that a merged cell of
 * the header covers: all the columns of the merged cell but its first one.
 * They have no button and are not offered to filter or sort: a merged header
 * cell stands for its first column.
 */
export function coveredHeaderColumns(
  range: FilterRange,
  mergedCells: MergedCell[],
): Set<number> {
  const covered = new Set<number>();
  for (const merge of mergedCells) {
    if (
      range.rowStart < merge.row ||
      range.rowStart >= merge.row + merge.height
    ) {
      continue;
    }
    const first = Math.max(merge.column, range.columnStart);
    const last = Math.min(merge.column + merge.width - 1, range.columnEnd);
    for (let column = first + 1; column <= last; column += 1) {
      covered.add(column - range.columnStart);
    }
  }
  return covered;
}

/**
 * Tells whether a row (or column) next to a range that only grows has data. It
 * remembers the cells it found empty, so asking again about the same line only
 * looks at the ones that are new.
 */
function lineScanner(isEmpty: (line: number, position: number) => boolean) {
  // The cells of `line` from `first` to `last` are empty
  let empty: { line: number; first: number; last: number } | null = null;
  return (line: number, first: number, last: number): boolean => {
    const known = empty?.line === line ? empty : null;
    for (let i = first; i <= last; i += 1) {
      if (known && i === known.first) {
        i = known.last;
      } else if (!isEmpty(line, i)) {
        return true;
      }
    }
    empty = { line, first, last };
    return false;
  };
}

/**
 * The block of data around a cell: the smallest range that contains the cell
 * and is surrounded by empty cells (or the edges of the sheet).
 * `isEmpty` tells whether a cell is empty.
 */
export function dataRegionAround(
  row: number,
  column: number,
  isEmpty: (row: number, column: number) => boolean,
): FilterRange {
  const range = {
    rowStart: row,
    columnStart: column,
    rowEnd: row,
    columnEnd: column,
  };
  const isEmptyInColumn = (c: number, r: number) => isEmpty(r, c);
  const hasDataBelow = lineScanner(isEmpty);
  const hasDataAbove = lineScanner(isEmpty);
  const hasDataRight = lineScanner(isEmptyInColumn);
  const hasDataLeft = lineScanner(isEmptyInColumn);
  let grown = true;
  while (grown) {
    grown = false;
    const height = range.rowEnd - range.rowStart + 1;
    const width = range.columnEnd - range.columnStart + 1;
    if (height < MAX_GUESS_ROWS) {
      if (
        range.rowEnd < LAST_ROW &&
        hasDataBelow(range.rowEnd + 1, range.columnStart, range.columnEnd)
      ) {
        range.rowEnd += 1;
        grown = true;
      }
      if (
        range.rowStart > 1 &&
        hasDataAbove(range.rowStart - 1, range.columnStart, range.columnEnd)
      ) {
        range.rowStart -= 1;
        grown = true;
      }
    }
    if (width < MAX_GUESS_COLUMNS) {
      if (
        range.columnEnd < LAST_COLUMN &&
        hasDataRight(range.columnEnd + 1, range.rowStart, range.rowEnd)
      ) {
        range.columnEnd += 1;
        grown = true;
      }
      if (
        range.columnStart > 1 &&
        hasDataLeft(range.columnStart - 1, range.rowStart, range.rowEnd)
      ) {
        range.columnStart -= 1;
        grown = true;
      }
    }
  }
  return range;
}

/** The range for a new filter: the selected one or, if it is a single cell,
 *  the data around it */
export function guessFilterRange(model: Model): string {
  const {
    sheet,
    row,
    column,
    range: [rowStart, columnStart, rowEnd, columnEnd],
  } = model.getSelectedView();
  if (rowStart !== rowEnd || columnStart !== columnEnd) {
    return filterRangeToString({
      rowStart: Math.min(rowStart, rowEnd),
      columnStart: Math.min(columnStart, columnEnd),
      rowEnd: Math.max(rowStart, rowEnd),
      columnEnd: Math.max(columnStart, columnEnd),
    });
  }
  return filterRangeToString(
    dataRegionAround(
      row,
      column,
      (r, c) => model.getFormattedCellValue(sheet, r, c) === "",
    ),
  );
}

// What the user picks in a condition. The model only has the six comparison
// operators: the text ones are written as wildcards and the blank ones as a
// comparison with the empty string.
export const CONDITION_KINDS = [
  "equal",
  "not_equal",
  "greater_than",
  "greater_than_or_equal",
  "less_than",
  "less_than_or_equal",
  "contains",
  "does_not_contain",
  "begins_with",
  "ends_with",
  "is_blank",
  "is_not_blank",
] as const;

export type ConditionKind = (typeof CONDITION_KINDS)[number];

export interface UiCondition {
  kind: ConditionKind;
  value: string;
}

export function conditionNeedsValue(kind: ConditionKind): boolean {
  return kind !== "is_blank" && kind !== "is_not_blank";
}

/** Adds an empty condition, unless there are `MAX_CONDITIONS` already */
export function addCondition(conditions: UiCondition[]): UiCondition[] {
  return conditions.length < MAX_CONDITIONS
    ? [...conditions, { kind: "contains", value: "" }]
    : conditions;
}

// In a wildcard pattern `~` escapes the next character
function escapeWildcards(text: string): string {
  return text.replace(/[~*?]/g, "~$&");
}

/** Splits a pattern in literal text and wildcards. */
function tokenize(pattern: string): { wildcard: boolean; char: string }[] {
  const tokens = [];
  for (let i = 0; i < pattern.length; i += 1) {
    const char = pattern[i];
    if (char === "~" && i + 1 < pattern.length) {
      i += 1;
      tokens.push({ wildcard: false, char: pattern[i] });
    } else {
      tokens.push({ wildcard: char === "*" || char === "?", char });
    }
  }
  return tokens;
}

const COMPARISONS: Record<FilterOperator, ConditionKind> = {
  Equal: "equal",
  NotEqual: "not_equal",
  GreaterThan: "greater_than",
  GreaterThanOrEqual: "greater_than_or_equal",
  LessThan: "less_than",
  LessThanOrEqual: "less_than_or_equal",
};

/** How a condition of the model is shown to the user */
export function toUiCondition(condition: FilterCondition): UiCondition {
  const { operator, value } = condition;
  const isEquality = operator === "Equal" || operator === "NotEqual";
  if (!isEquality) {
    return { kind: COMPARISONS[operator], value };
  }
  if (value.trim() === "") {
    return {
      kind: operator === "Equal" ? "is_blank" : "is_not_blank",
      value: "",
    };
  }
  const tokens = tokenize(value);
  const isStar = (index: number) =>
    tokens[index]?.wildcard === true && tokens[index].char === "*";
  const startsWithStar = isStar(0);
  const endsWithStar = tokens.length > 1 && isStar(tokens.length - 1);
  const inner = tokens.slice(
    startsWithStar ? 1 : 0,
    endsWithStar ? tokens.length - 1 : tokens.length,
  );
  // `**` is "contains" with nothing typed yet
  const innerIsLiteral = inner.every((token) => !token.wildcard);
  if (innerIsLiteral && (startsWithStar || endsWithStar)) {
    const text = inner.map((token) => token.char).join("");
    if (startsWithStar && endsWithStar) {
      return {
        kind: operator === "Equal" ? "contains" : "does_not_contain",
        value: text,
      };
    }
    if (operator === "Equal") {
      return {
        kind: startsWithStar ? "ends_with" : "begins_with",
        value: text,
      };
    }
  }
  return { kind: COMPARISONS[operator], value };
}

/** The condition of the model for what the user picked */
export function fromUiCondition(condition: UiCondition): FilterCondition {
  const { kind, value } = condition;
  switch (kind) {
    case "equal":
      return { operator: "Equal", value };
    case "not_equal":
      return { operator: "NotEqual", value };
    case "greater_than":
      return { operator: "GreaterThan", value };
    case "greater_than_or_equal":
      return { operator: "GreaterThanOrEqual", value };
    case "less_than":
      return { operator: "LessThan", value };
    case "less_than_or_equal":
      return { operator: "LessThanOrEqual", value };
    case "contains":
      return { operator: "Equal", value: `*${escapeWildcards(value)}*` };
    case "does_not_contain":
      return { operator: "NotEqual", value: `*${escapeWildcards(value)}*` };
    case "begins_with":
      return { operator: "Equal", value: `${escapeWildcards(value)}*` };
    case "ends_with":
      return { operator: "Equal", value: `*${escapeWildcards(value)}` };
    case "is_blank":
      return { operator: "Equal", value: "" };
    case "is_not_blank":
      return { operator: "NotEqual", value: "" };
  }
}

export interface ColumnValues {
  /** The different texts in the column, sorted. Blanks are not among them */
  values: FilterValue[];
  /** The blank cells of the column, if it has any */
  blanks: FilterValue | null;
  /** There are more values than the ones listed */
  truncated: boolean;
}

/**
 * The values of a column of the autofilter (see `getAutoFilterColumnValues`)
 * as the values filter lists them: sorted, the blanks apart and not more
 * than `MAX_LISTED_VALUES`.
 */
export function listColumnValues(all: FilterValue[]): ColumnValues {
  const blanks = all.find((v) => v.value === "") ?? null;
  const sorted = all
    .filter((v) => v.value !== "")
    .sort((a, b) =>
      a.value.localeCompare(b.value, undefined, {
        numeric: true,
        sensitivity: "base",
      }),
    );
  return {
    values: sorted.slice(0, MAX_LISTED_VALUES),
    blanks,
    truncated: sorted.length > MAX_LISTED_VALUES,
  };
}

export type ValuesFilter = Extract<Filter, { type: "Values" }>;

/** A filter that shows every row of a column with these values. Blanks are
 *  only in it if the column has any. */
export function filterOfAllValues(all: FilterValue[]): ValuesFilter {
  return {
    type: "Values",
    values: all.map((v) => v.value).filter((value) => value !== ""),
    blanks: all.some((v) => v.value === ""),
  };
}

/** The values that contain `search`, ignoring the case. Blanks are searched by
 *  the label they are listed with. */
export function searchValues(
  all: FilterValue[],
  search: string,
  blanksLabel: string,
): FilterValue[] {
  const query = search.trim().toLowerCase();
  return all.filter((v) =>
    (v.value || blanksLabel).toLowerCase().includes(query),
  );
}

/** Ticks or unticks some values of the filter. The others stay as they are. */
export function tickValues(
  filter: ValuesFilter,
  changed: FilterValue[],
  checked: boolean,
): ValuesFilter {
  const keys = new Set(changed.map((v) => v.value.toLowerCase()));
  const others = filter.values.filter((v) => !keys.has(v.toLowerCase()));
  const ticked = checked
    ? changed.map((v) => v.value).filter((value) => value !== "")
    : [];
  return {
    ...filter,
    values: [...others, ...ticked],
    blanks: keys.has("") ? checked : filter.blanks,
  };
}

/** The filter without the values, or the blanks, that are not in the column */
export function dropMissingValues(
  filter: ValuesFilter,
  all: FilterValue[],
): ValuesFilter {
  const inColumn = new Set(all.map((v) => v.value.toLowerCase()));
  return {
    ...filter,
    values: filter.values.filter((v) => inColumn.has(v.toLowerCase())),
    blanks: filter.blanks && inColumn.has(""),
  };
}
