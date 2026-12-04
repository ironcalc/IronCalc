import type { KeyboardEventHandler, ReactNode, RefObject } from "react";
import { useEffect, useRef, useState } from "react";
import { createAnchoredPortal } from "../createAnchoredPortal";
import { registerOpenModal } from "./modalEscape";

interface ModalDialogProperties {
  modalRef: RefObject<HTMLDivElement | null>;
  titleId: string;
  onClose: () => void;
  onKeyDown: KeyboardEventHandler<HTMLDivElement>;
  className?: string;
  children: ReactNode;
}

export function ModalDialog({
  modalRef,
  titleId,
  onClose,
  onKeyDown,
  className,
  children,
}: ModalDialogProperties) {
  const [portalAnchor, setPortalAnchor] = useState<HTMLSpanElement | null>(
    null,
  );
  // Escape closes the modal wherever the focus is (modalEscape.ts)
  const onCloseRef = useRef(onClose);
  onCloseRef.current = onClose;
  useEffect(() => registerOpenModal({ close: () => onCloseRef.current() }), []);

  return (
    <>
      <span ref={setPortalAnchor} hidden />
      {createAnchoredPortal(
        <div
          className="ic-modal-dialog-backdrop"
          onClick={onClose}
          // HACK: prevents the workbook from stealing focus while the modal is open
          onPointerDown={(event) => event.stopPropagation()}
          role="none"
        >
          <div
            ref={modalRef}
            className={["ic-modal-dialog", className].filter(Boolean).join(" ")}
            onClick={(event) => event.stopPropagation()}
            onKeyDown={onKeyDown}
            role="dialog"
            aria-modal="true"
            aria-labelledby={titleId}
            tabIndex={-1}
          >
            {children}
          </div>
        </div>,
        portalAnchor,
      )}
    </>
  );
}
