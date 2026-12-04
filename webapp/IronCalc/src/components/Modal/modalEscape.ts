// Escape closes the topmost modal dialog, wherever the focus is.
//
// The dialog's own onKeyDown is not enough: the fields in it stop every key
// from reaching the sheet (Input, the link dialog's stopEditorKeys), so
// Escape in a field never got to the dialog, and with the focus outside the
// dialog (the sheet after a redraw, the body after a removed element) it
// never got there either. The modal stayed open with its backdrop over the
// sheet, and the next click went to the backdrop. Like Radix, a single
// capture listener on the document takes Escape for the modal on top.

/** An open modal: closing it (and restoring the focus) is its own business */
export interface OpenModal {
  close: () => void;
}

/** Where the focus may be and still be the modal's own popup */
const OWN_POPUP_SELECTOR =
  '[role="listbox"], [role="menu"], [role="combobox"][aria-expanded="true"]';

const openModals: OpenModal[] = [];

function onDocumentKeyDown(event: KeyboardEvent): void {
  escapeClosesModal(event, openModals);
}

/**
 * Escape and a modal open: the topmost one closes and the key goes no
 * further (not to the sheet, which would clear its cut marker, nor to a host
 * dialog around the workbook). A list or menu of the modal that has the focus
 * (the sheet picker in the link dialog) closes itself first. Returns whether
 * a modal took the key.
 */
export function escapeClosesModal(
  event: Pick<KeyboardEvent, "key" | "target" | "stopPropagation">,
  modals: OpenModal[],
): boolean {
  if (event.key !== "Escape") {
    return false;
  }
  const top = modals[modals.length - 1];
  if (!top) {
    return false;
  }
  const target = event.target as Element | null;
  if (target && typeof target.closest === "function") {
    if (target.closest(OWN_POPUP_SELECTOR)) {
      return false;
    }
  }
  event.stopPropagation();
  top.close();
  return true;
}

/**
 * Registers an open modal (the last one opened is on top) and returns the
 * function that unregisters it. `modals` is for tests: the shared list also
 * holds the document listener while it is not empty.
 */
export function registerOpenModal(
  modal: OpenModal,
  modals: OpenModal[] = openModals,
): () => void {
  const shared = modals === openModals && typeof document !== "undefined";
  if (shared && modals.length === 0) {
    document.addEventListener("keydown", onDocumentKeyDown, true);
  }
  modals.push(modal);
  return () => {
    const index = modals.lastIndexOf(modal);
    if (index >= 0) {
      modals.splice(index, 1);
    }
    if (shared && modals.length === 0) {
      document.removeEventListener("keydown", onDocumentKeyDown, true);
    }
  };
}

/**
 * Where the focus goes when a modal closes: back where it was before the
 * modal opened, unless that element is gone, is the body or is inside the
 * modal itself; then to the sheet the modal belongs to. The sheet is the
 * workbook container in the modal's `.ic-root` (modals are portaled there).
 */
export function focusTargetAfterClose(
  previous: HTMLElement | null,
  modal: HTMLElement | null,
): HTMLElement | null {
  if (
    previous?.isConnected &&
    previous !== previous.ownerDocument?.body &&
    !modal?.contains(previous)
  ) {
    return previous;
  }
  return (
    modal
      ?.closest(".ic-root")
      ?.querySelector<HTMLElement>(".ic-workbook-container") ?? null
  );
}
