import type { Clipboard, Model } from "@ironcalc/wasm";
import { type HtmlCell, tableToHtml } from "./toHtml";

// Links other applications can follow
const EXPORTED_LINK = /^(https?:|ftps?:|mailto:)/i;

/**
 * The `text/html` flavour of the clipboard for the range that
 * `model.copyToClipboard()` just copied from `sheet`: the displayed values
 * of the cells with their formatting, links, merged cells and sizes.
 */
export function clipboardToHtml(
  model: Model,
  sheet: number,
  clipboard: Clipboard,
): string {
  const [rowStart, columnStart] = clipboard.range;
  let [, , rowEnd, columnEnd] = clipboard.range;

  // The merged cells that start in the range. The copied range stops at the
  // last cell with content, so a merged cell can stick out of it: it is
  // copied whole and the table grows to hold it.
  const merges = [];
  for (const merge of model.getMergedCells(sheet)) {
    if (
      merge.row < rowStart ||
      merge.row > clipboard.range[2] ||
      merge.column < columnStart ||
      merge.column > clipboard.range[3]
    ) {
      continue;
    }
    merges.push({
      row: merge.row - rowStart,
      column: merge.column - columnStart,
      width: merge.width,
      height: merge.height,
    });
    rowEnd = Math.max(rowEnd, merge.row + merge.height - 1);
    columnEnd = Math.max(columnEnd, merge.column + merge.width - 1);
  }

  const rows: HtmlCell[][] = [];
  const rowHeights: number[] = [];
  const columnWidths: number[] = [];
  for (let column = columnStart; column <= columnEnd; column += 1) {
    columnWidths.push(model.getColumnWidth(sheet, column));
  }
  for (let row = rowStart; row <= rowEnd; row += 1) {
    rowHeights.push(model.getRowHeight(sheet, row));
    const cells: HtmlCell[] = [];
    for (let column = columnStart; column <= columnEnd; column += 1) {
      const cell = clipboard.data.get(row)?.get(column);
      const link = cell?.link;
      cells.push({
        text: model.getFormattedCellValue(sheet, row, column),
        // a cell the table grew to has no entry in the clipboard
        style: cell?.style ?? model.getCellStyle(sheet, row, column).style,
        link:
          link?.type === "External" && EXPORTED_LINK.test(link.target)
            ? link.target
            : undefined,
      });
    }
    rows.push(cells);
  }

  return tableToHtml({
    rows,
    merges,
    columnWidths,
    rowHeights,
    resolveColor: (color) => model.resolveColor(color),
  });
}
