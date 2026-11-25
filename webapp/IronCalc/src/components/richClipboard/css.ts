// Minimal CSS helpers for the HTML that spreadsheets put on the clipboard.
//
// We do not use the browser's CSSOM on purpose: it drops the properties it
// does not know (`mso-number-format`, `mso-width-source`, ...) which are
// exactly the ones that carry spreadsheet information.

/** Property name (lower case) -> raw value, in declaration order */
export type Declarations = Map<string, string>;

export interface CssRule {
  selector: string;
  declarations: Declarations;
}

// Splits `text` at every top level `separator`: not inside quotes or
// parentheses and not escaped with a backslash
function splitTopLevel(text: string, separator: string): string[] {
  const parts: string[] = [];
  let current = "";
  let quote = "";
  let depth = 0;
  for (let i = 0; i < text.length; i += 1) {
    const ch = text[i];
    if (ch === "\\") {
      current += ch + (text[i + 1] ?? "");
      i += 1;
      continue;
    }
    if (quote) {
      if (ch === quote) {
        quote = "";
      }
    } else if (ch === '"' || ch === "'") {
      quote = ch;
    } else if (ch === "(") {
      depth += 1;
    } else if (ch === ")") {
      depth = Math.max(0, depth - 1);
    } else if (ch === separator && depth === 0) {
      parts.push(current);
      current = "";
      continue;
    }
    current += ch;
  }
  parts.push(current);
  return parts;
}

/** Sets a declaration so that it is also the last one in iteration order */
export function setDeclaration(
  declarations: Declarations,
  property: string,
  value: string,
): void {
  declarations.delete(property);
  declarations.set(property, value);
}

/** Adds the declarations of `source` to `target`, overriding existing ones */
export function mergeDeclarations(
  target: Declarations,
  source: Declarations,
): void {
  for (const [property, value] of source) {
    setDeclaration(target, property, value);
  }
}

/** Parses the body of a rule or a `style` attribute: `a: b; c: d` */
export function parseDeclarations(text: string): Declarations {
  const declarations: Declarations = new Map();
  for (const declaration of splitTopLevel(text, ";")) {
    const [property, ...rest] = splitTopLevel(declaration, ":");
    if (rest.length === 0) {
      continue;
    }
    const name = property.trim().toLowerCase();
    const value = rest
      .join(":")
      .replace(/!important\s*$/i, "")
      .trim();
    if (name && value) {
      setDeclaration(declarations, name, value);
    }
  }
  return declarations;
}

// Index of the `}` closing the block opened just before `start`
function findBlockEnd(text: string, start: number): number {
  let depth = 1;
  let quote = "";
  for (let i = start; i < text.length; i += 1) {
    const ch = text[i];
    if (ch === "\\") {
      i += 1;
    } else if (quote) {
      if (ch === quote) {
        quote = "";
      }
    } else if (ch === '"' || ch === "'") {
      quote = ch;
    } else if (ch === "{") {
      depth += 1;
    } else if (ch === "}") {
      depth -= 1;
      if (depth === 0) {
        return i;
      }
    }
  }
  return text.length;
}

/**
 * Parses the content of a `<style>` element into a flat list of rules, one
 * per selector (`a, b {}` produces two). At-rules (`@page`, ...) are skipped.
 */
export function parseStyleSheet(text: string): CssRule[] {
  // Excel and Google Sheets wrap the style sheet in an HTML comment
  const css = text.replace(/<!--|-->/g, "").replace(/\/\*[\s\S]*?\*\//g, "");
  const rules: CssRule[] = [];
  let position = 0;
  while (position < css.length) {
    const open = css.indexOf("{", position);
    if (open === -1) {
      break;
    }
    const prelude = css.slice(position, open).trim();
    const close = findBlockEnd(css, open + 1);
    position = close + 1;
    if (!prelude || prelude.startsWith("@")) {
      continue;
    }
    const declarations = parseDeclarations(css.slice(open + 1, close));
    for (const selector of prelude.split(",")) {
      rules.push({ selector: selector.trim(), declarations });
    }
  }
  return rules;
}

/** Removes one pair of surrounding quotes, if any */
export function stripQuotes(value: string): string {
  const text = value.trim();
  if (
    text.length >= 2 &&
    (text[0] === '"' || text[0] === "'") &&
    text[text.length - 1] === text[0]
  ) {
    return text.slice(1, -1);
  }
  return text;
}

/** Resolves CSS escapes: `\#` is `#`, `\0022` is `"` and `\\` is `\` */
export function cssUnescape(value: string): string {
  return value.replace(
    /\\([0-9a-fA-F]{1,6})[ \t\n]?|\\([\s\S])/g,
    (_match, hex: string | undefined, char: string | undefined) =>
      hex !== undefined
        ? String.fromCodePoint(Number.parseInt(hex, 16))
        : (char ?? ""),
  );
}

export interface CssLength {
  value: number;
  /** Lower case unit, empty for a bare number */
  unit: string;
}

export function parseLength(value: string): CssLength | undefined {
  const match = /^(-?\d*\.?\d+)([a-z%]*)$/i.exec(value.trim());
  if (!match) {
    return undefined;
  }
  return { value: Number.parseFloat(match[1]), unit: match[2].toLowerCase() };
}

const POINTS_PER_UNIT: Record<string, number> = {
  pt: 1,
  px: 0.75,
  "": 0.75,
  in: 72,
  pc: 12,
  cm: 72 / 2.54,
  mm: 72 / 25.4,
};

/** Converts an absolute length to points, a bare number is taken as pixels */
export function lengthToPoints(length: CssLength): number | undefined {
  const factor = POINTS_PER_UNIT[length.unit];
  return factor === undefined ? undefined : length.value * factor;
}

// The CSS 2.1 named colors (the ones Excel uses for its basic palette) plus
// the system colors spreadsheets emit.
const NAMED_COLORS: Record<string, string> = {
  black: "#000000",
  silver: "#C0C0C0",
  gray: "#808080",
  grey: "#808080",
  white: "#FFFFFF",
  maroon: "#800000",
  red: "#FF0000",
  purple: "#800080",
  fuchsia: "#FF00FF",
  magenta: "#FF00FF",
  green: "#008000",
  lime: "#00FF00",
  olive: "#808000",
  yellow: "#FFFF00",
  navy: "#000080",
  blue: "#0000FF",
  teal: "#008080",
  aqua: "#00FFFF",
  cyan: "#00FFFF",
  orange: "#FFA500",
  windowtext: "#000000",
  window: "#FFFFFF",
};

function hexByte(value: number): string {
  return Math.max(0, Math.min(255, Math.round(value)))
    .toString(16)
    .padStart(2, "0")
    .toUpperCase();
}

/**
 * Parses a CSS color into `#RRGGBB`. Alpha is dropped. Returns `undefined`
 * for anything that is not a color we understand (`transparent`, `none`,
 * `inherit`, unknown names, ...).
 */
export function parseColor(value: string): string | undefined {
  const text = value.trim().toLowerCase();
  const hex = /^#([0-9a-f]{3,8})$/.exec(text)?.[1];
  if (hex) {
    if (hex.length === 3 || hex.length === 4) {
      const [r, g, b] = hex;
      return `#${r}${r}${g}${g}${b}${b}`.toUpperCase();
    }
    if (hex.length === 6 || hex.length === 8) {
      return `#${hex.slice(0, 6)}`.toUpperCase();
    }
    return undefined;
  }
  const rgb =
    /^rgba?\(\s*(\d+(?:\.\d+)?)[\s,]+(\d+(?:\.\d+)?)[\s,]+(\d+(?:\.\d+)?)/.exec(
      text,
    );
  if (rgb) {
    return `#${hexByte(Number(rgb[1]))}${hexByte(Number(rgb[2]))}${hexByte(Number(rgb[3]))}`;
  }
  return NAMED_COLORS[text];
}

/** Splits a value in its space separated components: `1px solid rgb(0, 0, 0)` */
export function splitComponents(value: string): string[] {
  return splitTopLevel(value.trim().replace(/\s+/g, " "), " ").filter(
    (part) => part !== "",
  );
}

/** Splits a comma separated list: `"Aptos Narrow", sans-serif` */
export function splitList(value: string): string[] {
  return splitTopLevel(value, ",").map((part) => part.trim());
}
