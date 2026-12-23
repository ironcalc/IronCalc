import type {
  AutoFilter,
  Filter,
  FilterCondition,
  FilterNumber,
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

// What the user picks in a condition: first what is compared, a number, a
// text or a date, and then how. The model has the six comparisons with a
// number, the same six with a date and the two with a text: "contains" and the
// like are written as wildcards and the blank ones as a comparison with the
// empty text.
export const CONDITION_TYPES = [
  "number",
  "text",
  "date",
  "blanks",
  "no_blanks",
] as const;

export type ConditionType = (typeof CONDITION_TYPES)[number];

const COMPARISON_OPERATORS = [
  "equals",
  "does_not_equal",
  "greater_than",
  "greater_than_or_equal",
  "less_than",
  "less_than_or_equal",
] as const;

const TEXT_OPERATORS = [
  "contains",
  "does_not_contain",
  "begins_with",
  "ends_with",
  "equals",
  "does_not_equal",
] as const;

export type ConditionOperator =
  | (typeof COMPARISON_OPERATORS)[number]
  | (typeof TEXT_OPERATORS)[number];

export interface UiCondition {
  type: ConditionType;
  // It means nothing in "blanks" and "no_blanks"
  operator: ConditionOperator;
  value: string;
}

/** The operators to pick from: none for "blanks" and "no_blanks" */
export function conditionOperators(
  type: ConditionType,
): readonly ConditionOperator[] {
  switch (type) {
    case "number":
    case "date":
      return COMPARISON_OPERATORS;
    case "text":
      return TEXT_OPERATORS;
    default:
      return [];
  }
}

export function conditionNeedsValue(type: ConditionType): boolean {
  return type !== "blanks" && type !== "no_blanks";
}

/** The condition after picking another type: it keeps the operator if the
 *  new type has it, and what is typed if the new type has a value */
export function withConditionType(
  condition: UiCondition,
  type: ConditionType,
): UiCondition {
  const operators = conditionOperators(type);
  return {
    type,
    operator: operators.includes(condition.operator)
      ? condition.operator
      : (operators[0] ?? "equals"),
    value: conditionNeedsValue(type) ? condition.value : "",
  };
}

/** Reads what the user typed as a number or a date in the locale of the
 *  workbook: `model.parseAutoFilterNumber` */
export type NumberParser = (text: string) => FilterNumber | undefined;

/** Writes a number, or a date (that is a serial number), as the user would
 *  type it in the locale of the workbook: `model.formatAutoFilterNumber` and
 *  `model.formatAutoFilterDate` */
export interface NumberFormatter {
  number: (value: number) => string;
  date: (value: number) => string;
}

/** Adds an empty condition, unless there are `MAX_CONDITIONS` already */
export function addCondition(conditions: UiCondition[]): UiCondition[] {
  return conditions.length < MAX_CONDITIONS
    ? [...conditions, { type: "text", operator: "contains", value: "" }]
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

// The comparisons with a number or a date: `NumberGreaterThan`,
// `DateGreaterThan`...
const COMPARISONS = {
  Equals: "equals",
  NotEquals: "does_not_equal",
  GreaterThan: "greater_than",
  GreaterThanOrEqual: "greater_than_or_equal",
  LessThan: "less_than",
  LessThanOrEqual: "less_than_or_equal",
} as const;

type Comparison = keyof typeof COMPARISONS;

/** How a condition of the model is shown to the user */
export function toUiCondition(
  condition: FilterCondition,
  format: NumberFormatter,
): UiCondition {
  if (condition.type !== "TextEquals" && condition.type !== "TextNotEquals") {
    // `NumberEquals`, `DateGreaterThan`...
    const isDate = condition.type.startsWith("Date");
    const prefix = isDate ? "Date" : "Number";
    const comparison = condition.type.slice(prefix.length) as Comparison;
    return {
      type: isDate ? "date" : "number",
      operator: COMPARISONS[comparison],
      value: isDate
        ? format.date(condition.value)
        : format.number(condition.value),
    };
  }
  const { value } = condition;
  const isEqual = condition.type === "TextEquals";
  if (value.trim() === "") {
    return {
      type: isEqual ? "blanks" : "no_blanks",
      operator: "equals",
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
        type: "text",
        operator: isEqual ? "contains" : "does_not_contain",
        value: text,
      };
    }
    if (isEqual) {
      return {
        type: "text",
        operator: startsWithStar ? "ends_with" : "begins_with",
        value: text,
      };
    }
  }
  return {
    type: "text",
    operator: isEqual ? "equals" : "does_not_equal",
    value,
  };
}

/**
 * The condition of the model for what the user picked.
 *  * A condition with a number needs a number and one with a date needs a
 *    date: without it the result is `null`.
 *  * The conditions with a text compare texts, also if a number is typed.
 */
export function fromUiCondition(
  condition: UiCondition,
  parseNumber: NumberParser,
): FilterCondition | null {
  const { type, operator, value } = condition;
  const equals = (text: string): FilterCondition => ({
    type: "TextEquals",
    value: text,
  });
  const notEquals = (text: string): FilterCondition => ({
    type: "TextNotEquals",
    value: text,
  });
  switch (type) {
    case "blanks":
      return equals("");
    case "no_blanks":
      return notEquals("");
    case "number":
    case "date": {
      const number = parseNumber(value);
      const wanted = type === "date" ? "Date" : "Number";
      const comparison = (Object.keys(COMPARISONS) as Comparison[]).find(
        (key) => COMPARISONS[key] === operator,
      );
      return number?.type === wanted && comparison
        ? { type: `${wanted}${comparison}`, value: number.value }
        : null;
    }
    case "text":
      switch (operator) {
        case "contains":
          return equals(`*${escapeWildcards(value)}*`);
        case "does_not_contain":
          return notEquals(`*${escapeWildcards(value)}*`);
        case "begins_with":
          return equals(`${escapeWildcards(value)}*`);
        case "ends_with":
          return equals(`*${escapeWildcards(value)}`);
        case "equals":
          return equals(value);
        case "does_not_equal":
          return notEquals(value);
        default:
          return null;
      }
  }
}

/** Whether something that is not a number, or not a date, is typed in a
 *  condition that needs one */
export function isConditionInvalid(
  condition: UiCondition,
  parseNumber: NumberParser,
): boolean {
  return (
    condition.value !== "" && fromUiCondition(condition, parseNumber) === null
  );
}

/** Whether the condition is ready to be applied: it has a value if it needs
 *  one, and it is a number or a date if it needs one */
export function isConditionComplete(
  condition: UiCondition,
  parseNumber: NumberParser,
): boolean {
  if (!conditionNeedsValue(condition.type)) {
    return true;
  }
  return (
    condition.value !== "" && fromUiCondition(condition, parseNumber) !== null
  );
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
