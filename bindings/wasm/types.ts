export interface Area {
  sheet: number;
  row: number;
  column: number;
  width: number;
  height: number;
}

// A rectangular range displayed as a single cell, anchored at its top-left
// corner. `width` is the number of columns and `height` the number of rows.
export interface MergedCell {
  row: number;
  column: number;
  width: number;
  height: number;
}

// Consecutive rows or columns (`first..=last`, 1-based) sharing a size in
// pixels. A hidden row or column has size 0.
export interface SizeRun {
  first: number;
  last: number;
  size: number;
}

// The sizes along one axis of a sheet (its rows or its columns): the runs
// with a non-default size. Everything not covered by a run has
// `default_size`. See `Model.getRowSizes` and `Model.getColumnSizes`.
export interface AxisSizes {
  default_size: number;
  runs: SizeRun[];
}

// The formatted value of a cell, see `Model.getFormattedCell`. `color` is
// the color of the number format section (`[Red]`, `[Color10]`, ...) as
// `#RRGGBB`, missing if the section sets none. It takes precedence over the
// font color of the cell.
export interface FormattedCell {
  text: string;
  color?: string;
}

// The formatted value of a non-empty cell in a CellsBlock. `cell_type` is
// the value `Model.getCellType` returns for the cell. `color` is as in
// FormattedCell.
export interface CellText {
  row: number;
  column: number;
  text: string;
  color?: string;
  cell_type: number;
}

// Consecutive cells of one row of a CellsBlock sharing a fill colour:
// `color` is the resolved colour (as `Model.resolveColor` gives it), or ""
// for cells without a fill.
export interface FillRun {
  row: number;
  column: number;
  width: number;
  color: string;
}

// A rectangle of cells with their styles and texts, see
// `Model.getCellsBlock`. `styles` lists each distinct style once;
// `style_indices` gives, for every cell in row-major order, the index of its
// style; `texts` lists the non-empty cells in row-major order; `fills`
// covers every cell as runs of one fill colour along each row, in row-major
// order.
export interface CellsBlock {
  row: number;
  column: number;
  width: number;
  height: number;
  styles: ExtendedCellStyle[];
  style_indices: number[];
  texts: CellText[];
  fills: FillRun[];
}

export enum BorderType {
  All = "All",
  Inner = "Inner",
  Outer = "Outer",
  Top = "Top",
  Right = "Right",
  Bottom = "Bottom",
  Left = "Left",
  CenterH = "CenterH",
  CenterV = "CenterV",
  None = "None",
}

export interface BorderArea {
  item: BorderItem;
  type: BorderType;
}

type ErrorType =
  | "REF"
  | "NAME"
  | "VALUE"
  | "DIV"
  | "NA"
  | "NUM"
  | "ERROR"
  | "NIMPL"
  | "SPILL"
  | "CALC"
  | "CIRC";

type OpCompareType =
  | "LessThan"
  | "GreaterThan"
  | "Equal"
  | "LessOrEqualThan"
  | "GreaterOrEqualThan"
  | "NonEqual";

type OpSumType = "Add" | "Minus";

type OpProductType = "Times" | "Divide";

interface ReferenceType {
  sheet: string | null;
  row: number;
  column: number;
  absolute_column: boolean;
  absolute_row: boolean;
}

interface ParsedReferenceType {
  column: number;
  row: number;
  absolute_column: boolean;
  absolute_row: boolean;
}

interface Reference {
  Reference: ReferenceType;
}

interface Range {
  Range: {
    sheet: string | null;
    left: ParsedReferenceType;
    right: ParsedReferenceType;
  };
}

export type TokenType =
  | "Illegal"
  | "EOF"
  | { Ident: string }
  | { String: string }
  | { Boolean: boolean }
  | { Number: number }
  | { Error: ErrorType }
  | { Compare: OpCompareType }
  | { Sum: OpSumType }
  | { Product: OpProductType }
  | "Power"
  | "LeftParenthesis"
  | "RightParenthesis"
  | "Colon"
  | "Semicolon"
  | "LeftBracket"
  | "RightBracket"
  | "LeftBrace"
  | "RightBrace"
  | "Comma"
  | "Bang"
  | "Percent"
  | "And"
  | "Spill"
  | "Backslash"
  | Reference
  | Range;

export interface MarkedToken {
  token: TokenType;
  start: number;
  end: number;
}

// What the grammar accepts at a cursor position while typing a formula.
// `{ FunctionName }` carries the partial name typed so far; `{ Argument }`
// carries the function name and the 1-based argument index.
export type ExpectedTokens =
  | "Range"
  | "Other"
  | { FunctionName: string }
  | { Argument: [string, number] };

export interface CompletionContext {
  expecting: ExpectedTokens[];
  // The span [replace_from, cursor) the UI should replace when inserting a
  // completion (e.g. the partial name being typed).
  replace_from: number;
}

export type CellArrayStructure =
  | "SingleCell"
  | { DynamicChild: [number, number, number, number] }
  | { DynamicAnchor: [number, number] }
  | { ArrayAnchor: [number, number] }
  | { ArrayChild: [number, number, number, number] };

export interface WorksheetProperties {
  name: string;
  /** Tab color. Absent when Color::None. */
  color?: Color;
  sheet_id: number;
  state: string;
}

/**
 * A cell color value. Matches the Rust `Color` enum serialized with `#[serde(untagged)]`:
 * - `string`           → `Color::Rgb("#RRGGBB")`
 * - `[number, number]` → `Color::Theme(index, tint)`
 * - absent/undefined   → `Color::None` (field omitted via skip_serializing_if)
 *
 * Pass to `model.resolveColor(color)` to get the final CSS hex string.
 */
export type Color = string | [number, number] | undefined;

interface CellStyleFill {
  color?: Color;
}

interface CellStyleFont {
  u: boolean;
  b: boolean;
  i: boolean;
  strike: boolean;
  sz: number;
  color?: Color;
  name: string;
  family: number;
  scheme: string;
}

export interface BorderOptions {
  color?: Color;
  style: BorderStyle;
  border: BorderType;
}

export enum BorderStyle {
  Thin = "thin",
  Medium = "medium",
  Thick = "thick",
  Double = "double",
  Dotted = "dotted",
  SlantDashDot = "slantdashdot",
  MediumDashed = "mediumdashed",
  MediumDashDotDot = "mediumdashdotdot",
  MediumDashDot = "mediumdashdot",
}

interface BorderItem {
  style: BorderStyle;
  color?: Color;
}

interface CellStyleBorder {
  diagonal_up?: boolean;
  diagonal_down?: boolean;
  left?: BorderItem;
  right?: BorderItem;
  top?: BorderItem;
  bottom?: BorderItem;
  diagonal?: BorderItem;
}

export type VerticalAlignment =
  | "bottom"
  | "center"
  | "distributed"
  | "justify"
  | "top";

export type HorizontalAlignment =
  | "left"
  | "center"
  | "right"
  | "general"
  | "centerContinuous"
  | "distributed"
  | "fill"
  | "justify";

interface Alignment {
  horizontal: HorizontalAlignment;
  vertical: VerticalAlignment;
  wrap_text: boolean;
}

export interface CellStyle {
  read_only: boolean;
  quote_prefix: boolean;
  fill: CellStyleFill;
  font: CellStyleFont;
  border: CellStyleBorder;
  num_fmt: string;
  alignment?: Alignment;
}

export type ValueOperator =
  | "Equal"
  | "GreaterThan"
  | "GreaterThanOrEqual"
  | "LessThan"
  | "LessThanOrEqual"
  | "NotEqual"
  | "Between"
  | "NotBetween";

export type TextOperator =
  | "Contains"
  | "DoesNotContain"
  | "BeginsWith"
  | "EndsWith"
  | "Equals";

export type PeriodType =
  | "Between"
  | "NotBetween"
  | "Yesterday"
  | "Today"
  | "Tomorrow"
  | "Last7Days"
  | "Next7Days"
  | "LastWeek"
  | "ThisWeek"
  | "NextWeek"
  | "LastMonth"
  | "ThisMonth"
  | "NextMonth"
  | "LastYear"
  | "ThisYear"
  | "NextYear";

export type Icon =
  | "ArrowUp"
  | "ArrowRight"
  | "ArrowDown"
  | "ArrowAngleUp"
  | "ArrowAngleDown"
  | "Circle"
  | "TriangleUp"
  | "TriangleDown"
  | "FlatRectangle"
  | "Rhombus"
  | "Flag"
  | "Check"
  | "Cross"
  | "Exclamation"
  | "Star"
  | "Heart"
  | "ThumbsUp"
  | "ThumbsDown"
  | "TriangleUpFilled"
  | "TriangleDownFilled";

export type Cfvo =
  | "Min"
  | "Max"
  | { Number: number }
  | { Percent: number }
  | { Percentile: number }
  | { Formula: string };

export interface ColorScaleThreshold {
  cfvo: Cfvo;
  color: Color;
}

export interface IconThreshold {
  icon: Icon;
  cfvo: Cfvo;
  color: Color;
  is_strict: boolean;
}

/** Stored CF rule returned by getConditionalFormattingList (no format field — use getDxfForConditionalFormatting to retrieve it). */
export type CfRule =
  | { type: "ColorScale"; thresholds: ColorScaleThreshold[] }
  | { type: "CellIs"; operator: ValueOperator; formula: string; formula2: string | null; stop_if_true: boolean }
  | { type: "Formula"; formula: string; stop_if_true: boolean }
  | { type: "Text"; operator: TextOperator; value: string; stop_if_true: boolean }
  | { type: "TimePeriod"; time_period: PeriodType; date1: string | null; date2: string | null; stop_if_true: boolean }
  | { type: "DuplicateValues"; stop_if_true: boolean }
  | { type: "UniqueValues"; stop_if_true: boolean }
  | { type: "Blanks"; stop_if_true: boolean }
  | { type: "NotBlanks"; stop_if_true: boolean }
  | { type: "Errors"; stop_if_true: boolean }
  | { type: "NoErrors"; stop_if_true: boolean }
  | { type: "AboveAverage"; stop_if_true: boolean }
  | { type: "BelowAverage"; stop_if_true: boolean }
  | { type: "Top10"; rank: number; percent: boolean; stop_if_true: boolean }
  | { type: "Bottom10"; rank: number; percent: boolean; stop_if_true: boolean }
  | { type: "DataBar"; min: Cfvo | null; max: Cfvo | null; positive_color: Color; negative_color: Color; is_gradient: boolean; show_value: boolean }
  | { type: "IconSet"; thresholds: IconThreshold[]; show_value: boolean }
  | { type: "IconRating"; icon: Icon; color: Color; thresholds: [Cfvo, boolean][]; show_value: boolean };

/** Input CF rule for addConditionalFormatting / updateConditionalFormatting.
 *  Dxf-based variants carry an inline `format` and a `stop_if_true` flag. */
export type CfRuleInput =
  | { type: "ColorScale"; thresholds: ColorScaleThreshold[] }
  | { type: "CellIs"; operator: ValueOperator; formula: string; formula2: string | null; format: Dxf; stop_if_true: boolean }
  | { type: "Formula"; formula: string; format: Dxf; stop_if_true: boolean }
  | { type: "Text"; operator: TextOperator; value: string; format: Dxf; stop_if_true: boolean }
  | { type: "TimePeriod"; time_period: PeriodType; date1: string | null; date2: string | null; format: Dxf; stop_if_true: boolean }
  | { type: "DuplicateValues"; format: Dxf; stop_if_true: boolean }
  | { type: "UniqueValues"; format: Dxf; stop_if_true: boolean }
  | { type: "Blanks"; format: Dxf; stop_if_true: boolean }
  | { type: "NotBlanks"; format: Dxf; stop_if_true: boolean }
  | { type: "Errors"; format: Dxf; stop_if_true: boolean }
  | { type: "NoErrors"; format: Dxf; stop_if_true: boolean }
  | { type: "AboveAverage"; format: Dxf; stop_if_true: boolean }
  | { type: "BelowAverage"; format: Dxf; stop_if_true: boolean }
  | { type: "Top10"; rank: number; percent: boolean; format: Dxf; stop_if_true: boolean }
  | { type: "Bottom10"; rank: number; percent: boolean; format: Dxf; stop_if_true: boolean }
  | { type: "DataBar"; min: Cfvo | null; max: Cfvo | null; positive_color: Color; negative_color: Color; is_gradient: boolean; show_value: boolean }
  | { type: "IconSet"; thresholds: IconThreshold[]; show_value: boolean }
  | { type: "IconRating"; icon: Icon; color: Color; thresholds: [Cfvo, boolean][]; show_value: boolean };

export type FontScheme = "minor" | "major" | "none";

export interface DxfFont {
  strike?: boolean;
  u?: boolean;
  b?: boolean;
  i?: boolean;
  sz?: number;
  color?: Color;
  name?: string;
  family?: number;
  scheme?: FontScheme;
}

export interface DxfFill {
  color?: Color;
}

export interface DxfBorderItem {
  style: BorderStyle;
  color?: Color;
}

export interface DxfBorder {
  diagonal_up?: boolean;
  diagonal_down?: boolean;
  left?: DxfBorderItem;
  right?: DxfBorderItem;
  top?: DxfBorderItem;
  bottom?: DxfBorderItem;
  diagonal?: DxfBorderItem;
}

export interface DxfNumFmt {
  num_fmt_id: number;
  format_code: string;
}

export interface DxfAlignment {
  horizontal?: HorizontalAlignment;
  vertical?: VerticalAlignment;
  wrap_text?: boolean;
}

export interface Dxf {
  font?: DxfFont;
  fill?: DxfFill;
  border?: DxfBorder;
  num_fmt?: DxfNumFmt;
  alignment?: DxfAlignment;
}

export interface ConditionalFormatting {
  range: string;
  cf_rule: CfRule;
  priority: number;
}

/** A CF rule plus its storage `index` in the worksheet's rule list, returned by
 * getConditionalFormattingList. The list is sorted by priority (descending), so
 * `index` — not the array position — must be used to address a rule in
 * getDxfForConditionalFormatting / updateConditionalFormatting /
 * deleteConditionalFormatting / raiseConditionalFormattingPriority /
 * lowerConditionalFormattingPriority. */
export interface ConditionalFormattingView {
  index: number;
  range: string;
  cf_rule: CfRule;
  priority: number;
}

/** A condition of a custom filter.
 *  * With a number or a date: it looks at the value of the cells that are
 *    numbers. It does not depend on the locale or on the number format.
 *    A date is its serial number: the conditions with a date filter like the
 *    ones with a number, they only differ in how the value is shown.
 *  * With a text: it looks at the formatted text of the cell, ignoring the
 *    case. `*` and `?` are wildcards and an empty text stands for the blanks. */
export type FilterCondition =
  | { type: "NumberEquals"; value: number }
  | { type: "NumberNotEquals"; value: number }
  | { type: "NumberGreaterThan"; value: number }
  | { type: "NumberGreaterThanOrEqual"; value: number }
  | { type: "NumberLessThan"; value: number }
  | { type: "NumberLessThanOrEqual"; value: number }
  | { type: "DateEquals"; value: number }
  | { type: "DateNotEquals"; value: number }
  | { type: "DateGreaterThan"; value: number }
  | { type: "DateGreaterThanOrEqual"; value: number }
  | { type: "DateLessThan"; value: number }
  | { type: "DateLessThanOrEqual"; value: number }
  | { type: "TextEquals"; value: string }
  | { type: "TextNotEquals"; value: string };

/** What the user typed as the value of a condition: a number or a date, whose
 *  value is its serial number. See parseAutoFilterNumber. */
export type FilterNumber =
  | { type: "Number"; value: number }
  | { type: "Date"; value: number };

/** The filter of a column of an autofilter:
 *  * `Values`: the formatted text of the cell is one of `values` (or the cell is blank and `blanks` is true)
 *  * `Custom`: the cell satisfies all the conditions (`and` is true) or at least one of them */
export type Filter =
  | { type: "Values"; values: string[]; blanks: boolean }
  | { type: "Custom"; and: boolean; conditions: FilterCondition[] };

export interface FilterColumn {
  /** 0-based offset of the column from the left of the autofilter range */
  column: number;
  filter: Filter;
}

export interface SortCondition {
  /** 0-based offset of the column from the left of the autofilter range */
  column: number;
  descending: boolean;
}

/** One of the different values in a column of an autofilter. See getAutoFilterColumnValues. */
export interface FilterValue {
  /** The formatted text of the cells. Blank cells are the empty string */
  value: string;
  /** All the rows with this value are hidden, and not by the filter of the
   *  column: other filters hide them or they were hidden by hand */
  hidden: boolean;
}

/** The autofilter of a sheet. The filters are not live: setAutoFilter applies
 *  them and applyAutoFilter applies them again after the cells change. */
export interface AutoFilter {
  /** The range including the header row, like "B4:L28" */
  range: string;
  sort?: SortCondition | null;
  /** At most one per column. A row is visible if it satisfies the filters of all the columns */
  columns: FilterColumn[];
}

export type IconSetType =
  | "Arrows3"
  | "ArrowsGray3"
  | "Arrows4"
  | "ArrowsGray4"
  | "Arrows5"
  | "ArrowsGray5"
  | "Triangles3"
  | "TrafficLights3"
  | "TrafficLights3Rimmed"
  | "TrafficLights4"
  | "Signs3"
  | "RedToBlack4"
  | "Symbols3Circled"
  | "Symbols3Uncircled"
  | "Flags3";

export interface CfIcon {
  icon: Icon;
  color: Color;
  show_value: boolean;
}

export interface CfDataBar {
  positive_color: Color;
  negative_color: Color;
  is_gradient: boolean;
  value: number;
  axis_position: number;
  show_value: boolean;
}

export interface CfRating {
  icon: Icon;
  count: number;
  max: number;
  color: Color;
  show_value: boolean;
}

/**
 * What conditional formatting does to a cell, apart from its own style, see
 * `Model.getCellConditionalFormat`. `dxfs` are the formats of the matched
 * rules in the order they are applied, from the lowest priority to the
 * highest: where two set the same property, the later one wins. `fill` is the
 * colour given by a colour scale.
 */
export interface CellConditionalFormat {
  row: number;
  column: number;
  dxfs: Dxf[];
  fill?: Color;
  data_bar?: CfDataBar;
  icon?: CfIcon;
  rating?: CfRating;
}

export interface ExtendedCellStyle {
  style: CellStyle;
  icon: CfIcon | null;
  data_bar: CfDataBar | null;
  rating: CfRating | null;
}

export interface FocusOnOpen {
  sheet: number;
  row: number;
  column: number;
}

/**
 * How the date serial numbers of a workbook map to calendar days.
 * - "IronCalc": serial 0 is 1899-12-30, negative serials are earlier dates (the default)
 * - "Excel1900": Excel's default, serial 1 is 1900-01-01 and 60 is its 29 February 1900
 * - "Excel1904": serial 0 is 1904-01-01
 */
export type DateSystem = "IronCalc" | "Excel1900" | "Excel1904";

export interface SelectedView {
  sheet: number;
  row: number;
  column: number;
  range: [number, number, number, number];
  top_row: number;
  left_column: number;
}

// type ClipboardData = {
//   [row: number]: {
//       [column: number]: ClipboardCell;
//   };
// };

// type ClipboardData = Record<string, Record <string, ClipboardCell>>;
type ClipboardData = Map<number, Map <number, ClipboardCell>>;

export interface ClipboardCell {
  text: string;
  style: CellStyle;
  /** The link attached to the cell, when present */
  link?: Link | null;
  /** The name of the named style the cell is based on */
  named_style?: string;
}

export interface Clipboard {
  csv: string;
  data: ClipboardData;
  range: [number, number, number, number];
}

export interface DefinedName {
  name: string;
  scope?: number;
  formula: string;
  /** Hidden names work like regular ones but are not shown in the UI */
  hidden: boolean;
  /** Free text of at most 255 characters, empty when there is no comment */
  comment: string;
}

/**
 * A defined name to create or to replace an existing one with. Only `name`
 * and `formula` are required: the name is global, visible and without a
 * comment unless said otherwise.
 */
export interface DefinedNameInput {
  name: string;
  formula: string;
  /** Index of the sheet the name is local to; omit or null for a global name */
  scope?: number | null;
  /** Hidden names work like regular ones but are not shown in the UI */
  hidden?: boolean;
  /** Free text of at most 255 characters */
  comment?: string;
}

/** A parameter of a named function */
export interface NamedFunctionParameter {
  name: string;
  /** Free text of at most 255 characters, empty when there is no description */
  description: string;
  /** An optional parameter may be omitted when calling the function */
  optional: boolean;
}

/**
 * A named function: `name(parameters) = formula`. The formula is the body,
 * without a leading `=`, in the active language.
 */
export interface NamedFunction {
  name: string;
  /** Index of the sheet the function is local to, absent for a workbook function */
  scope?: number;
  /** Hidden functions work like regular ones but are not shown in the UI */
  hidden: boolean;
  /** Free text of at most 255 characters, empty when there is no description */
  description: string;
  parameters: NamedFunctionParameter[];
  formula: string;
}

/** A parameter of a named function to create or update. Only `name` is required. */
export interface NamedFunctionParameterInput {
  name: string;
  /** Free text of at most 255 characters */
  description?: string;
  /** An optional parameter may be omitted when calling the function */
  optional?: boolean;
}

/**
 * A named function to create or to replace an existing one with. Only `name`
 * and `formula` (the body) are required: the function is a workbook one,
 * visible, without parameters or description unless said otherwise.
 */
export interface NamedFunctionInput {
  name: string;
  formula: string;
  /** Index of the sheet the function is local to; omit or null for a workbook function */
  scope?: number | null;
  /** Hidden functions work like regular ones but are not shown in the UI */
  hidden?: boolean;
  /** Free text of at most 255 characters */
  description?: string;
  parameters?: NamedFunctionParameterInput[];
}

/**
 * The problems found in a named function being edited, to show next to each
 * field. The function can be saved when there are no errors; warnings are
 * informative.
 */
export interface NamedFunctionCheck {
  /** The error in the name, absent when the name is fine */
  name?: string | null;
  /** The error in each parameter, in the order they were given */
  parameters: (string | null)[];
  /** The errors in the formula */
  formula: string[];
  /** Warnings about the formula, like a parameter that is not used */
  warnings: string[];
}

/**
 * A cell hyperlink. The link is cell metadata: the text displayed in the cell
 * is the cell content, not part of the link.
 * External links point to a resource outside the workbook (an URL, a mailto:
 * URI or a file). Internal links point to a location in this workbook: a cell
 * reference like "Sheet1!A30" or a defined name.
 */
export type Link =
  | { type: "External"; target: string; tooltip?: string | null }
  | { type: "Internal"; location: string; tooltip?: string | null };

/** A link together with the cell (row, column) it is attached to. A dynamic
 * link is created by a formula like HYPERLINK: it cannot be edited or deleted,
 * only the formula can change it. */
export type CellLink = { row: number; column: number; dynamic: boolean } & Link;

export interface FmtSettings {
  currency: string;
  currency_format: string;
  short_date: string;
  short_date_example: string;
  long_date: string;
  long_date_example: string;
  number_fmt: string;
  number_example: string;
}

/** The formatting categories a named style includes. */
export interface StyleIncludes {
  number_format: boolean;
  font: boolean;
  fill: boolean;
  border: boolean;
  alignment: boolean;
  protection: boolean;
}

/** A named cell style (e.g. "Normal", "Heading 1", or a custom style). */
export interface NamedStyle {
  /** The style name. */
  name: string;
  /** The full style definition. */
  style: CellStyle;
}

/** A builtin workbook color theme returned by `getThemeList`. */
export interface IronCalcTheme {
  /** Display name, e.g. "Office", "Retrospect". */
  name: string;
  /** Dark 1 (text/background). */
  dk1: string;
  /** Light 1 (text/background). */
  lt1: string;
  /** Dark 2 (text/background). */
  dk2: string;
  /** Light 2 (text/background). */
  lt2: string;
  accent1: string;
  accent2: string;
  accent3: string;
  accent4: string;
  accent5: string;
  accent6: string;
  /** Hyperlink color. */
  hlink: string;
  /** Followed-hyperlink color. */
  fol_hlink: string;
}
