// @vitest-environment jsdom

// The fixtures are the `text/html` flavour of the clipboard captured from
// real applications (the Excel ones in Chrome and Firefox, which get the
// same HTML).

import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { expect, test } from "vitest";
import {
  type PastedCell,
  type PastedTable,
  parseHtmlTable,
} from "../../src/components/richClipboard/parseHtmlTable";

function parseFixture(name: string): PastedTable {
  const html = readFileSync(
    resolve(import.meta.dirname, "fixtures", `${name}.html`),
    "utf8",
  );
  const table = parseHtmlTable(html);
  if (!table) {
    throw new Error(`No table in ${name}`);
  }
  return table;
}

function cellAt(
  table: PastedTable,
  row: number,
  column: number,
): PastedCell | undefined {
  return table.cells.find((c) => c.row === row && c.column === column);
}

const black = "#000000";

test("returns null without a table", () => {
  expect(parseHtmlTable("<p>Hello</p>")).toBeNull();
  expect(parseHtmlTable("")).toBeNull();
});

test("Excel for Mac: values, class styles and a merged cell", () => {
  const table = parseFixture("excel-mac-basic");
  expect(table.source).toBe("excel");
  expect(table.width).toBe(4);
  expect(table.height).toBe(6);

  // `align=right` on numbers is not formatting, and the font of the `td`
  // rule is Excel's default: a plain cell has no style at all
  expect(cellAt(table, 0, 0)).toEqual({ row: 0, column: 0, text: "1" });
  expect(cellAt(table, 0, 1)).toEqual({ row: 0, column: 1, text: "2" });

  // "Aptos Narrow" is spelled out in the class but it is the default font
  expect(cellAt(table, 1, 1)).toEqual({
    row: 1,
    column: 1,
    text: "hola",
    style: {
      font: { sz: 20, b: true },
      border: {
        top: { style: "medium", color: black },
        right: { style: "medium", color: black },
        bottom: { style: "medium", color: black },
        left: { style: "medium", color: black },
      },
      alignment: { horizontal: "center", vertical: "center" },
    },
  });
  expect(cellAt(table, 1, 2)).toEqual({
    row: 1,
    column: 2,
    text: "va",
    style: { font: { color: "#FF0000" }, fill: { color: "#FFFF00" } },
  });
  expect(cellAt(table, 2, 0)).toEqual({
    row: 2,
    column: 0,
    text: "11/25/26 11:16",
    style: { num_fmt: "m/d/yyyy h:mm" },
  });
  expect(cellAt(table, 3, 1)).toEqual({
    row: 3,
    column: 1,
    text: "meged",
    style: { alignment: { horizontal: "center" } },
  });

  expect(table.merges).toEqual([{ row: 3, column: 1, width: 2, height: 2 }]);
  expect(table.cells).toHaveLength(6);

  // The last `<col>` has `span=2`
  expect(table.columnWidths).toEqual([
    { index: 0, size: 107, userSet: true },
    { index: 1, size: 185, userSet: true },
    { index: 2, size: 87, userSet: false },
    { index: 3, size: 87, userSet: false },
  ]);
  expect(table.rowHeights).toEqual([
    { index: 0, size: 23, userSet: false },
    { index: 1, size: 49, userSet: true },
    { index: 2, size: 21, userSet: false },
    { index: 3, size: 21, userSet: false },
    { index: 4, size: 21, userSet: false },
    { index: 5, size: 21, userSet: false },
  ]);
});

test("Excel for Mac: number formats, borders, links and overflowing text", () => {
  const table = parseFixture("excel-mac-formats");
  expect(table.width).toBe(5);
  expect(table.height).toBe(9);

  expect(cellAt(table, 0, 0)).toEqual({ row: 0, column: 0, text: "100€" });
  expect(cellAt(table, 1, 0)).toEqual({
    row: 1,
    column: 0,
    text: "10%",
    style: { num_fmt: "0%" },
  });
  // The trailing space of the `_)` in the format is trimmed
  expect(cellAt(table, 2, 0)).toEqual({
    row: 2,
    column: 0,
    text: "123,456.000",
    style: { num_fmt: "#,##0.000_);[Red]\\(#,##0.000\\)" },
  });
  // The red of a negative number comes from the format, it is not a font
  // color: Excel wraps it in a <font style='mso-ignore:color'>
  expect(cellAt(table, 3, 0)).toEqual({
    row: 3,
    column: 0,
    text: "(123)",
    style: { num_fmt: "#,##0_);[Red]\\(#,##0\\)" },
  });

  // A column with a background: empty cells contain a `&nbsp;`
  for (const row of [0, 1, 2, 5, 8]) {
    expect(cellAt(table, row, 3)).toEqual({
      row,
      column: 3,
      text: "",
      style: { fill: { color: "#FCE4D6" } },
    });
  }

  expect(cellAt(table, 3, 2)).toEqual({
    row: 3,
    column: 2,
    text: "Merged, dashed border",
    style: {
      fill: { color: "#FFFF00" },
      border: { top: { style: "mediumdashed", color: black } },
      alignment: { horizontal: "center" },
    },
  });
  expect(table.merges).toEqual([{ row: 3, column: 2, width: 2, height: 2 }]);

  // The row below the merge has fewer `<td>`: the cells are still placed
  // in the right column
  const thick = { style: "thick", color: black };
  expect(cellAt(table, 4, 1)).toEqual({
    row: 4,
    column: 1,
    text: "Thick boder",
    style: { border: { top: thick, right: thick, bottom: thick, left: thick } },
  });

  // `colspan=2` with `mso-ignore:colspan` is overflowing text, not a merge
  expect(cellAt(table, 6, 0)).toEqual({
    row: 6,
    column: 0,
    text: "https://www.ironcalc.com",
    style: { font: { color: "#0563C1", u: true } },
    link: "https://www.ironcalc.com/",
  });
  expect(cellAt(table, 6, 1)).toBeUndefined();
  expect(cellAt(table, 6, 3)?.text).toBe("Column background");

  // A row with a background, with text overflowing from the third cell
  // into the fourth one: the fill has no hole
  const rowStyle = {
    font: { color: "#70AD47" },
    fill: { color: "#FFF2CC" },
  };
  expect(cellAt(table, 7, 0)).toEqual({
    row: 7,
    column: 0,
    text: "",
    style: rowStyle,
  });
  expect(cellAt(table, 7, 2)).toEqual({
    row: 7,
    column: 2,
    text: "row background",
    style: rowStyle,
  });
  expect(cellAt(table, 7, 3)).toEqual({
    row: 7,
    column: 3,
    text: "",
    style: { fill: { color: "#FFF2CC" } },
  });
  expect(cellAt(table, 7, 4)).toEqual({
    row: 7,
    column: 4,
    text: "",
    style: rowStyle,
  });

  expect(table.columnWidths).toEqual([
    { index: 0, size: 100, userSet: true },
    { index: 1, size: 108, userSet: true },
    { index: 2, size: 71, userSet: false },
    { index: 3, size: 111, userSet: true },
    { index: 4, size: 71, userSet: false },
  ]);
  expect(table.rowHeights).toHaveLength(9);
});

test("Excel for the web: styles inside the body, no number formats", () => {
  const table = parseFixture("excel-web-basic");
  expect(table.source).toBe("excel");
  expect(table.width).toBe(3);
  expect(table.height).toBe(4);
  expect(table.cells).toEqual([
    { row: 0, column: 0, text: "1" },
    { row: 0, column: 1, text: "2" },
    { row: 0, column: 2, text: "3" },
    { row: 1, column: 1, text: "TRUE" },
    { row: 2, column: 1, text: "Hola", style: { font: { sz: 20 } } },
    {
      row: 2,
      column: 2,
      text: "Mama",
      style: {
        font: { color: "#FF0000", b: true },
        fill: { color: "#FFFF00" },
        border: { bottom: { style: "thin", color: black } },
        alignment: { horizontal: "center", vertical: "center" },
      },
    },
  ]);
  expect(table.merges).toEqual([]);
  expect(table.columnWidths.map((c) => c.size)).toEqual([64, 113, 64]);
  expect(table.rowHeights.map((r) => r.size)).toEqual([20, 20, 65, 20]);
});

test("Excel for the web: merged cell and spacer runs", () => {
  const table = parseFixture("excel-web-formats");
  expect(table.width).toBe(4);
  expect(table.height).toBe(8);
  // The format is lost, only the displayed text is left
  expect(cellAt(table, 1, 0)).toEqual({ row: 1, column: 0, text: "10%" });
  // <span style="mso-spacerun:yes">&nbsp;</span>
  expect(cellAt(table, 2, 0)?.text).toBe("123,456.000");
  expect(cellAt(table, 4, 0)?.text).toBe("0");
  expect(table.merges).toEqual([{ row: 3, column: 2, width: 2, height: 2 }]);
  expect(cellAt(table, 4, 1)?.text).toBe("Thick boder");
  expect(cellAt(table, 6, 0)?.link).toBe("https://www.ironcalc.com/");
  expect(cellAt(table, 7, 3)).toEqual({
    row: 7,
    column: 3,
    text: "",
    style: { font: { color: "#70AD47" }, fill: { color: "#FFF2CC" } },
  });
});

test("Google Sheets: inline styles", () => {
  const table = parseFixture("google-sheets-basic");
  expect(table.source).toBe("google-sheets");
  expect(table.width).toBe(4);
  expect(table.height).toBe(5);
  // The gray border of the `td` rule is how Sheets draws the grid, and
  // "Arial 10pt" on the table is its default font
  const calibri = { name: "Calibri", sz: 11 };
  expect(table.cells).toEqual([
    {
      row: 2,
      column: 1,
      text: "1",
      style: { font: calibri, alignment: { horizontal: "right" } },
    },
    {
      row: 2,
      column: 2,
      text: "2",
      style: { font: calibri, alignment: { horizontal: "right" } },
    },
    {
      row: 2,
      column: 3,
      text: "3",
      style: { font: calibri, alignment: { horizontal: "right" } },
    },
    {
      row: 3,
      column: 2,
      text: "TRUE",
      style: { font: calibri, alignment: { horizontal: "center" } },
    },
    {
      row: 4,
      column: 2,
      text: "Hola",
      style: { font: { name: "Calibri", sz: 20 } },
    },
    {
      row: 4,
      column: 3,
      text: "Mama",
      style: {
        font: { ...calibri, b: true, color: "#FF0000" },
        fill: { color: "#FFFF00" },
        border: { bottom: { style: "thin", color: black } },
        alignment: { horizontal: "center" },
      },
    },
  ]);
  expect(table.columnWidths).toEqual(
    [0, 1, 2, 3].map((index) => ({ index, size: 100, userSet: false })),
  );
});

test("multi-line cells, wrapping and font styles", () => {
  const table = parseHtmlTable(`
    <style>
      br {mso-data-placement:same-cell;}
      td {white-space:nowrap; font-style:normal}
      .a {white-space:normal; font-style:italic; text-decoration:line-through}
    </style>
    <table>
      <tr>
        <td class=a>first<br>
            second   line</td>
        <td style="border-left: 2.0pt double #00f; border-right: .5pt hairline red">x</td>
      </tr>
    </table>`);
  expect(table?.cells).toEqual([
    {
      row: 0,
      column: 0,
      text: "first\nsecond line",
      style: {
        font: { i: true, strike: true },
        alignment: { wrap_text: true },
      },
    },
    {
      row: 0,
      column: 1,
      text: "x",
      style: {
        border: {
          right: { style: "dotted", color: "#FF0000" },
          left: { style: "double", color: "#0000FF" },
        },
      },
    },
  ]);
});

test("only safe links are kept", () => {
  const table = parseHtmlTable(`
    <table><tr>
      <td><a href="javascript:alert(1)">a</a></td>
      <td><a href="#Sheet2!A1">b</a></td>
      <td><a href="mailto:someone@example.com">c</a></td>
    </tr></table>`);
  expect(table?.cells).toEqual([
    { row: 0, column: 0, text: "a" },
    { row: 0, column: 1, text: "b" },
    { row: 0, column: 2, text: "c", link: "mailto:someone@example.com" },
  ]);
});

test("presentational attributes and pixel borders of other sources", () => {
  const table = parseHtmlTable(`
    <table>
      <colgroup width="85"></colgroup>
      <colgroup width="144"></colgroup>
      <tr>
        <td align="center" valign=middle bgcolor="#FFFF00"
            style="border: 3px solid #000000">a</td>
        <td style="border-top: 2px solid rgb(255, 0, 0)">b</td>
      </tr>
    </table>`);
  expect(table?.source).toBe("unknown");
  expect(table?.cells[0].style).toEqual({
    fill: { color: "#FFFF00" },
    border: {
      top: { style: "thick", color: black },
      right: { style: "thick", color: black },
      bottom: { style: "thick", color: black },
      left: { style: "thick", color: black },
    },
    alignment: { horizontal: "center", vertical: "center" },
  });
  expect(table?.cells[1].style).toEqual({
    border: { top: { style: "medium", color: "#FF0000" } },
  });
  expect(table?.columnWidths.map((c) => c.size)).toEqual([85, 144]);
});
