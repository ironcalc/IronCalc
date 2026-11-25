// Turns the `text/html` flavour of the clipboard, as written by a spreadsheet
// application, into a neutral description of the copied cells.
//
// The HTML is parsed with `DOMParser`, which produces an inert document:
// nothing in it is rendered, loaded or executed. Styles are resolved by
// hand (see `css.ts`) in this order, later ones winning:
//
//   1. presentational attributes of the cell (`bgcolor`, `valign`, `align`)
//   2. the rules of the classes of the cell (`.xl65 {...}`), which is where
//      Excel puts almost everything
//   3. the `style` attribute of the cell, which is what Google Sheets uses
//
// The rule for the `td` element and the style of the `<table>` are the
// defaults of the *source* application (Excel's "Aptos Narrow 12pt"). They
// are not applied: a plain cell must become a plain IronCalc cell. They are
// only used to recognise a font or a color that is spelled out but is just
// the default.

import {
  type CssLength,
  type Declarations,
  lengthToPoints,
  mergeDeclarations,
  parseColor,
  parseDeclarations,
  parseLength,
  parseStyleSheet,
  setDeclaration,
  splitComponents,
  splitList,
  stripQuotes,
} from "./css";
import { parseMsoNumberFormat } from "./numberFormat";

export type PasteSource = "excel" | "google-sheets" | "libreoffice" | "unknown";

/** The border styles of the engine */
export type PastedBorderStyle =
  | "thin"
  | "medium"
  | "thick"
  | "double"
  | "dotted"
  | "slantdashdot"
  | "mediumdashed"
  | "mediumdashdotdot"
  | "mediumdashdot";

export interface PastedBorderItem {
  style: PastedBorderStyle;
  /** `#RRGGBB` */
  color?: string;
}

export type PastedHorizontalAlignment =
  | "left"
  | "center"
  | "right"
  | "centerContinuous"
  | "distributed"
  | "fill"
  | "justify";

export type PastedVerticalAlignment =
  | "top"
  | "center"
  | "distributed"
  | "justify";

/**
 * The formatting of a cell as far as it differs from a default cell. Every
 * member is optional and only present when it is not the default.
 */
export interface PastedStyle {
  font?: {
    b?: true;
    i?: true;
    u?: true;
    strike?: true;
    /** Size in points */
    sz?: number;
    /** `#RRGGBB` */
    color?: string;
    name?: string;
  };
  fill?: {
    /** `#RRGGBB` */
    color: string;
  };
  border?: {
    top?: PastedBorderItem;
    right?: PastedBorderItem;
    bottom?: PastedBorderItem;
    left?: PastedBorderItem;
  };
  alignment?: {
    horizontal?: PastedHorizontalAlignment;
    vertical?: PastedVerticalAlignment;
    wrap_text?: true;
  };
  num_fmt?: string;
}

export interface PastedCell {
  /** 0-based offset from the top left cell of the pasted area */
  row: number;
  column: number;
  /**
   * The text of the cell as displayed in the source application ("10%",
   * "(123)"). Line breaks within the cell are `\n`.
   */
  text: string;
  style?: PastedStyle;
  /** Target of the hyperlink of the cell (http, https or mailto only) */
  link?: string;
}

export interface PastedMerge {
  row: number;
  column: number;
  width: number;
  height: number;
}

export interface PastedSize {
  /** 0-based index of the row or column in the pasted area */
  index: number;
  /** Size in pixels */
  size: number;
  /**
   * `true` if the source marks the size as chosen by the user. `false`
   * means "automatic" or "unknown": only desktop Excel tells them apart.
   */
  userSet: boolean;
}

export interface PastedTable {
  source: PasteSource;
  /** Number of columns of the pasted area */
  width: number;
  /** Number of rows of the pasted area */
  height: number;
  /** The cells that have text, a style or a link, in row-major order */
  cells: PastedCell[];
  merges: PastedMerge[];
  columnWidths: PastedSize[];
  rowHeights: PastedSize[];
}

function detectSource(html: string, doc: Document): PasteSource {
  if (
    doc.querySelector("google-sheets-html-origin, [data-sheets-root]") !== null
  ) {
    return "google-sheets";
  }
  const generator =
    doc.querySelector('meta[name="generator" i]')?.getAttribute("content") ??
    "";
  const progId =
    doc.querySelector('meta[name="progid" i]')?.getAttribute("content") ?? "";
  if (
    /excel/i.test(generator) ||
    /excel/i.test(progId) ||
    html.includes("urn:schemas-microsoft-com:office:excel")
  ) {
    return "excel";
  }
  if (/libreoffice|openoffice/i.test(generator)) {
    return "libreoffice";
  }
  return "unknown";
}

interface StyleSheet {
  /** Declarations of the rules for the `td` (and `th`) element */
  cell: Declarations;
  /** Declarations by class name */
  classes: Map<string, Declarations>;
}

function readStyleSheet(doc: Document): StyleSheet {
  const cell: Declarations = new Map();
  const classes = new Map<string, Declarations>();
  for (const style of doc.querySelectorAll("style")) {
    for (const rule of parseStyleSheet(style.textContent ?? "")) {
      const selector = rule.selector.toLowerCase();
      if (selector === "td" || selector === "th") {
        mergeDeclarations(cell, rule.declarations);
        continue;
      }
      // `.xl65` or `td.xl65`. Class names are matched case sensitively.
      const match = /^(?:td|th)?\.([\w-]+)$/i.exec(rule.selector);
      if (match) {
        let declarations = classes.get(match[1]);
        if (!declarations) {
          declarations = new Map();
          classes.set(match[1], declarations);
        }
        mergeDeclarations(declarations, rule.declarations);
      }
    }
  }
  return { cell, classes };
}

function firstFontFamily(value: string): string {
  return stripQuotes(splitList(value)[0] ?? "");
}

function fontSizeInPoints(value: string): number | undefined {
  const length = parseLength(value);
  if (!length || length.unit === "") {
    return undefined;
  }
  const points = lengthToPoints(length);
  return points !== undefined && points > 0 ? points : undefined;
}

/** What the source application uses for a cell without formatting */
interface SourceDefaults {
  fontName?: string;
  fontSize?: number;
  color?: string;
}

function readSourceDefaults(
  table: HTMLTableElement,
  styleSheet: StyleSheet,
): SourceDefaults {
  const declarations = parseDeclarations(table.getAttribute("style") ?? "");
  mergeDeclarations(declarations, styleSheet.cell);
  const fontFamily = declarations.get("font-family");
  const fontSize = declarations.get("font-size");
  const color = declarations.get("color");
  return {
    fontName: fontFamily
      ? firstFontFamily(fontFamily).toLowerCase()
      : undefined,
    fontSize: fontSize ? fontSizeInPoints(fontSize) : undefined,
    color: color ? parseColor(color) : undefined,
  };
}

type Side = "top" | "right" | "bottom" | "left";
const SIDES: Side[] = ["top", "right", "bottom", "left"];

interface RawBorder {
  width?: string;
  style?: string;
  color?: string;
}

const BORDER_LINE_STYLES = new Set([
  "none",
  "hidden",
  "solid",
  "double",
  "dotted",
  "dashed",
  "groove",
  "ridge",
  "inset",
  "outset",
  // Excel only
  "hairline",
  "dash-dot",
  "dash-dot-dot",
  "dash-dot-slanted",
]);

const BORDER_WIDTH_KEYWORDS = new Set(["thin", "medium", "thick"]);

// Parses the `border` shorthand: `.5pt solid black`, `none`
function parseBorderShorthand(value: string): RawBorder {
  const border: RawBorder = {};
  for (const component of splitComponents(value)) {
    const lower = component.toLowerCase();
    if (BORDER_LINE_STYLES.has(lower)) {
      border.style = lower;
    } else if (BORDER_WIDTH_KEYWORDS.has(lower) || parseLength(lower)) {
      border.width = lower;
    } else {
      border.color = component;
    }
  }
  return border;
}

// Expands the one to four values of `border-style`, `border-width` and
// `border-color` to [top, right, bottom, left]
function expandFourSides(value: string): string[] {
  const [top, right = top, bottom = top, left = right] = splitComponents(value);
  return [top, right, bottom, left];
}

// Whether a solid line is thin, medium or thick. Excel uses 0.5pt, 1pt and
// 1.5pt; Google Sheets and LibreOffice use 1px, 2px and 3px.
function solidBorderStyle(width: string | undefined): PastedBorderStyle {
  if (width === undefined || width === "thin") {
    return "thin";
  }
  if (width === "medium" || width === "thick") {
    return width;
  }
  const length = parseLength(width) as CssLength | undefined;
  if (!length) {
    return "thin";
  }
  if (length.unit === "px" || length.unit === "") {
    return length.value < 2 ? "thin" : length.value < 3 ? "medium" : "thick";
  }
  const points = lengthToPoints(length) ?? 0;
  return points < 1 ? "thin" : points < 1.5 ? "medium" : "thick";
}

function resolveBorder(raw: RawBorder): PastedBorderItem | undefined {
  let style: PastedBorderStyle;
  switch (raw.style) {
    case undefined:
    case "none":
    case "hidden":
      return undefined;
    case "double":
      style = "double";
      break;
    case "dotted":
    case "hairline":
      style = "dotted";
      break;
    // The engine has no thin dashed lines, these are the closest ones
    case "dashed":
      style = "mediumdashed";
      break;
    case "dash-dot":
      style = "mediumdashdot";
      break;
    case "dash-dot-dot":
      style = "mediumdashdotdot";
      break;
    case "dash-dot-slanted":
      style = "slantdashdot";
      break;
    default:
      style = solidBorderStyle(raw.width);
  }
  const color = raw.color ? parseColor(raw.color) : undefined;
  return color ? { style, color } : { style };
}

const HORIZONTAL_ALIGNMENTS: Record<string, PastedHorizontalAlignment> = {
  left: "left",
  center: "center",
  right: "right",
  justify: "justify",
  distributed: "distributed",
  fill: "fill",
  // Excel's "Center Across Selection"
  "center-across": "centerContinuous",
};

// `bottom` is the default of the engine and is left out
const VERTICAL_ALIGNMENTS: Record<string, PastedVerticalAlignment> = {
  top: "top",
  middle: "center",
  center: "center",
  justify: "justify",
  distributed: "distributed",
};

const WRAPPING_WHITE_SPACE = new Set([
  "normal",
  "pre-wrap",
  "pre-line",
  "break-spaces",
]);

function resolveStyle(
  declarations: Declarations,
  defaults: SourceDefaults,
): PastedStyle | undefined {
  const font: NonNullable<PastedStyle["font"]> = {};
  const alignment: NonNullable<PastedStyle["alignment"]> = {};
  const borders: Record<Side, RawBorder> = {
    top: {},
    right: {},
    bottom: {},
    left: {},
  };
  let fillColor: string | undefined;
  let numFmt: string | undefined;

  for (const [property, value] of declarations) {
    const lower = value.toLowerCase();
    switch (property) {
      case "font-weight": {
        const weight = Number.parseInt(lower, 10);
        if (lower === "bold" || lower === "bolder" || weight >= 600) {
          font.b = true;
        } else {
          delete font.b;
        }
        break;
      }
      case "font-style":
        if (lower === "italic" || lower === "oblique") {
          font.i = true;
        } else {
          delete font.i;
        }
        break;
      case "text-decoration":
      case "text-decoration-line":
        delete font.u;
        delete font.strike;
        if (lower.includes("underline")) {
          font.u = true;
        }
        if (lower.includes("line-through")) {
          font.strike = true;
        }
        break;
      case "font-size": {
        const size = fontSizeInPoints(lower);
        delete font.sz;
        if (size !== undefined && size !== defaults.fontSize) {
          // The engine stores integer sizes
          font.sz = Math.max(1, Math.round(size));
        }
        break;
      }
      case "font-family": {
        const name = firstFontFamily(value);
        delete font.name;
        if (name && name.toLowerCase() !== defaults.fontName) {
          font.name = name;
        }
        break;
      }
      case "color": {
        // `windowtext` is the automatic color
        const color = lower === "windowtext" ? undefined : parseColor(value);
        delete font.color;
        if (color && color !== defaults.color) {
          font.color = color;
        }
        break;
      }
      case "background":
      case "background-color":
        fillColor = undefined;
        for (const component of splitComponents(value)) {
          const color = parseColor(component);
          if (color) {
            fillColor = color;
            break;
          }
        }
        break;
      case "text-align":
        delete alignment.horizontal;
        if (HORIZONTAL_ALIGNMENTS[lower]) {
          alignment.horizontal = HORIZONTAL_ALIGNMENTS[lower];
        }
        break;
      case "vertical-align":
        delete alignment.vertical;
        if (VERTICAL_ALIGNMENTS[lower]) {
          alignment.vertical = VERTICAL_ALIGNMENTS[lower];
        }
        break;
      case "white-space":
        if (WRAPPING_WHITE_SPACE.has(lower)) {
          alignment.wrap_text = true;
        } else {
          delete alignment.wrap_text;
        }
        break;
      case "mso-number-format":
        numFmt = parseMsoNumberFormat(value);
        break;
      case "border": {
        const border = parseBorderShorthand(value);
        for (const side of SIDES) {
          borders[side] = { ...border };
        }
        break;
      }
      case "border-top":
      case "border-right":
      case "border-bottom":
      case "border-left":
        borders[property.slice(7) as Side] = parseBorderShorthand(value);
        break;
      case "border-style":
      case "border-width":
      case "border-color": {
        const key = property.slice(7) as keyof RawBorder;
        const values = expandFourSides(value);
        SIDES.forEach((side, index) => {
          borders[side][key] = values[index];
        });
        break;
      }
      default: {
        const match =
          /^border-(top|right|bottom|left)-(style|width|color)$/.exec(property);
        if (match) {
          borders[match[1] as Side][match[2] as keyof RawBorder] = value;
        }
      }
    }
  }

  const style: PastedStyle = {};
  if (Object.keys(font).length > 0) {
    style.font = font;
  }
  if (fillColor) {
    style.fill = { color: fillColor };
  }
  const border: NonNullable<PastedStyle["border"]> = {};
  for (const side of SIDES) {
    const item = resolveBorder(borders[side]);
    if (item) {
      border[side] = item;
    }
  }
  if (Object.keys(border).length > 0) {
    style.border = border;
  }
  if (Object.keys(alignment).length > 0) {
    style.alignment = alignment;
  }
  if (numFmt) {
    style.num_fmt = numFmt;
  }
  return Object.keys(style).length > 0 ? style : undefined;
}

// The declarations that apply to a cell, lowest priority first
function cellDeclarations(
  cell: HTMLTableCellElement,
  styleSheet: StyleSheet,
  source: PasteSource,
): { all: Declarations; inline: Declarations } {
  const all: Declarations = new Map();
  const bgcolor = cell.getAttribute("bgcolor");
  if (bgcolor) {
    setDeclaration(all, "background-color", bgcolor);
  }
  const valign = cell.getAttribute("valign");
  if (valign) {
    setDeclaration(all, "vertical-align", valign);
  }
  // Excel and LibreOffice write `align` for the alignment a value gets
  // from its type (numbers to the right), which is not formatting. An
  // alignment chosen by the user is also in the CSS.
  const align = cell.getAttribute("align");
  if (align && source !== "excel" && source !== "libreoffice") {
    setDeclaration(all, "text-align", align);
  }
  for (const className of cell.classList) {
    const declarations = styleSheet.classes.get(className);
    if (declarations) {
      mergeDeclarations(all, declarations);
    }
  }
  const inline = parseDeclarations(cell.getAttribute("style") ?? "");
  mergeDeclarations(all, inline);
  return { all, inline };
}

// The text of a cell, with the white space rules of HTML: runs of white
// space collapse to one space and only `<br>` breaks the line.
function cellText(cell: Element): string {
  let text = "";
  const visit = (node: Node) => {
    if (node.nodeType === 3) {
      text += (node.nodeValue ?? "").replace(/[ \t\r\n\f]+/g, " ");
    } else if (node.nodeType === 1) {
      if ((node as Element).tagName === "BR") {
        text += "\n";
      } else {
        node.childNodes.forEach(visit);
      }
    }
  };
  cell.childNodes.forEach(visit);
  return (
    text
      // Non breaking spaces stand for the spaces HTML would collapse. A
      // styled empty cell contains a single one.
      .replace(/ /g, " ")
      .replace(/ *\n */g, "\n")
      .trim()
  );
}

const SAFE_LINK = /^(https?:|mailto:)/i;

function cellLink(cell: Element): string | undefined {
  const href = cell.querySelector("a[href]")?.getAttribute("href")?.trim();
  return href && SAFE_LINK.test(href) ? href : undefined;
}

function spanAttribute(element: Element, name: string): number {
  const value = Number.parseInt(element.getAttribute(name) ?? "", 10);
  return Number.isFinite(value) && value > 1 ? value : 1;
}

// A size in pixels from the `width`/`height` attribute or, failing that,
// from the CSS property of the same name
function sizeInPixels(
  element: Element,
  name: "width" | "height",
  inline: Declarations,
): number | undefined {
  const attribute = element.getAttribute(name);
  if (attribute && /^\d+(\.\d+)?$/.test(attribute.trim())) {
    return Number.parseFloat(attribute);
  }
  const length = parseLength(inline.get(name) ?? "");
  const points = length ? lengthToPoints(length) : undefined;
  return points !== undefined ? Math.round(points / 0.75) : undefined;
}

function readColumnWidths(table: HTMLTableElement): PastedSize[] {
  const widths: PastedSize[] = [];
  let index = 0;
  for (const group of table.querySelectorAll("colgroup")) {
    if (group.parentElement !== table) {
      continue;
    }
    // LibreOffice writes one `<colgroup width>` per column, without `<col>`
    const columns = group.querySelectorAll("col");
    for (const column of columns.length > 0 ? columns : [group]) {
      const inline = parseDeclarations(column.getAttribute("style") ?? "");
      const size = sizeInPixels(column, "width", inline);
      const userSet =
        inline.get("mso-width-source")?.toLowerCase() === "userset";
      const span = spanAttribute(column, "span");
      for (let i = 0; i < span; i += 1) {
        if (size !== undefined && size > 0) {
          widths.push({ index, size, userSet });
        }
        index += 1;
      }
    }
  }
  return widths;
}

/**
 * Parses the HTML a spreadsheet put on the clipboard. Returns `null` if it
 * does not contain a table.
 */
export function parseHtmlTable(html: string): PastedTable | null {
  const doc = new DOMParser().parseFromString(html, "text/html");
  const table = doc.querySelector("table");
  if (!table) {
    return null;
  }
  const source = detectSource(html, doc);
  const styleSheet = readStyleSheet(doc);
  const defaults = readSourceDefaults(table, styleSheet);

  const cells: PastedCell[] = [];
  const merges: PastedMerge[] = [];
  const rowHeights: PastedSize[] = [];
  // Cells taken by a cell that spans rows, by row index
  const occupied = new Map<number, Set<number>>();
  let width = 0;
  let height = 0;

  const rows = Array.from(table.rows);
  rows.forEach((tr, row) => {
    const rowInline = parseDeclarations(tr.getAttribute("style") ?? "");
    const rowHeight = sizeInPixels(tr, "height", rowInline);
    if (rowHeight !== undefined && rowHeight > 0) {
      rowHeights.push({
        index: row,
        size: rowHeight,
        userSet:
          rowInline.get("mso-height-source")?.toLowerCase() === "userset",
      });
    }

    const taken = occupied.get(row);
    let column = 0;
    for (const td of Array.from(tr.cells)) {
      while (taken?.has(column)) {
        column += 1;
      }
      const { all, inline } = cellDeclarations(td, styleSheet, source);
      const style = resolveStyle(all, defaults);
      const text = cellText(td);
      const link = cellLink(td);
      if (text !== "" || style || link) {
        const cell: PastedCell = { row, column, text };
        if (style) {
          cell.style = style;
        }
        if (link) {
          cell.link = link;
        }
        cells.push(cell);
      }

      const colSpan = spanAttribute(td, "colspan");
      const rowSpan = Math.min(spanAttribute(td, "rowspan"), rows.length - row);
      // Desktop Excel uses a `colspan` marked `mso-ignore:colspan` for a
      // text that overflows into the next (empty) cells: it is not a merge.
      const isOverflow =
        colSpan > 1 &&
        rowSpan === 1 &&
        (inline.get("mso-ignore") ?? "").toLowerCase().includes("colspan");
      if (isOverflow) {
        // We do not know the style of the cells below the overflowing
        // text. We keep the fill, the one thing that shows in an empty
        // cell, so that a row with a background has no holes.
        if (style?.fill) {
          for (let i = 1; i < colSpan; i += 1) {
            cells.push({
              row,
              column: column + i,
              text: "",
              style: { fill: style.fill },
            });
          }
        }
      } else if (colSpan > 1 || rowSpan > 1) {
        merges.push({ row, column, width: colSpan, height: rowSpan });
        for (let r = row + 1; r < row + rowSpan; r += 1) {
          let set = occupied.get(r);
          if (!set) {
            set = new Set();
            occupied.set(r, set);
          }
          for (let c = column; c < column + colSpan; c += 1) {
            set.add(c);
          }
        }
      }
      column += colSpan;
    }
    // A row can end with cells taken by a merge that started above
    for (const c of taken ?? []) {
      column = Math.max(column, c + 1);
    }
    width = Math.max(width, column);
    height = row + 1;
  });

  return {
    source,
    width,
    height,
    cells,
    merges,
    columnWidths: readColumnWidths(table).filter((c) => c.index < width),
    rowHeights,
  };
}
