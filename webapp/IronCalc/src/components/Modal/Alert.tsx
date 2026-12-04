import "./modal-dialog.css";
import { X } from "lucide-react";
import { type ReactNode, useId, useRef } from "react";
import { useTranslation } from "react-i18next";
import { Button } from "../Button/Button";
import { IconButton } from "../Button/IconButton";
import { ModalDialog } from "./ModalDialog";
import { useModalFocus } from "./useModalFocus";
import { useModalKeyDown } from "./useModalKeyDown";

export interface AlertProperties {
  open: boolean;
  onClose: () => void;
  title: string;
  message: ReactNode;
  confirmLabel?: string;
  closeLabel?: string;
}

export function Alert({
  open,
  onClose,
  title,
  message,
  confirmLabel = "OK",
  closeLabel,
}: AlertProperties) {
  const { t } = useTranslation();
  const modalId = useId();
  const titleId = `${modalId}-title`;
  const { modalRef, restoreFocus } = useModalFocus(open);
  const closeButtonRef = useRef<HTMLButtonElement>(null);
  const confirmButtonRef = useRef<HTMLButtonElement>(null);

  const closeModal = (): void => {
    onClose();
    restoreFocus();
  };

  const { onKeyDown } = useModalKeyDown({
    focusableElements: [closeButtonRef, confirmButtonRef],
    onClose: closeModal,
    onConfirm: closeModal,
  });

  if (!open) {
    return null;
  }

  return (
    <ModalDialog
      modalRef={modalRef}
      titleId={titleId}
      onClose={closeModal}
      onKeyDown={onKeyDown}
    >
      <div className="ic-modal-dialog-header">
        <h2 id={titleId}>{title}</h2>
        <IconButton
          ref={closeButtonRef}
          icon={<X />}
          aria-label={closeLabel ?? t("common.close")}
          onClick={closeModal}
        />
      </div>
      <div className="ic-modal-dialog-body">
        {typeof message === "string" ? <p>{message}</p> : message}
      </div>
      <div className="ic-modal-dialog-footer">
        <Button ref={confirmButtonRef} size="md" onClick={closeModal} autoFocus>
          {confirmLabel}
        </Button>
      </div>
    </ModalDialog>
  );
}

Alert.displayName = "Alert";
