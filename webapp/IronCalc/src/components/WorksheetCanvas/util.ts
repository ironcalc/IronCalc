import { defaultThemeVariables } from "../../theme/theme";

// Flips the HSL lightness of a "#RRGGBB" color and keeps its hue: black turns
// white, dark blue turns light blue, mid-lightness colors (yellow, red) stay.
// Used for text on unfilled cells in dark mode, where files from Excel store
// an explicit black that would vanish against the dark background.
export function flipLightness(color: string): string {
  if (!/^#[0-9a-f]{6}$/i.test(color)) {
    return color;
  }
  const [r, g, b] = [1, 3, 5].map((i) =>
    Number.parseInt(color.slice(i, i + 2), 16),
  );
  // In HSL, L' = 1 - L moves every channel by the same amount
  const shift = 255 - Math.max(r, g, b) - Math.min(r, g, b);
  return `#${[r, g, b]
    .map((c) => (c + shift).toString(16).padStart(2, "0"))
    .join("")}`.toUpperCase();
}

// Get a 10% transparency of an hex color
export function hexToRGBA10Percent(colorHex: string): string {
  // Remove the leading hash (#) if present
  const hex = colorHex.replace(/^#/, "");

  // Parse the hex color
  const red = Number.parseInt(hex.substring(0, 2), 16);
  const green = Number.parseInt(hex.substring(2, 4), 16);
  const blue = Number.parseInt(hex.substring(4, 6), 16);

  // Set the alpha (opacity) to 0.1 (10%)
  const alpha = 0.1;

  // Return the RGBA color string
  return `rgba(${red}, ${green}, ${blue}, ${alpha})`;
}

/**
 * Splits the given text into multiple lines. If `wrapText` is true, it applies word-wrapping
 * based on the specified canvas context, maximum width, and horizontal padding.
 *
 * - First, the text is split by newline characters so that explicit newlines are respected.
 * - If wrapping is enabled, each line is further split into words and measured against the
 *   available width. Whenever adding an extra word would exceed
 *   this limit, a new line is started.
 *
 * @param text     The text to split into lines.
 * @param wrapText Whether to apply word-wrapping or just return text split by newlines.
 * @param context  The `CanvasRenderingContext2D` used for measuring text width.
 * @param width    The maximum width for each line.
 * @returns        An array of lines (strings), each fitting within the specified width if wrapping is enabled.
 */
export function computeWrappedLines(
  text: string,
  wrapText: boolean,
  context: CanvasRenderingContext2D,
  width: number,
): string[] {
  // Split the text into lines
  const rawLines = text.split("\n");
  if (!wrapText) {
    // If there is no wrapping, return the raw lines
    return rawLines;
  }
  const wrappedLines = [];
  for (const line of rawLines) {
    const words = line.split(" ");
    let currentLine = words[0];
    for (let i = 1; i < words.length; i += 1) {
      const word = words[i];
      const testLine = `${currentLine} ${word}`;
      const textWidth = context.measureText(testLine).width;
      if (textWidth < width) {
        currentLine = testLine;
      } else {
        wrappedLines.push(currentLine);
        currentLine = word;
      }
    }
    wrappedLines.push(currentLine);
  }
  return wrappedLines;
}

function readCSSVar(name: string, style: CSSStyleDeclaration): string {
  return style.getPropertyValue(name).trim();
}

export function readThemeFromCSS(root: Element): Theme {
  const style = getComputedStyle(root);
  return {
    backgroundColor: readCSSVar("--palette-common-white", style),
    // Fills don't follow the theme, so filled cells always use the light-theme text color
    filledCellTextColor:
      defaultThemeVariables["--palette-sheet-default-text-color"],
    commonWhite: readCSSVar("--palette-common-white", style),
    gridColor: readCSSVar("--palette-sheet-grid-color", style),
    cellFontFamily: readCSSVar(
      "--palette-sheet-default-cell-font-family",
      style,
    ),
    primaryMain: readCSSVar("--palette-primary-main", style),
    headerTextColor: readCSSVar("--palette-sheet-header-text-color", style),
    headerBackground: readCSSVar("--palette-sheet-header-background", style),
    headerCornerBackground: readCSSVar(
      "--palette-sheet-header-corner-background",
      style,
    ),
    headerSelectedBackground: readCSSVar(
      "--palette-sheet-header-selected-background",
      style,
    ),
    headerBorderColor: readCSSVar("--palette-sheet-header-border-color", style),
    outlineColor: readCSSVar("--palette-sheet-outline-color", style),
    outlineBackgroundColor: readCSSVar(
      "--palette-sheet-outline-background-color",
      style,
    ),
    headerFont: readCSSVar("--palette-sheet-header-font", style),
    gridSeparatorColor: readCSSVar(
      "--palette-sheet-grid-separator-color",
      style,
    ),
    defaultTextColor: readCSSVar("--palette-sheet-default-text-color", style),
    headerSelectedColor: readCSSVar(
      "--palette-sheet-header-selected-color",
      style,
    ),
  };
}

export interface Theme {
  backgroundColor: string;
  gridColor: string;
  cellFontFamily: string;
  primaryMain: string;
  headerTextColor: string;
  headerBackground: string;
  headerCornerBackground: string;
  headerSelectedBackground: string;
  headerBorderColor: string;
  outlineColor: string;
  outlineBackgroundColor: string;
  headerFont: string;
  gridSeparatorColor: string;
  defaultTextColor: string;
  filledCellTextColor: string;
  commonWhite: string;
  headerSelectedColor: string;
}
