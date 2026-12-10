import { useTranslation } from "react-i18next";
import { Confirm } from "../Modal";

interface SheetDeleteModalProps {
  open: boolean;
  onClose: () => void;
  onDelete: () => void;
  sheetName: string;
  localFunctions: string[];
}

function SheetDeleteModal({
  open,
  onClose,
  onDelete,
  sheetName,
  localFunctions,
}: SheetDeleteModalProps) {
  const { t } = useTranslation();
  let message = t("sheet_delete.message", { sheetName });
  if (localFunctions.length > 0) {
    const names = localFunctions.join(", ");
    message += ` ${t("sheet_delete.local_functions", { names })}`;
  }

  return (
    <Confirm
      open={open}
      onClose={onClose}
      onConfirm={onDelete}
      title={t("sheet_delete.title")}
      message={message}
      confirmLabel={t("sheet_delete.confirm")}
      cancelLabel={t("sheet_delete.cancel")}
      variant="destructive"
    />
  );
}

export default SheetDeleteModal;
