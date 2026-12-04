import { type KeyboardEvent, type RefObject, useCallback } from "react";

interface Options {
  focusableElements: RefObject<HTMLElement | null>[];
  onConfirm?: () => void;
}

// Escape is not handled here: ModalDialog closes on it (modalEscape.ts)
export function useModalKeyDown({ focusableElements, onConfirm }: Options) {
  const onKeyDown = useCallback(
    (event: KeyboardEvent) => {
      if (event.key === "Enter" && (event.metaKey || event.ctrlKey)) {
        event.preventDefault();
        onConfirm?.();
        return;
      }

      if (event.key === "Tab") {
        const firstEl = focusableElements[0]?.current;
        const lastEl = focusableElements[focusableElements.length - 1]?.current;
        if (!firstEl || !lastEl) {
          return;
        }

        if (event.shiftKey) {
          if (document.activeElement === firstEl) {
            event.preventDefault();
            lastEl.focus();
          }
        } else if (document.activeElement === lastEl) {
          event.preventDefault();
          firstEl.focus();
        }
      }
    },
    [focusableElements, onConfirm],
  );

  return { onKeyDown };
}
