import { expect, test } from "vitest";
import {
  cssUnescape,
  parseColor,
  parseDeclarations,
  parseStyleSheet,
} from "../../src/components/richClipboard/css";
import { parseMsoNumberFormat } from "../../src/components/richClipboard/numberFormat";

test("declarations keep unknown properties and escaped separators", () => {
  const declarations = parseDeclarations(
    `mso-number-format:"\\#\\,\\#\\#0_\\)\\;\\[Red\\]";
     Font-Family:"Aptos; Narrow", sans-serif;
     background:url(data:image/png;base64,AAAA) red !important;
     color:black; color:red`,
  );
  expect([...declarations]).toEqual([
    ["mso-number-format", '"\\#\\,\\#\\#0_\\)\\;\\[Red\\]"'],
    ["font-family", '"Aptos; Narrow", sans-serif'],
    ["background", "url(data:image/png;base64,AAAA) red"],
    ["color", "red"],
  ]);
});

test("style sheets: comment wrapper, at-rules and selector lists", () => {
  const rules = parseStyleSheet(`<!--table
	{mso-displayed-decimal-separator:"\\.";}
@page
	{margin:.75in .7in .75in .7in;}
/* a comment */
td, th
	{color:black;}
.xl65
	{mso-number-format:"\\@";}
-->`);
  expect(rules.map((r) => r.selector)).toEqual(["table", "td", "th", ".xl65"]);
  expect(rules[3].declarations.get("mso-number-format")).toBe('"\\@"');
});

test("css escapes", () => {
  expect(cssUnescape("\\#\\,\\#\\#0\\.00")).toBe("#,##0.00");
  expect(cssUnescape("\\0022€\\0022\\#\\,\\#\\#0")).toBe('"€"#,##0');
  expect(cssUnescape("\\\\\\(")).toBe("\\(");
});

test("number formats", () => {
  expect(parseMsoNumberFormat("General")).toBeUndefined();
  expect(parseMsoNumberFormat("0%")).toBe("0%");
  expect(parseMsoNumberFormat('"\\@"')).toBe("@");
  expect(parseMsoNumberFormat('"General Date"')).toBe("m/d/yyyy h:mm");
  expect(
    parseMsoNumberFormat(
      '"\\#\\,\\#\\#0_\\)\\;\\[Red\\]\\\\\\(\\#\\,\\#\\#0\\\\\\)"',
    ),
  ).toBe("#,##0_);[Red]\\(#,##0\\)");
});

test("colors", () => {
  expect(parseColor("#fce4d6")).toBe("#FCE4D6");
  expect(parseColor("#f00")).toBe("#FF0000");
  expect(parseColor("#ff000080")).toBe("#FF0000");
  expect(parseColor("rgb(255, 242, 204)")).toBe("#FFF2CC");
  expect(parseColor("rgba(0 128 0 / 50%)")).toBe("#008000");
  expect(parseColor("Yellow")).toBe("#FFFF00");
  expect(parseColor("windowtext")).toBe("#000000");
  expect(parseColor("transparent")).toBeUndefined();
  expect(parseColor("none")).toBeUndefined();
});
