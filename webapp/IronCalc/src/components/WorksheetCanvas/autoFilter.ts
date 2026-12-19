// The autofilter of the selected sheet in the canvas: the buttons in its
// header cells (see autoFilterButtons.ts) and the outline of its range.

import type { MergedCell } from "@ironcalc/wasm";
import { getAutoFilterRange } from "../RightDrawer/AutoFilter/autoFilterUtil";
import type { Cell } from "../types";
import {
  type AutoFilterButton,
  type AutoFilterButtonKind,
  autoFilterButtonAt,
  autoFilterButtonKind,
  autoFilterButtonRect,
  autoFilterButtonReservedWidth,
  drawAutoFilterButton,
} from "./autoFilterButtons";
import type WorksheetCanvas from "./worksheetCanvas";

export class AutoFilterLayer {
  private worksheet: WorksheetCanvas;
  // The header row of the autofilter and what the button of each of its
  // columns shows. Rebuilt on every renderSheet (see update).
  private header: {
    row: number;
    columnStart: number;
    kinds: AutoFilterButtonKind[];
    descending: boolean;
  } | null;
  // The buttons painted in the last render, for hit-testing
  private buttons: AutoFilterButton[];
  // The header cell of the button the pointer is over, if any, and whether
  // the button is being pressed
  private hovered: { row: number; column: number; pressed: boolean } | null;

  constructor(worksheet: WorksheetCanvas) {
    this.worksheet = worksheet;
    this.header = null;
    this.buttons = [];
    this.hovered = null;
  }

  // Sets the button the pointer is over and whether it is pressed. Returns
  // whether that changed, and then the buttons need to be painted again.
  setHovered(button: AutoFilterButton | null, pressed: boolean): boolean {
    const hovered = button
      ? { row: button.row, column: button.column, pressed }
      : null;
    if (
      hovered?.row === this.hovered?.row &&
      hovered?.column === this.hovered?.column &&
      hovered?.pressed === this.hovered?.pressed
    ) {
      return false;
    }
    this.hovered = hovered;
    return true;
  }

  // The header row of the autofilter of the selected sheet, if there is one
  update(): void {
    this.header = null;
    const autoFilter = this.worksheet.model.getAutoFilter(
      this.worksheet.selectedSheet(),
    );
    const range = getAutoFilterRange(autoFilter);
    if (!autoFilter || !range) {
      return;
    }
    const kinds: AutoFilterButtonKind[] = [];
    for (let c = range.columnStart; c <= range.columnEnd; c += 1) {
      kinds.push(autoFilterButtonKind(autoFilter, c - range.columnStart));
    }
    this.header = {
      row: range.rowStart,
      columnStart: range.columnStart,
      kinds,
      descending: autoFilter.sort?.descending ?? false,
    };
  }

  // What the autofilter button of a cell shows, null if it has no button.
  // A merged cell of the header (`merge`) has the button of the first of its
  // columns in the autofilter: it filters and sorts by that column.
  private getButtonKind(
    row: number,
    column: number,
    merge?: MergedCell,
  ): AutoFilterButtonKind | null {
    const header = this.header;
    if (!header) {
      return null;
    }
    if (!merge) {
      return header.row === row
        ? (header.kinds[column - header.columnStart] ?? null)
        : null;
    }
    if (header.row < merge.row || header.row >= merge.row + merge.height) {
      return null;
    }
    const first = Math.max(merge.column, header.columnStart);
    if (first >= merge.column + merge.width) {
      return null;
    }
    return header.kinds[first - header.columnStart] ?? null;
  }

  // The width the text of a cell leaves free for its autofilter button, 0 if
  // it has no button (see getButtonKind for merged cells)
  reservedWidth(row: number, column: number, merge?: MergedCell): number {
    const kind = this.getButtonKind(row, column, merge);
    return kind ? autoFilterButtonReservedWidth(kind) : 0;
  }

  // The buttons in the header cells of the autofilter, painted over the text
  // of the cells. A merged cell has a single button, at its end. Each button
  // is clipped to the pane of the cell it is in.
  drawButtons(topLeftCell: Cell, bottomRightCell: Cell): void {
    this.buttons = [];
    const header = this.header;
    if (!header) {
      return;
    }
    const sheet = this.worksheet.selectedSheet();
    const frozenRows = this.worksheet.model.getFrozenRowsCount(sheet);
    const frozenColumns = this.worksheet.model.getFrozenColumnsCount(sheet);
    const { row } = header;
    const panes = this.worksheet.getPanes();
    const columnEnd = header.columnStart + header.kinds.length - 1;
    // The frozen columns and the ones in view
    const stretches = [
      [header.columnStart, Math.min(columnEnd, frozenColumns)],
      [
        Math.max(header.columnStart, topLeftCell.column, frozenColumns + 1),
        Math.min(columnEnd, bottomRightCell.column),
      ],
    ];
    const isRowInView = (r: number) =>
      r <= frozenRows || (r >= topLeftCell.row && r <= bottomRightCell.row);
    const isColumnInView = (c: number) =>
      c <= frozenColumns ||
      (c >= topLeftCell.column && c <= bottomRightCell.column);
    const ctx = this.worksheet.ctx;
    const seenMerges = new Set<MergedCell>();
    for (const [first, last] of stretches) {
      for (let column = first; column <= last; column += 1) {
        const merge = this.worksheet.mergeMap.get(`${row}-${column}`);
        if (merge) {
          if (seenMerges.has(merge)) {
            continue;
          }
          seenMerges.add(merge);
        }
        const kind = this.getButtonKind(row, column, merge);
        if (!kind) {
          continue;
        }
        // The button is in the last cell of a merged cell, and it is for the
        // first of its columns in the autofilter
        const buttonColumn = merge
          ? Math.max(merge.column, header.columnStart)
          : column;
        const lastRow = merge ? merge.row + merge.height - 1 : row;
        const lastColumn = merge ? merge.column + merge.width - 1 : column;
        if (!isRowInView(lastRow) || !isColumnInView(lastColumn)) {
          continue;
        }
        let width = this.worksheet.getColumnWidth(sheet, lastColumn);
        let height = this.worksheet.getRowHeight(sheet, lastRow);
        const [x, y] = this.worksheet.getCoordinatesByCell(lastRow, lastColumn);
        const right = x + width;
        const bottom = y + height;
        if (merge) {
          [, , width, height] = this.worksheet.getMergedRect(merge);
        }
        const rect = autoFilterButtonRect(
          kind,
          right - width + 0.5,
          bottom - height + 0.5,
          width,
          height,
        );
        if (!rect) {
          continue;
        }
        const paneIndex =
          (lastRow <= frozenRows ? 0 : 2) +
          (lastColumn <= frozenColumns ? 0 : 1);
        const clip = panes[paneIndex];
        ctx.save();
        ctx.beginPath();
        ctx.rect(clip[0], clip[1], clip[2], clip[3]);
        ctx.clip();
        const isHovered =
          this.hovered?.row === row && this.hovered?.column === buttonColumn;
        drawAutoFilterButton(
          ctx,
          {
            ...rect,
            kind,
            descending: header.descending,
            hovered: isHovered,
            pressed: isHovered && (this.hovered?.pressed ?? false),
          },
          this.worksheet.theme,
        );
        ctx.restore();
        this.buttons.push({
          ...rect,
          row,
          column: buttonColumn,
          offset: buttonColumn - header.columnStart,
          kind,
          clip,
        });
      }
    }
  }

  // The button at canvas coordinates (x, y), if any
  getButtonAt(x: number, y: number): AutoFilterButton | null {
    return autoFilterButtonAt(this.buttons, x, y);
  }

  // The outline of the range of the autofilter of the sheet. It is drawn when
  // the selected cell is in the range or when the filter drawer is open.
  drawOutline(topLeftCell: Cell, bottomRightCell: Cell): void {
    const sheet = this.worksheet.selectedSheet();
    const range = getAutoFilterRange(this.worksheet.model.getAutoFilter(sheet));
    if (!range) {
      return;
    }
    const { row, column } = this.worksheet.model.getSelectedView();
    const isSelected =
      row >= range.rowStart &&
      row <= range.rowEnd &&
      column >= range.columnStart &&
      column <= range.columnEnd;
    if (
      !isSelected &&
      !this.worksheet.workbookState.isAutoFilterHighlighted()
    ) {
      return;
    }
    const outline = this.worksheet.getOutlineRect(
      range,
      topLeftCell,
      bottomRightCell,
    );
    if (!outline) {
      return;
    }
    const ctx = this.worksheet.ctx;
    this.worksheet.clipToCells();
    ctx.strokeStyle = this.worksheet.theme.primaryMain;
    ctx.lineWidth = 1;
    ctx.strokeRect(...outline);
    ctx.restore();
  }
}
