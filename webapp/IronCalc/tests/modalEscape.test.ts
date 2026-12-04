// Escape in a modal dialog (link, sort, prompts): it closes the modal on top
// wherever the focus is, a list of the modal closes first, and the focus goes
// back to the sheet.

import { describe, expect, test, vi } from "vitest";
import {
  escapeClosesModal,
  focusTargetAfterClose,
  type OpenModal,
  registerOpenModal,
} from "../src/components/Modal/modalEscape";

// An element as far as the modal code looks at it
function element(
  matches: (selector: string) => boolean = () => false,
): Element {
  return {
    closest: (selector: string) => (matches(selector) ? ({} as Element) : null),
  } as unknown as Element;
}

function escapeKey(target: Element | null, key = "Escape") {
  return { key, target, stopPropagation: vi.fn() };
}

describe("Escape closes the modal on top", () => {
  test("in a field that stops every key (the link dialog's URL field)", () => {
    const modals: OpenModal[] = [];
    const link = { close: vi.fn() };
    registerOpenModal(link, modals);
    const event = escapeKey(element());
    expect(escapeClosesModal(event, modals)).toBe(true);
    expect(link.close).toHaveBeenCalledOnce();
    // not on to the sheet (cut marker) nor to a dialog around the workbook
    expect(event.stopPropagation).toHaveBeenCalled();
  });

  test("with the focus outside the modal (the sheet, the body)", () => {
    const modals: OpenModal[] = [];
    const sort = { close: vi.fn() };
    registerOpenModal(sort, modals);
    expect(escapeClosesModal(escapeKey(null), modals)).toBe(true);
    expect(sort.close).toHaveBeenCalledOnce();
  });

  test("only the one on top, and the one below after it is gone", () => {
    const modals: OpenModal[] = [];
    const below = { close: vi.fn() };
    const top = { close: vi.fn() };
    registerOpenModal(below, modals);
    const unregisterTop = registerOpenModal(top, modals);
    escapeClosesModal(escapeKey(element()), modals);
    expect(top.close).toHaveBeenCalledOnce();
    expect(below.close).not.toHaveBeenCalled();
    unregisterTop();
    escapeClosesModal(escapeKey(element()), modals);
    expect(below.close).toHaveBeenCalledOnce();
  });

  test("an open list of the modal (the sheet picker) closes itself first", () => {
    const modals: OpenModal[] = [];
    const link = { close: vi.fn() };
    registerOpenModal(link, modals);
    const option = element((selector) => selector.includes('[role="listbox"]'));
    const event = escapeKey(option);
    expect(escapeClosesModal(event, modals)).toBe(false);
    expect(link.close).not.toHaveBeenCalled();
    expect(event.stopPropagation).not.toHaveBeenCalled();
  });

  test("other keys, or no modal open: nothing", () => {
    const modals: OpenModal[] = [];
    expect(escapeClosesModal(escapeKey(element()), modals)).toBe(false);
    const link = { close: vi.fn() };
    registerOpenModal(link, modals);
    expect(escapeClosesModal(escapeKey(element(), "Enter"), modals)).toBe(
      false,
    );
    expect(link.close).not.toHaveBeenCalled();
  });
});

describe("the focus after a modal closes", () => {
  const body = { isConnected: true } as unknown as HTMLElement;
  const ownerDocument = { body } as unknown as Document;
  const sheet = { name: "sheet" } as unknown as HTMLElement;

  function modal(contains: (el: unknown) => boolean): HTMLElement {
    return {
      contains,
      closest: (selector: string) =>
        selector === ".ic-root"
          ? {
              querySelector: (s: string) =>
                s === ".ic-workbook-container" ? sheet : null,
            }
          : null,
    } as unknown as HTMLElement;
  }

  const outside = (isConnected: boolean) =>
    ({ isConnected, ownerDocument }) as unknown as HTMLElement;

  test("back to what had it before (the sheet, when Cmd+K opened the dialog)", () => {
    const previous = outside(true);
    expect(
      focusTargetAfterClose(
        previous,
        modal(() => false),
      ),
    ).toBe(previous);
  });

  test("the modal's own field (autoFocus) is never the way back: the sheet", () => {
    const field = outside(true);
    expect(
      focusTargetAfterClose(
        field,
        modal((el) => el === field),
      ),
    ).toBe(sheet);
  });

  test("a menu item that is gone, or the body: the sheet", () => {
    expect(
      focusTargetAfterClose(
        outside(false),
        modal(() => false),
      ),
    ).toBe(sheet);
    const bodyWithDocument = Object.assign(body, { ownerDocument });
    expect(
      focusTargetAfterClose(
        bodyWithDocument,
        modal(() => false),
      ),
    ).toBe(sheet);
    expect(
      focusTargetAfterClose(
        null,
        modal(() => false),
      ),
    ).toBe(sheet);
  });
});
