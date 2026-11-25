// @vitest-environment jsdom

// Copying out of IronCalc as HTML. Most tests go all the way round: what we
// write must be what we read.

import { readFileSync } from "node:fs";
import { BorderStyle, type CellStyle, initSync, Model } from "@ironcalc/wasm";
import { beforeAll, expect, test } from "vitest";
import { clipboardToHtml } from "../../src/components/richClipboard/copyHtml";
import { externalClipboardFromHtml } from "../../src/components/richClipboard/externalClipboard";
import { parseHtmlTable } from "../../src/components/richClipboard/parseHtmlTable";
import { tableToHtml } from "../../src/components/richClipboard/toHtml";

beforeAll(() => {
  initSync({
    module: readFileSync("node_modules/@ironcalc/wasm/wasm_bg.wasm"),
  });
});

function plainStyle(): CellStyle {
  return {
    read_only: false,
    quote_prefix: false,
    fill: {},
    font: {
      u: false,
      b: false,
      i: false,
      strike: false,
      sz: 12,
      name: "Inter",
      family: 2,
      scheme: "minor",
    },
    border: {},
    num_fmt: "general",
  };
}

// Theme colors come as [index, tint]
const resolveColor = (color: unknown) =>
  typeof color === "string" ? color : color ? "#123456" : "";

test("a plain cell has no formatting", () => {
  const html = tableToHtml({
    rows: [[{ text: "1", style: plainStyle() }, { text: "" }]],
    resolveColor,
  });
  expect(html).toBe(
    "<style><!--br {mso-data-placement:same-cell;}--></style>" +
      "<table style='border-collapse:collapse'><tr>" +
      "<td style='vertical-align:bottom;white-space:nowrap'>1</td><td></td>" +
      "</tr></table>",
  );
  expect(parseHtmlTable(html)).toMatchObject({
    width: 2,
    height: 1,
    cells: [{ row: 0, column: 0, text: "1" }],
  });
});

test("text is escaped", () => {
  const html = tableToHtml({
    rows: [
      [
        { text: "a < b & c > d" },
        { text: "two\nlines" },
        { text: "wide   gap" },
        { text: 'It\'s "quoted"', link: "https://example.com/?a='1'&b=2" },
      ],
    ],
    resolveColor,
  });
  expect(html).toContain("<td>a &lt; b &amp; c &gt; d</td>");
  expect(html).toContain("<td>two<br>lines</td>");
  expect(html).toContain(
    "<a href='https://example.com/?a=&#39;1&#39;&amp;b=2'>",
  );
  expect(parseHtmlTable(html)?.cells).toEqual([
    { row: 0, column: 0, text: "a < b & c > d" },
    { row: 0, column: 1, text: "two\nlines" },
    { row: 0, column: 2, text: "wide   gap" },
    {
      row: 0,
      column: 3,
      text: 'It\'s "quoted"',
      link: "https://example.com/?a='1'&b=2",
    },
  ]);
});

test("formatting goes round", () => {
  const style = plainStyle();
  style.font = {
    ...style.font,
    b: true,
    i: true,
    u: true,
    strike: true,
    sz: 20,
    name: "Aptos Narrow",
    color: [4, 0.4],
  };
  style.fill = { color: "#FFFF00" };
  style.border = {
    top: { style: BorderStyle.Thin, color: "#FF0000" },
    right: { style: BorderStyle.Thick },
    bottom: { style: BorderStyle.Double, color: "#0000FF" },
    left: { style: BorderStyle.MediumDashDot, color: "#00FF00" },
  };
  style.alignment = {
    horizontal: "centerContinuous",
    vertical: "center",
    wrap_text: true,
  };
  style.num_fmt = '"€"#,##0.00_);[Red]\\("€"#,##0.00\\)';

  const html = tableToHtml({
    rows: [[{ text: "€1.00", style }]],
    resolveColor,
  });
  // A line style only Excel knows comes after one every application knows
  expect(html).toContain(
    "border-left:1.0pt dashed #00FF00;border-left:1.0pt dash-dot #00FF00",
  );
  expect(html).toContain("text-align:center;text-align:center-across");
  // No single quote can end the attribute early
  expect(html.match(/'/g)).toHaveLength(4);

  expect(parseHtmlTable(html)?.cells).toEqual([
    {
      row: 0,
      column: 0,
      text: "€1.00",
      style: {
        font: {
          b: true,
          i: true,
          u: true,
          strike: true,
          sz: 20,
          name: "Aptos Narrow",
          color: "#123456",
        },
        fill: { color: "#FFFF00" },
        border: {
          top: { style: "thin", color: "#FF0000" },
          right: { style: "thick", color: "#000000" },
          bottom: { style: "double", color: "#0000FF" },
          left: { style: "mediumdashdot", color: "#00FF00" },
        },
        alignment: {
          horizontal: "centerContinuous",
          vertical: "center",
          wrap_text: true,
        },
        num_fmt: '"€"#,##0.00_);[Red]\\("€"#,##0.00\\)',
      },
    },
  ]);
});

test("every border style and number format goes round", () => {
  const borders = Object.values(BorderStyle);
  const formats = [
    "0%",
    "@",
    "#,##0.00",
    "m/d/yyyy h:mm",
    'dddd"," mmmm dd"," yyyy',
    '"E"0" e"',
    "[$-409]d-mmm-yy;@",
    "0.00E+00",
    "it's 0",
  ];
  const cells = [
    ...borders.map((border) => {
      const style = plainStyle();
      style.border = { top: { style: border, color: "#000000" } };
      return { text: border, style };
    }),
    ...formats.map((format) => {
      const style = plainStyle();
      style.num_fmt = format;
      return { text: "1", style };
    }),
  ];
  const parsed = parseHtmlTable(tableToHtml({ rows: [cells], resolveColor }));
  expect(parsed?.cells.map((c) => c.style?.border?.top?.style ?? "")).toEqual([
    ...borders,
    ...formats.map(() => ""),
  ]);
  expect(parsed?.cells.map((c) => c.style?.num_fmt ?? "")).toEqual([
    ...borders.map(() => ""),
    ...formats,
  ]);
});

test("merged cells and sizes", () => {
  const html = tableToHtml({
    rows: [
      [{ text: "a" }, { text: "merged" }, { text: "" }],
      [{ text: "b" }, { text: "" }, { text: "" }],
      [{ text: "c" }, { text: "d" }, { text: "e" }],
    ],
    merges: [{ row: 0, column: 1, width: 2, height: 2 }],
    columnWidths: [100, 125, 60.4],
    rowHeights: [28, 28, 40],
    resolveColor,
  });
  expect(html).toContain("<col width='100' style='width:75pt'>");
  expect(html).toContain("<tr height='28' style='height:21pt'>");
  expect(html).toContain("<td colspan='2' rowspan='2'>merged</td>");
  expect(parseHtmlTable(html)).toEqual({
    source: "unknown",
    width: 3,
    height: 3,
    cells: [
      { row: 0, column: 0, text: "a" },
      { row: 0, column: 1, text: "merged" },
      { row: 1, column: 0, text: "b" },
      { row: 2, column: 0, text: "c" },
      { row: 2, column: 1, text: "d" },
      { row: 2, column: 2, text: "e" },
    ],
    merges: [{ row: 0, column: 1, width: 2, height: 2 }],
    columnWidths: [
      { index: 0, size: 100, userSet: false },
      { index: 1, size: 125, userSet: false },
      { index: 2, size: 60, userSet: false },
    ],
    rowHeights: [
      { index: 0, size: 28, userSet: false },
      { index: 1, size: 28, userSet: false },
      { index: 2, size: 40, userSet: false },
    ],
  });
});

test("from one workbook to another", () => {
  const source = new Model("source", "en", "UTC", "en");
  source.setUserInput(0, 2, 2, "1234.5");
  source.updateRangeStyle(
    { sheet: 0, row: 2, column: 2, width: 1, height: 1 },
    "num_fmt",
    "#,##0.00_);[Red]\\(#,##0.00\\)",
  );
  source.setUserInput(0, 2, 3, "=B2*-1");
  source.updateRangeStyle(
    { sheet: 0, row: 2, column: 3, width: 1, height: 1 },
    "num_fmt",
    "#,##0.00_);[Red]\\(#,##0.00\\)",
  );
  source.setUserInput(0, 3, 2, "Hola");
  const b3 = { sheet: 0, row: 3, column: 2, width: 1, height: 1 };
  source.updateRangeStyle(b3, "font.b", "true");
  source.updateRangeStyle(b3, "fill.color", "#FFFF00");
  source.updateRangeStyle(b3, "font.color", "#FF0000");
  source.setUserInput(0, 3, 3, "25%");
  source.setUserInput(0, 4, 2, "https://www.ironcalc.com");
  source.mergeCells({ sheet: 0, row: 5, column: 2, width: 2, height: 2 });
  source.setUserInput(0, 5, 2, "merged");
  // a merged cell that starts outside of the copied range is left out
  source.mergeCells({ sheet: 0, row: 6, column: 1, width: 1, height: 3 });

  // Copy B2:C6
  source.setSelectedCell(2, 2);
  source.setSelectedRange(2, 2, 6, 3);
  const html = clipboardToHtml(source, 0, source.copyToClipboard());

  const clipboard = externalClipboardFromHtml(html);
  if (!clipboard) {
    throw new Error("No table");
  }
  const target = new Model("target", "en", "UTC", "en");
  target.setSelectedCell(1, 1);
  target.pasteExternalClipboard(clipboard);

  const style = (row: number, column: number) =>
    target.getCellStyle(0, row, column).style;
  expect(target.getSelectedView().range).toEqual([1, 1, 5, 2]);
  expect(target.getCellContent(0, 1, 1)).toBe("1234.5");
  expect(target.getFormattedCellValue(0, 1, 1)).toBe("1,234.50 ");
  // the value of the formula, read back from its accounting format
  expect(target.getCellContent(0, 1, 2)).toBe("-1234.5");
  expect(target.getFormattedCellValue(0, 1, 2)).toBe("(1,234.50)");
  expect(target.getFormattedCellValue(0, 2, 1)).toBe("Hola");
  expect(style(2, 1).font.b).toBe(true);
  expect(style(2, 1).font.color).toBe("#FF0000");
  expect(style(2, 1).fill.color).toBe("#FFFF00");
  expect(target.getCellContent(0, 2, 2)).toBe("0.25");
  expect(target.getCellLink(0, 3, 1)).toMatchObject({
    type: "External",
    target: "https://www.ironcalc.com",
  });
  expect(target.getMergedCells(0)).toEqual([
    { row: 4, column: 1, width: 2, height: 2 },
  ]);
  expect(target.getFormattedCellValue(0, 4, 1)).toBe("merged");
  // a plain cell stays plain: same font as an untouched cell
  expect(style(4, 1).font).toEqual(style(20, 20).font);
});
