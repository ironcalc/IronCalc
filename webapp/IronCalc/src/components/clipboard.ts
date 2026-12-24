import type { Model } from "@ironcalc/wasm";

export const getNewClipboardId = () => new Date().toISOString();
export const CLIPBOARD_ID_SESSION_STORAGE_KEY = "IronCalc-Clipboard";

// Tells a paste whether the clipboard was copied from this same model. The id
// must be unique across tabs too, since the clipboard is shared between them.
const workbookIds = new WeakMap<Model, string>();
export const getWorkbookId = (model: Model) => {
  let id = workbookIds.get(model);
  if (!id) {
    id = `${Date.now()}-${Math.random()}`;
    workbookIds.set(model, id);
  }
  return id;
};
