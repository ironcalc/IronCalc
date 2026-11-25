import { cssUnescape, stripQuotes } from "./css";

// Excel writes some formats by name instead of by code. Only "General Date"
// has been seen in real clipboard data so far; the others are the codes of
// the named formats of the same name.
const NAMED_FORMATS: Record<string, string> = {
  "general date": "m/d/yyyy h:mm",
  "long date": "dddd, mmmm d, yyyy",
  "medium date": "d-mmm-yy",
  "short date": "m/d/yyyy",
  "long time": "h:mm:ss AM/PM",
  "medium time": "h:mm AM/PM",
  "short time": "h:mm",
  fixed: "0.00",
  standard: "#,##0.00",
  percent: "0.00%",
  scientific: "0.00E+00",
};

/**
 * Converts the value of Excel's `mso-number-format` CSS property into a
 * number format code. Returns `undefined` for the General format.
 *
 * The value is CSS escaped and often quoted:
 * `"\#\,\#\#0_\)\;\[Red\]\\\(\#\,\#\#0\\\)"` is `#,##0_);[Red]\(#,##0\)`
 */
export function parseMsoNumberFormat(value: string): string | undefined {
  const format = cssUnescape(stripQuotes(value)).trim();
  if (format === "" || format.toLowerCase() === "general") {
    return undefined;
  }
  return NAMED_FORMATS[format.toLowerCase()] ?? format;
}
