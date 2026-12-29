import { createElement, type KeyboardEvent } from "react";
import { renderToString } from "react-dom/server";
import { expect, test, vi } from "vitest";
import useKeyboardNavigation from "../src/components/Workbook/useKeyboardNavigation";

function pressL(keys: Partial<KeyboardEvent>, canEdit = true) {
  const root = { current: {} as HTMLDivElement };
  const onOpenAutoFilter = vi.fn();
  const event = {
    key: "L",
    ctrlKey: true,
    shiftKey: true,
    target: root.current,
    preventDefault: vi.fn(),
    stopPropagation: vi.fn(),
    ...keys,
  };
  let keyboard: ReturnType<typeof useKeyboardNavigation> | undefined;
  const Sheet = () => {
    keyboard = useKeyboardNavigation({
      root,
      canEdit,
      onOpenAutoFilter,
    } as unknown as Parameters<typeof useKeyboardNavigation>[0]);
    return null;
  };
  renderToString(createElement(Sheet));
  keyboard?.onKeyDown(event as KeyboardEvent);
  return { onOpenAutoFilter, event };
}

test("Ctrl+Shift+L and Cmd+Shift+L open the filter drawer", () => {
  for (const keys of [{}, { ctrlKey: false, metaKey: true, key: "l" }]) {
    const { onOpenAutoFilter, event } = pressL(keys);
    expect(onOpenAutoFilter).toHaveBeenCalledOnce();
    expect(event.preventDefault).toHaveBeenCalledOnce();
    expect(event.stopPropagation).toHaveBeenCalledOnce();
  }
});

test("leave other shortcuts, editors and read-only sheets alone", () => {
  for (const { onOpenAutoFilter, event } of [
    pressL({ shiftKey: false, key: "l" }),
    pressL({ altKey: true }),
    pressL({ target: {} as HTMLInputElement }),
    pressL({}, false),
  ]) {
    expect(onOpenAutoFilter).not.toHaveBeenCalled();
    expect(event.preventDefault).not.toHaveBeenCalled();
    expect(event.stopPropagation).not.toHaveBeenCalled();
  }
});
