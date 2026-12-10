import type { DefinedName, Model } from "@ironcalc/wasm";
import { Check, EyeOff, SquareMousePointer, Tag } from "lucide-react";
import { type ReactNode, useEffect, useId, useState } from "react";
import { useTranslation } from "react-i18next";
import { Button } from "../../Button/Button";
import { IconButton } from "../../Button/IconButton";
import { Checkbox } from "../../Checkbox/Checkbox";
import { Input } from "../../Input/Input";
import { Select } from "../../Select/Select";
import { Textarea } from "../../Textarea/Textarea";
import { Tooltip } from "../../Tooltip/Tooltip";
import { getFullRangeToString } from "../../util";
import "./edit-name-range.css";

export interface SaveError {
  nameError: string;
  formulaError: string;
}

// Excel allows at most 255 characters in a defined name comment
export const MAX_COMMENT_LENGTH = 255;

interface EditNamedRangeProps {
  kindToggle: ReactNode;
  name: string;
  scope: string;
  formula: string;
  comment: string;
  hidden: boolean;
  /** Whether the "Advanced" section (hide this name) is shown */
  showAdvanced: boolean;
  model: Model;
  onSave: (
    name: string,
    scope: string,
    formula: string,
    hidden: boolean,
    comment: string,
  ) => SaveError;
  onCancel: () => void;
  editingDefinedName: DefinedName | null;
}

// HACK: We are using the text structure of the server error
// to add an error here. This is wrong for several reasons:
// 1. There is no i18n
// 2. Server error messages could change with no warning
export function formatOnSaveError(error: string): SaveError {
  if (error.startsWith("Name: ")) {
    return { formulaError: "", nameError: error.slice(6) };
  } else if (error.startsWith("Formula: ")) {
    return { formulaError: error.slice(9), nameError: "" };
  } else if (error.startsWith("Scope: ")) {
    return { formulaError: "", nameError: error.slice(7) };
  }
  // Fallback for other errors
  return { formulaError: error, nameError: "" };
}

const EditNamedRange = ({
  name: initialName,
  scope: initialScope,
  formula: initialFormula,
  comment: initialComment,
  hidden: initialHidden,
  showAdvanced,
  kindToggle,
  onSave,
  onCancel,
  editingDefinedName,
  model,
}: EditNamedRangeProps) => {
  const { t } = useTranslation();
  const getDefaultName = () => {
    if (initialName) {
      return initialName;
    }
    const rangePrefix = t("name_manager_dialog.default_range_prefix");
    let counter = 1;
    let defaultName = `${rangePrefix}${counter}`;
    const worksheets = model.getWorksheetsProperties();
    const scopeIndex = worksheets.findIndex((s) => s.name === initialScope);
    const newScope = scopeIndex >= 0 ? scopeIndex : undefined;
    const definedNameList = model.getDefinedNameList();

    while (
      definedNameList.some(
        (dn) => dn.name === defaultName && dn.scope === newScope,
      )
    ) {
      counter++;
      defaultName = `${rangePrefix}${counter}`;
    }
    return defaultName;
  };

  const [name, setName] = useState(getDefaultName());
  const worksheets = model.getWorksheetsProperties();
  // Track the scope by sheet_id so it survives sheet renames
  const [scopeSheetId, setScopeSheetId] = useState(
    () => worksheets.find((s) => s.name === initialScope)?.sheet_id,
  );
  const scope =
    worksheets.find((s) => s.sheet_id === scopeSheetId)?.name ?? "[Global]";
  const [formula, setFormula] = useState(initialFormula);
  const [comment, setComment] = useState(initialComment);
  const [hidden, setHidden] = useState(initialHidden);
  const [nameError, setNameError] = useState<string>("");
  const [formulaError, setFormulaError] = useState<string>("");

  const isSelected = (value: string) => scope === value;

  const nameId = useId();

  // Validate name (format and duplicates)
  useEffect(() => {
    const timer = setTimeout(() => {
      const worksheets = model.getWorksheetsProperties();
      const scopeIndex = worksheets.findIndex((s) => s.name === scope);
      const newScope = scopeIndex >= 0 ? scopeIndex : null;
      try {
        model.isValidDefinedName(name, newScope, formula);
      } catch (e) {
        const message = (e as Error).message;
        if (editingDefinedName && message.includes("already exists")) {
          // Allow the same name if it's the one being edited
          setNameError("");
          setFormulaError("");
          return;
        }
        const { nameError, formulaError } = formatOnSaveError(message);
        setNameError(nameError);
        setFormulaError(formulaError);
        return;
      }
      setNameError("");
      setFormulaError("");
    }, 300);
    return () => clearTimeout(timer);
  }, [name, scope, formula, model, editingDefinedName]);

  const hasAnyError = nameError !== "" || formulaError !== "";

  const handleSave = () => {
    if (hasAnyError) {
      return;
    }
    const error = onSave(name.trim(), scope, formula, hidden, comment);
    if (error.nameError) {
      setNameError(error.nameError);
    }
    if (error.formulaError) {
      setFormulaError(error.formulaError);
    }
  };

  const handleKeyDown = (e: React.KeyboardEvent) => {
    e.stopPropagation();
    if ((e.metaKey || e.ctrlKey) && e.key === "Enter") {
      e.preventDefault();
      handleSave();
    }
  };

  return (
    // biome-ignore lint/a11y/noStaticElementInteractions: container captures Cmd/Ctrl+Enter shortcut bubbling from child inputs
    <div className="ic-edit-range-container" onKeyDown={handleKeyDown}>
      <div className="ic-edit-range-content-area">
        <div
          className={
            hidden
              ? "ic-edit-range-header-box ic-edit-range-header-box--hidden"
              : "ic-edit-range-header-box"
          }
        >
          <div className="ic-edit-range-header-icon">
            {hidden ? <EyeOff /> : <Tag />}
          </div>
          <span className="ic-edit-range-header-box-text">
            {name || t("name_manager_dialog.new_named_range")}
          </span>
        </div>
        {kindToggle}
        <div className="ic-edit-range-styled-box">
          <Input
            id={nameId}
            autoFocus
            type="text"
            label={t("name_manager_dialog.range_name")}
            placeholder={t("name_manager_dialog.enter_range_name")}
            value={name}
            error={!!nameError}
            helperText={nameError}
            onChange={(e) => setName(e.target.value)}
            onKeyDown={handleKeyDown}
          />
          <Select
            label={t("name_manager_dialog.scope_label")}
            helperText={t("name_manager_dialog.scope_helper")}
            value={scope}
            onChange={(value) =>
              setScopeSheetId(
                worksheets.find((s) => s.name === value)?.sheet_id,
              )
            }
            options={[
              {
                value: "[Global]",
                label: (
                  <>
                    <span
                      className={
                        isSelected("[Global]")
                          ? "ic-edit-range-menu-span ic-edit-range-menu-span--selected"
                          : "ic-edit-range-menu-span"
                      }
                    >
                      {t("name_manager_dialog.workbook")}
                    </span>
                    <span className="ic-edit-range-menu-span-grey">{` ${t(
                      "name_manager_dialog.global",
                    )}`}</span>
                  </>
                ),
                triggerLabel: (
                  <>
                    <span className="ic-edit-range-menu-span">
                      {t("name_manager_dialog.workbook")}
                    </span>
                    <span className="ic-edit-range-menu-span-grey">{` ${t(
                      "name_manager_dialog.global",
                    )}`}</span>
                  </>
                ),
              },
              ...worksheets.map((option) => ({
                value: option.name,
                label: (
                  <span
                    className={
                      isSelected(option.name)
                        ? "ic-edit-range-menu-span ic-edit-range-menu-span--selected"
                        : "ic-edit-range-menu-span"
                    }
                  >
                    {option.name}
                  </span>
                ),
                triggerLabel: <span>{option.name}</span>,
              })),
            ]}
          />
          <Textarea
            label={t("name_manager_dialog.refers_to")}
            placeholder={t("name_manager_dialog.enter_formula")}
            value={formula}
            error={!!formulaError}
            helperText={formulaError || undefined}
            onChange={(e) => {
              setFormula(e.target.value);
              setFormulaError("");
            }}
            onKeyDown={handleKeyDown}
            endAdornment={
              <Tooltip title={t("name_manager_dialog.use_selection")}>
                <IconButton
                  size="sm"
                  variant="secondary"
                  icon={<SquareMousePointer />}
                  aria-label={t("name_manager_dialog.use_selection")}
                  className="ic-edit-range-range-button"
                  onClick={() => {
                    const worksheetNames = model
                      .getWorksheetsProperties()
                      .map((s) => s.name);
                    const selectedView = model.getSelectedView();
                    const formula = getFullRangeToString(
                      selectedView,
                      worksheetNames,
                    );
                    setFormula(formula);
                  }}
                />
              </Tooltip>
            }
          />
          <Textarea
            label={t("name_manager_dialog.comment_label")}
            placeholder={t("name_manager_dialog.enter_comment")}
            value={comment}
            maxLength={MAX_COMMENT_LENGTH}
            onChange={(e) => setComment(e.target.value)}
            onKeyDown={handleKeyDown}
          />
        </div>
        {showAdvanced ? (
          <div className="ic-edit-range-styled-box ic-edit-range-advanced-section">
            <div className="ic-edit-range-section-title">
              {t("name_manager_dialog.advanced")}
            </div>
            <div className="ic-edit-range-hidden-field">
              <Checkbox
                checked={hidden}
                onChange={setHidden}
                label={t("name_manager_dialog.hide_name")}
              />
              <p className="ic-edit-range-hidden-helper">
                {t("name_manager_dialog.hide_name_helper")}
              </p>
            </div>
          </div>
        ) : null}
      </div>
      <div className="ic-edit-range-footer">
        <Button variant="secondary" onClick={onCancel}>
          {t("name_manager_dialog.cancel")}
        </Button>
        <Button
          startIcon={<Check />}
          disabled={hasAnyError}
          onClick={handleSave}
        >
          {t("name_manager_dialog.apply")}
        </Button>
      </div>
    </div>
  );
};

export default EditNamedRange;
