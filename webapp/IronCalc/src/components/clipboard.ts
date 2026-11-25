export const getNewClipboardId = () => new Date().toISOString();
export const CLIPBOARD_ID_SESSION_STORAGE_KEY = "IronCalc-Clipboard";

/** Clipboard text without the differences platforms add: line endings and
 * white space around it */
export function normalizeClipboardText(text: string): string {
  return text.replace(/\r\n?/g, "\n").trim();
}

/**
 * Reads the system clipboard with the async API (needs the permission of
 * the user).
 *
 * By default browsers clean up the HTML they hand out, which can remove
 * the `<style>` element where Excel keeps the formatting of the cells. We
 * ask for the HTML as it is, where the browser supports it; it is only
 * ever parsed into an inert document, never inserted in the page.
 */
export async function readClipboardItems(): Promise<ClipboardItems> {
  const read = navigator.clipboard.read.bind(
    navigator.clipboard,
  ) as (options?: { unsanitized: string[] }) => Promise<ClipboardItems>;
  try {
    return await read({ unsanitized: ["text/html"] });
  } catch (error) {
    if (error instanceof DOMException && error.name === "NotAllowedError") {
      throw error;
    }
    return read();
  }
}
