import type { ExternalClipboard } from "@ironcalc/wasm";
import { parseHtmlTable } from "./parseHtmlTable";

/**
 * Converts the `text/html` flavour of the clipboard into what
 * `Model.pasteExternalClipboard` takes. Returns `null` if the HTML is not a
 * table of cells, in which case the plain text should be pasted instead.
 *
 * Column widths and row heights are not part of a normal paste.
 */
export function externalClipboardFromHtml(
  html: string,
): ExternalClipboard | null {
  let table: ReturnType<typeof parseHtmlTable>;
  try {
    table = parseHtmlTable(html);
  } catch {
    return null;
  }
  if (!table || table.width === 0 || table.height === 0) {
    return null;
  }
  return {
    width: table.width,
    height: table.height,
    cells: table.cells,
    merges: table.merges,
  };
}
