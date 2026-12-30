import { defaultThemeVariables } from "../../theme/theme";

// Half brightness: enough for 4.5:1 contrast with pure blue in dark mode
const DARK_MODE_MIN_LUMINANCE = 128;

// Dark mode color for text and borders on unfilled cells, keeping the hue:
// flip the HSL lightness, then mix with white if still too dark
export function darkModeColor(color: string): string {
  if (!/^#[0-9a-f]{6}$/i.test(color)) {
    return color;
  }
  let rgb = [1, 3, 5].map((i) => Number.parseInt(color.slice(i, i + 2), 16));
  // L' = 1 - L shifts every channel equally
  const shift = 255 - Math.max(...rgb) - Math.min(...rgb);
  rgb = rgb.map((c) => c + shift);
  // Mixing with white by t gives luminance y + t * (255 - y)
  const y = 0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2];
  if (y < DARK_MODE_MIN_LUMINANCE) {
    const t = (DARK_MODE_MIN_LUMINANCE - y) / (255 - y);
    rgb = rgb.map((c) => Math.round(c + t * (255 - c)));
  }
  return `#${rgb
    .map((c) => c.toString(16).padStart(2, "0"))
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

// The font family a cell is drawn with: the cell's own font, then the theme's
// font for a browser that does not have it. The name is a quoted CSS string,
// as names such as "Times New Roman" have spaces.
export function cellFontFamily(
  name: string | undefined,
  themeFontFamily: string,
): string {
  if (!name) {
    return themeFontFamily;
  }
  const quoted = name.replace(/["\\]/g, "\\$&");
  return `"${quoted}", ${themeFontFamily}`;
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
    commonBlack: readCSSVar("--palette-common-black", style),
    grey100: readCSSVar("--palette-grey-100", style),
    grey200: readCSSVar("--palette-grey-200", style),
    grey400: readCSSVar("--palette-grey-400", style),
    grey500: readCSSVar("--palette-grey-500", style),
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
  commonBlack: string;
  grey100: string;
  grey200: string;
  grey400: string;
  grey500: string;
  headerSelectedColor: string;
}
