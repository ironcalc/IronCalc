// Writes a range of cells as the HTML table we put in the clipboard, so that
// other spreadsheets (and IronCalc itself, see `parseHtmlTable.ts`) can paste
// it with its formatting.
//
// The formatting of each cell goes in its `style` attribute, in plain CSS as
// far as possible plus the `mso-` properties Excel understands. A cell
// without formatting has no font: like when we paste, a plain cell becomes a
// plain cell of the application it is pasted into.

import type { CellStyle, Color, MergedCell } from "@ironcalc/wasm";

export interface HtmlCell {
  /** The text of the cell as displayed. Line breaks are `\n`. */
  text: string;
  style?: CellStyle;
  /** Target of the hyperlink of the cell */
  link?: string;
}

export interface HtmlTable {
  /** All the cells of the range, row by row */
  rows: HtmlCell[][];
  /** Merged cells, as 0-based offsets from the top left cell of the range */
  merges?: MergedCell[];
  /** Width in pixels of every column of the range */
  columnWidths?: number[];
  /** Height in pixels of every row of the range */
  rowHeights?: number[];
  /** Resolves a color (which can be a theme color) to `#RRGGBB`, or `""` */
  resolveColor: (color: Color) => string;
  /** The font of a cell without formatting: it is not written out */
  defaultFont?: { name: string; sz: number };
}

/** The font of the cells of a new workbook */
export const DEFAULT_FONT = { name: "Inter", sz: 12 };

function escapeHtml(text: string): string {
  return text
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;");
}

// For a value in a single quoted attribute. Double quotes stay as they are:
// that is how Excel writes its own attributes.
function escapeAttribute(text: string): string {
  return escapeHtml(text).replace(/'/g, "&#39;");
}

// A CSS string the way Excel writes its number formats: punctuation is
// escaped with a backslash (`\#\,\#\#0`) and quotes with their code point
// (`\0022`), so the result never contains a quote.
function cssString(text: string): string {
  let result = "";
  for (let i = 0; i < text.length; i += 1) {
    const ch = text[i];
    if (ch === '"' || ch === "'") {
      result += ch === '"' ? "\\0022" : "\\0027";
      // A code point ends at the first character that is not a hex digit;
      // if the next one could be taken for part of it, a space ends it
      if (/^[0-9a-fA-F\s]/.test(text.slice(i + 1))) {
        result += " ";
      }
    } else if (/[\x21-\x2f\x3a-\x40\x5b-\x5e\x60\x7b-\x7e]/.test(ch)) {
      // ASCII punctuation, except the underscore
      result += `\\${ch}`;
    } else {
      result += ch;
    }
  }
  return `"${result}"`;
}

function points(pixels: number): string {
  return `${Math.round(pixels * 0.75 * 100) / 100}pt`;
}

// CSS for each border style: [width, standard CSS line, Excel only line].
// The widths are the ones Excel uses.
const BORDER_LINES: Record<string, [string, string, string?]> = {
  thin: [".5pt", "solid"],
  medium: ["1.0pt", "solid"],
  thick: ["1.5pt", "solid"],
  double: ["2.0pt", "double"],
  dotted: [".5pt", "dotted"],
  mediumdashed: ["1.0pt", "dashed"],
  mediumdashdot: ["1.0pt", "dashed", "dash-dot"],
  mediumdashdotdot: ["1.0pt", "dashed", "dash-dot-dot"],
  slantdashdot: ["1.0pt", "dashed", "dash-dot-slanted"],
};

const HORIZONTAL_ALIGNMENTS: Record<string, string[]> = {
  left: ["left"],
  center: ["center"],
  right: ["right"],
  justify: ["justify"],
  fill: ["fill"],
  // a value CSS knows first, then the one only Excel knows
  distributed: ["justify", "distributed"],
  centerContinuous: ["center", "center-across"],
  centercontinuous: ["center", "center-across"],
};

const VERTICAL_ALIGNMENTS: Record<string, string> = {
  top: "top",
  center: "middle",
  bottom: "bottom",
  justify: "justify",
  distributed: "distributed",
};

function cellCss(style: CellStyle, table: HtmlTable): string {
  const defaultFont = table.defaultFont ?? DEFAULT_FONT;
  const css: string[] = [];
  const color = (c: Color | undefined) =>
    c === undefined ? "" : table.resolveColor(c);

  const { font, fill, border, alignment } = style;
  if (font.b) {
    css.push("font-weight:700");
  }
  if (font.i) {
    css.push("font-style:italic");
  }
  const decorations = [
    font.u ? "underline" : "",
    font.strike ? "line-through" : "",
  ].filter((d) => d !== "");
  if (decorations.length > 0) {
    css.push(`text-decoration:${decorations.join(" ")}`);
  }
  if (font.sz && font.sz !== defaultFont.sz) {
    css.push(`font-size:${font.sz}pt`);
  }
  if (font.name && font.name !== defaultFont.name) {
    css.push(`font-family:"${font.name.replace(/["'\\;]/g, "")}"`);
  }
  const fontColor = color(font.color);
  if (fontColor) {
    css.push(`color:${fontColor}`);
  }
  const fillColor = color(fill.color);
  if (fillColor) {
    css.push(`background:${fillColor}`);
  }

  for (const side of ["top", "right", "bottom", "left"] as const) {
    const item = border[side];
    const line = item ? BORDER_LINES[item.style] : undefined;
    if (!item || !line) {
      continue;
    }
    const [width, standard, excel] = line;
    const borderColor = color(item.color) || "#000000";
    css.push(`border-${side}:${width} ${standard} ${borderColor}`);
    if (excel) {
      // Applications that do not know this line style ignore the
      // declaration and keep the previous one
      css.push(`border-${side}:${width} ${excel} ${borderColor}`);
    }
  }

  for (const value of HORIZONTAL_ALIGNMENTS[alignment?.horizontal ?? ""] ??
    []) {
    css.push(`text-align:${value}`);
  }
  // Always written: the default of a table cell in HTML is the middle
  css.push(
    `vertical-align:${VERTICAL_ALIGNMENTS[alignment?.vertical ?? "bottom"] ?? "bottom"}`,
  );
  // Always written: text in HTML wraps unless told otherwise
  css.push(`white-space:${alignment?.wrap_text ? "normal" : "nowrap"}`);

  if (style.num_fmt && style.num_fmt.toLowerCase() !== "general") {
    css.push(`mso-number-format:${cssString(style.num_fmt)}`);
  }
  return css.join(";");
}

function cellContent(cell: HtmlCell): string {
  const text = escapeHtml(cell.text)
    // HTML collapses runs of spaces
    .replace(/ {2}/g, " &nbsp;")
    .replace(/\r\n?|\n/g, "<br>");
  if (cell.link && text !== "") {
    return `<a href='${escapeAttribute(cell.link)}'>${text}</a>`;
  }
  return text;
}

/** Writes the cells as an HTML table for the clipboard */
export function tableToHtml(table: HtmlTable): string {
  const height = table.rows.length;
  const width = table.rows.reduce((max, row) => Math.max(max, row.length), 0);

  // Cells covered by a merged cell are not written, its top left cell
  // spans them
  const spans = new Map<string, MergedCell>();
  const covered = new Set<string>();
  for (const merge of table.merges ?? []) {
    spans.set(`${merge.row},${merge.column}`, merge);
    for (let r = merge.row; r < merge.row + merge.height; r += 1) {
      for (let c = merge.column; c < merge.column + merge.width; c += 1) {
        if (r !== merge.row || c !== merge.column) {
          covered.add(`${r},${c}`);
        }
      }
    }
  }

  const html: string[] = [
    // Without this rule Excel splits a cell with line breaks in several rows
    "<style><!--br {mso-data-placement:same-cell;}--></style>",
    "<table style='border-collapse:collapse'>",
  ];
  if (table.columnWidths && table.columnWidths.length >= width) {
    html.push("<colgroup>");
    for (let c = 0; c < width; c += 1) {
      const pixels = Math.round(table.columnWidths[c]);
      html.push(`<col width='${pixels}' style='width:${points(pixels)}'>`);
    }
    html.push("</colgroup>");
  }
  for (let r = 0; r < height; r += 1) {
    const rowHeight = table.rowHeights?.[r];
    if (rowHeight !== undefined) {
      const pixels = Math.round(rowHeight);
      html.push(`<tr height='${pixels}' style='height:${points(pixels)}'>`);
    } else {
      html.push("<tr>");
    }
    for (let c = 0; c < width; c += 1) {
      if (covered.has(`${r},${c}`)) {
        continue;
      }
      const cell = table.rows[r][c] ?? { text: "" };
      let attributes = "";
      const span = spans.get(`${r},${c}`);
      if (span && span.width > 1) {
        attributes += ` colspan='${span.width}'`;
      }
      if (span && span.height > 1) {
        attributes += ` rowspan='${span.height}'`;
      }
      if (cell.style) {
        attributes += ` style='${escapeAttribute(cellCss(cell.style, table))}'`;
      }
      html.push(`<td${attributes}>${cellContent(cell)}</td>`);
    }
    html.push("</tr>");
  }
  html.push("</table>");
  return html.join("");
}
