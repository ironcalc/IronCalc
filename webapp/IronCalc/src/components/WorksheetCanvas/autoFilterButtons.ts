// The buttons in the header cells of an autofilter. They are painted in the
// canvas (see AutoFilterLayer.drawButtons in autoFilter.ts) and a click on one of
// them opens the filter drawer (see Worksheet/usePointer.ts).

import type { AutoFilter } from "@ironcalc/wasm";
import { drawLucideIcon } from "./cfRenderer";
import type { Theme } from "./util";

// What the button of a column shows:
//  * "none": the column can be filtered or sorted (a gray list filter)
//  * "filter": the column has a filter (a list filter with a dot)
//  * "sort": the data is sorted by the column (an A-Z or Z-A arrow)
//  * "both": the column has a filter and the data is sorted by it
export type AutoFilterButtonKind = "none" | "filter" | "sort" | "both";

export interface AutoFilterButtonRect {
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface AutoFilterButton extends AutoFilterButtonRect {
  row: number;
  column: number;
  // The column in the autofilter, the first one is 0
  offset: number;
  kind: AutoFilterButtonKind;
  // The pane the header cell is in: the button is not painted (and cannot be
  // clicked) outside of it. It is [x, y, width, height]
  clip: [number, number, number, number];
}

const BUTTON_SIZE = 16;
const ICON_SIZE = 12;
// The gap between the two icons of a "both" button
const ICON_GAP = 1;
// Between the button and the right and bottom edges of the cell
const BUTTON_MARGIN = 4;
const BUTTON_RADIUS = 3;
// Smaller cells have no button
const MIN_CELL_SIZE = 8;

/** What the button of a column of the autofilter shows */
export function autoFilterButtonKind(
  autoFilter: AutoFilter,
  offset: number,
): AutoFilterButtonKind {
  const hasFilter = autoFilter.columns.some((c) => c.column === offset);
  const hasSort = autoFilter.sort?.column === offset;
  if (hasFilter && hasSort) {
    return "both";
  }
  if (hasFilter) {
    return "filter";
  }
  return hasSort ? "sort" : "none";
}

function buttonWidth(kind: AutoFilterButtonKind): number {
  return kind === "both" ? BUTTON_SIZE + ICON_SIZE + ICON_GAP : BUTTON_SIZE;
}

/** The width the text of a header cell leaves free for its button */
export function autoFilterButtonReservedWidth(
  kind: AutoFilterButtonKind,
): number {
  return buttonWidth(kind) + BUTTON_MARGIN;
}

/**
 * Where the button goes in a header cell: at the right, close to the bottom.
 * `null` if the cell is too small for a button.
 */
export function autoFilterButtonRect(
  kind: AutoFilterButtonKind,
  cellX: number,
  cellY: number,
  cellWidth: number,
  cellHeight: number,
): AutoFilterButtonRect | null {
  if (cellWidth < MIN_CELL_SIZE || cellHeight < MIN_CELL_SIZE) {
    return null;
  }
  // Leave at least one pixel around the button
  const width = Math.min(buttonWidth(kind), cellWidth - 2);
  const height = Math.min(BUTTON_SIZE, cellHeight - 2);
  const marginRight = Math.min(BUTTON_MARGIN, (cellWidth - width) / 2);
  const marginBottom = Math.min(BUTTON_MARGIN + 1, (cellHeight - height) / 2);
  return {
    x: cellX + cellWidth - width - marginRight,
    y: cellY + cellHeight - height - marginBottom,
    width,
    height,
  };
}

/** The button at canvas coordinates (x, y), if any */
export function autoFilterButtonAt(
  buttons: AutoFilterButton[],
  x: number,
  y: number,
): AutoFilterButton | null {
  for (const button of buttons) {
    const [clipX, clipY, clipWidth, clipHeight] = button.clip;
    if (
      x >= button.x &&
      x <= button.x + button.width &&
      y >= button.y &&
      y <= button.y + button.height &&
      x >= clipX &&
      x <= clipX + clipWidth &&
      y >= clipY &&
      y <= clipY + clipHeight
    ) {
      return button;
    }
  }
  return null;
}

/** The list filter icon, with a dot at its top right if the column has a filter */
function drawFilterIcon(
  context: CanvasRenderingContext2D,
  hasFilter: boolean,
  color: string,
  theme: Theme,
  centerX: number,
  centerY: number,
  size: number,
): void {
  if (!hasFilter) {
    drawLucideIcon(context, "ListFilter", color, centerX, centerY, size);
    return;
  }
  drawLucideIcon(context, "ListFilterActive", color, centerX, centerY, size);
  // The dot is at (19, 5) with a radius of 3 in the 24×24 box of the icon
  const scale = size / 24;
  context.save();
  context.beginPath();
  context.arc(
    centerX - size / 2 + 19 * scale,
    centerY - size / 2 + 5 * scale,
    3 * scale,
    0,
    2 * Math.PI,
  );
  context.fillStyle = theme.primaryMain;
  context.fill();
  context.restore();
}

/** Paints a button. The caller clips to the pane of the cell. */
export function drawAutoFilterButton(
  context: CanvasRenderingContext2D,
  button: AutoFilterButtonRect & {
    kind: AutoFilterButtonKind;
    // The direction of the sort, for the "sort" and "both" buttons
    descending: boolean;
    // The pointer is over the button, and pressing it
    hovered: boolean;
    pressed: boolean;
  },
  theme: Theme,
): void {
  const { x, y, width, height, kind, descending, hovered, pressed } = button;
  const sortIcon = descending ? "ArrowDownAZ" : "ArrowUpAZ";
  const isActive = kind !== "none";
  const color = isActive ? theme.commonBlack : theme.grey400;
  const hasFilter = kind === "filter" || kind === "both";

  context.save();
  context.beginPath();
  if (typeof context.roundRect === "function") {
    context.roundRect(x, y, width, height, BUTTON_RADIUS);
  } else {
    context.rect(x, y, width, height);
  }
  // Opaque: the text of the cell (or of a neighbour that spills) does not
  // show through the button
  context.fillStyle = pressed
    ? theme.grey200
    : hovered
      ? theme.grey100
      : theme.backgroundColor;
  context.fill();
  context.lineWidth = 1;
  // The border is a notch darker when the button is active, and one more
  // when it is hovered
  context.strokeStyle = isActive
    ? hovered
      ? theme.grey500
      : theme.grey400
    : hovered
      ? theme.grey400
      : theme.gridSeparatorColor;
  context.stroke();
  context.restore();

  const iconSize = Math.min(ICON_SIZE, width - 2, height - 2);
  if (iconSize <= 0) {
    return;
  }
  const centerY = y + height / 2;
  // Two icons only if there is room for them
  if (kind === "both" && width >= buttonWidth("both")) {
    const offset = (ICON_SIZE + ICON_GAP) / 2;
    const centerX = x + width / 2;
    drawFilterIcon(
      context,
      true,
      color,
      theme,
      centerX + offset,
      centerY,
      iconSize,
    );
    drawLucideIcon(
      context,
      sortIcon,
      color,
      centerX - offset,
      centerY,
      iconSize,
    );
    return;
  }
  const centerX = x + width / 2;
  if (kind === "sort") {
    drawLucideIcon(context, sortIcon, color, centerX, centerY, iconSize);
  } else {
    drawFilterIcon(
      context,
      hasFilter,
      color,
      theme,
      centerX,
      centerY,
      iconSize,
    );
  }
}
