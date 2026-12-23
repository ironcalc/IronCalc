import type {
  AutoFilter,
  Filter,
  FilterColumn,
  FilterValue,
  Model,
} from "@ironcalc/wasm";
import { columnNameFromNumber } from "@ironcalc/wasm";
import {
  ArrowDownAZ,
  ArrowUpAZ,
  Check,
  EyeOff,
  PackageOpen,
  PencilLine,
  Plus,
  RefreshCcw,
  Search,
  SquareMousePointer,
  Trash2,
  X,
} from "lucide-react";
import {
  Fragment,
  type KeyboardEvent,
  useEffect,
  useRef,
  useState,
} from "react";
import { useTranslation } from "react-i18next";
import { Button } from "../../Button/Button";
import { IconButton } from "../../Button/IconButton";
import { Checkbox } from "../../Checkbox/Checkbox";
import { Input } from "../../Input/Input";
import { Select } from "../../Select/Select";
import { ToggleButton } from "../../ToggleButton/ToggleButton";
import { Tooltip } from "../../Tooltip/Tooltip";
import {
  addCondition,
  CONDITION_TYPES,
  type ConditionOperator,
  type ConditionType,
  conditionNeedsValue,
  conditionOperators,
  coveredHeaderColumns,
  dropMissingValues,
  filterOfAllValues,
  filterRangeToString,
  fromUiCondition,
  guessFilterRange,
  isConditionComplete,
  isConditionInvalid,
  listColumnValues,
  MAX_CONDITIONS,
  type NumberFormatter,
  type NumberParser,
  parseFilterRange,
  searchValues,
  tickValues,
  toUiCondition,
  type UiCondition,
  type ValuesFilter,
  withConditionType,
} from "./autoFilterUtil";
import "./auto-filter.css";

// The column pickers do not list more columns than this
const MAX_LISTED_COLUMNS = 500;
// The summary of a values filter does not name more values than this
const MAX_SUMMARY_VALUES = 20;

// The conditions are kept as the user picked them: the ones of the model cannot
// tell "equals" with nothing typed yet from "is blank"
interface EditedConditions {
  type: "Custom";
  and: boolean;
  conditions: UiCondition[];
}

interface EditedColumn {
  column: number;
  filter: ValuesFilter | EditedConditions;
  // What is typed in the search of the values
  search?: string;
}

/** Whether all the conditions that need a value have one, and it is a number
 *  or a date in the ones that need one */
const isComplete = (
  filter: EditedColumn["filter"],
  parseNumber: NumberParser,
): boolean =>
  filter.type === "Values" ||
  filter.conditions.every((c) => isConditionComplete(c, parseNumber));

/** The filter of a column while it is being edited. Nothing changes in the
 *  sheet until it is applied. */
interface FilterEdit {
  sheet: number;
  // The column of the filter that is being edited, `null` if it is a new one
  original: number | null;
  column: EditedColumn;
}

interface AutoFilterPanelProps {
  onClose: () => void;
  model: Model;
  onUpdate: () => void;
  // The column of the autofilter (the first one is 0) whose header button
  // was clicked: its filter, if it has one, is scrolled into view and
  // highlighted. The id changes with every click.
  focus?: { column: number; id: number } | null;
}

/** A text input that reports its value when the user is done with it:
 *  on Enter or when it loses the focus. */
const CommitInput = ({
  value,
  onCommit,
  ...rest
}: {
  value: string;
  onCommit: (value: string) => void;
  label?: string;
  placeholder?: string;
  "aria-label"?: string;
  error?: boolean;
  helperText?: string;
  endAdornment?: React.ReactNode;
}) => {
  const [text, setText] = useState(value);
  useEffect(() => {
    setText(value);
  }, [value]);
  const commit = () => {
    if (text !== value) {
      onCommit(text);
    }
  };
  return (
    <Input
      type="text"
      value={text}
      onChange={(e) => setText(e.target.value)}
      onBlur={commit}
      onKeyDown={(e: KeyboardEvent<HTMLInputElement>) => {
        if (e.key === "Enter") {
          commit();
        }
        // The sheet must not see the keys typed here
        e.stopPropagation();
      }}
      {...rest}
    />
  );
};

const AutoFilterPanel = ({
  onClose,
  model,
  onUpdate,
  focus = null,
}: AutoFilterPanelProps) => {
  const { t } = useTranslation();
  const sheet = model.getSelectedSheet();
  const autoFilter = model.getAutoFilter(sheet) ?? null;
  const range = autoFilter ? parseFilterRange(autoFilter.range) : null;

  const [draft, setDraft] = useState<FilterEdit | null>(null);
  const [error, setError] = useState("");
  const [rangeError, setRangeError] = useState("");

  // The cards of the filters by column, and the column that is highlighted
  const cards = useRef(new Map<number, HTMLDivElement>());
  const [highlighted, setHighlighted] = useState<number | null>(null);
  const focusId = focus?.id;
  const focusColumn = focus?.column;
  // biome-ignore lint/correctness/useExhaustiveDependencies: a click on the same button (a new id) runs it again
  useEffect(() => {
    if (focusColumn === undefined) {
      return;
    }
    const card = cards.current.get(focusColumn);
    if (!card) {
      return;
    }
    card.scrollIntoView?.({ block: "nearest" });
    setHighlighted(focusColumn);
    const timer = setTimeout(() => setHighlighted(null), 1500);
    return () => clearTimeout(timer);
  }, [focusId, focusColumn]);

  const errorMessage = (e: unknown): string =>
    e instanceof Error ? e.message : `${e}`;

  /** Sets the autofilter, which applies it */
  const save = (next: AutoFilter): boolean => {
    try {
      model.setAutoFilter(sheet, next);
    } catch (e) {
      setError(errorMessage(e));
      return false;
    }
    setError("");
    onUpdate();
    return true;
  };

  const header = (
    <div className="ic-auto-filter-header">
      <div className="ic-auto-filter-header-title">
        {t("auto_filter.title")}
      </div>
      <Tooltip title={t("right_drawer.close")}>
        <IconButton
          icon={<X />}
          onClick={onClose}
          aria-label={t("right_drawer.close")}
        />
      </Tooltip>
    </div>
  );

  // There is no filter in the sheet: offer to create one from the selection
  if (!autoFilter || !range) {
    const create = () => {
      if (save({ range: guessFilterRange(model), columns: [] })) {
        setRangeError("");
        setDraft(null);
      }
    };
    return (
      <div className="ic-auto-filter-container">
        {header}
        <div className="ic-auto-filter-content">
          <div className="ic-auto-filter-empty">
            <div className="ic-auto-filter-empty-icon">
              <PackageOpen />
            </div>
            {t("auto_filter.empty_message1")}
            <br />
            {t("auto_filter.empty_message2")}
          </div>
        </div>
        {error ? (
          <div className="ic-auto-filter-error" role="alert">
            {error}
          </div>
        ) : null}
        <div className="ic-auto-filter-footer ic-auto-filter-footer-end">
          <Button startIcon={<Plus />} onClick={create}>
            {t("auto_filter.create")}
          </Button>
        </div>
      </div>
    );
  }

  const width = range.columnEnd - range.columnStart + 1;
  const columnLabel = (offset: number): string => {
    const column = range.columnStart + offset;
    const text = model.getFormattedCellValue(sheet, range.rowStart, column);
    return (
      text || t("auto_filter.column", { letter: columnNameFromNumber(column) })
    );
  };
  // A merged cell of the header stands for its first column: the other
  // columns it covers are not offered
  const coveredColumns = coveredHeaderColumns(
    range,
    model.getMergedCells(sheet),
  );
  const columnOffsets = Array.from(
    { length: Math.min(width, MAX_LISTED_COLUMNS) },
    (_, offset) => offset,
  ).filter((offset) => !coveredColumns.has(offset));
  // The sort column stays listed, whatever it is
  const sortColumn = autoFilter.sort?.column;
  const sortOffsets =
    sortColumn === undefined || columnOffsets.includes(sortColumn)
      ? columnOffsets
      : [...columnOffsets, sortColumn].sort((a, b) => a - b);
  const filteredColumns = new Set(autoFilter.columns.map((c) => c.column));
  const freeColumns = columnOffsets.filter((c) => !filteredColumns.has(c));

  const changeRange = (text: string) => {
    const parsed = parseFilterRange(text);
    if (!parsed) {
      setRangeError(t("auto_filter.invalid_range"));
      return;
    }
    setRangeError("");
    // Filters and sort beyond the new width do not survive
    const newWidth = parsed.columnEnd - parsed.columnStart + 1;
    setDraft(null);
    save({
      range: filterRangeToString(parsed),
      sort:
        autoFilter.sort && autoFilter.sort.column < newWidth
          ? autoFilter.sort
          : null,
      columns: autoFilter.columns.filter((c) => c.column < newWidth),
    });
  };

  const selectionAsRange = (): string => {
    const [rowStart, columnStart, rowEnd, columnEnd] =
      model.getSelectedView().range;
    return filterRangeToString({
      rowStart: Math.min(rowStart, rowEnd),
      columnStart: Math.min(columnStart, columnEnd),
      rowEnd: Math.max(rowStart, rowEnd),
      columnEnd: Math.max(columnStart, columnEnd),
    });
  };

  // The filter that is being edited, if any. Its column might be gone if the
  // range changed meanwhile (an undo, for instance)
  const editing =
    draft && draft.sheet === sheet && draft.column.column < width
      ? draft
      : null;

  const setDraftColumn = (column: EditedColumn) => {
    if (editing) {
      setDraft({ ...editing, column });
    }
  };

  const setDraftFilter = (filter: EditedColumn["filter"]) => {
    if (editing) {
      setDraftColumn({ ...editing.column, filter });
    }
  };

  const columnValues = (offset: number) =>
    model.getAutoFilterColumnValues(sheet, offset);

  // The numbers and the dates of the conditions are typed and shown in the
  // locale of the workbook
  const parseNumber: NumberParser = (text) => model.parseAutoFilterNumber(text);
  const numberFormatter: NumberFormatter = {
    number: (value) => model.formatAutoFilterNumber(value),
    date: (value) => model.formatAutoFilterDate(value),
  };

  /** A filter that shows every row: all the values of the column are ticked */
  const allValuesFilter = (offset: number): ValuesFilter =>
    filterOfAllValues(columnValues(offset));

  /** Stores the filter that is being edited, and that applies it */
  const applyDraft = () => {
    // Enter applies the filter too, when the button is disabled
    if (!editing || !isComplete(editing.column.filter, parseNumber)) {
      return;
    }
    const { original, column } = editing;
    let { filter } = column;
    if (filter.type === "Values") {
      filter = dropMissingValues(filter, columnValues(column.column));
    }
    const next: FilterColumn = {
      column: column.column,
      filter:
        filter.type === "Values"
          ? filter
          : {
              ...filter,
              conditions: filter.conditions
                .map((c) => fromUiCondition(c, parseNumber))
                .filter((c) => c !== null),
            },
    };
    const isNew = !autoFilter.columns.some((c) => c.column === original);
    const columns = isNew
      ? [...autoFilter.columns, next]
      : autoFilter.columns.map((c) => (c.column === original ? next : c));
    if (save({ ...autoFilter, columns })) {
      setDraft(null);
    }
  };

  const reapply = () => {
    try {
      model.applyAutoFilter(sheet);
    } catch (e) {
      setError(errorMessage(e));
      return;
    }
    setError("");
    onUpdate();
  };

  const remove = () => {
    try {
      model.deleteAutoFilter(sheet);
    } catch (e) {
      setError(errorMessage(e));
      return;
    }
    setError("");
    setDraft(null);
    onUpdate();
    onClose();
  };

  const renderValues = (column: EditedColumn, filter: ValuesFilter) => {
    const all = columnValues(column.column);
    if (all.length === 0) {
      return (
        <div className="ic-auto-filter-values ic-auto-filter-values-empty">
          {t("auto_filter.column_empty")}
        </div>
      );
    }
    const search = column.search ?? "";
    const matches = searchValues(all, search, t("auto_filter.blanks"));
    const { values, blanks, truncated } = listColumnValues(matches);
    const ticked = new Set(filter.values.map((v) => v.toLowerCase()));
    const tick = (changed: FilterValue[], checked: boolean) =>
      setDraftFilter(tickValues(filter, changed, checked));
    // A ticked value whose rows are all hidden, by other filters or by hand,
    // is grayed out
    const label = (text: string, grayed: boolean, className?: string) =>
      grayed ? (
        <span
          className={`ic-auto-filter-value-hidden ${className ?? ""}`}
          title={t("auto_filter.value_hidden")}
        >
          {text}
          <EyeOff aria-label={t("auto_filter.value_hidden")} />
        </span>
      ) : (
        <span className={className}>{text}</span>
      );
    return (
      <div className="ic-auto-filter-values">
        <Input
          type="text"
          value={search}
          onChange={(e) =>
            setDraftColumn({ ...column, search: e.target.value })
          }
          placeholder={t("auto_filter.search_placeholder")}
          aria-label={t("auto_filter.search_placeholder")}
          startAdornment={<Search />}
        />
        <div className="ic-auto-filter-values-list">
          {matches.length === 0 ? (
            <div className="ic-auto-filter-note">
              {t("auto_filter.no_search_results")}
            </div>
          ) : null}
          {blanks ? (
            <Checkbox
              checked={filter.blanks}
              onChange={(checked) => tick([blanks], checked)}
              label={label(
                t("auto_filter.blanks"),
                filter.blanks && blanks.hidden,
                "ic-auto-filter-blanks",
              )}
            />
          ) : null}
          {values.map((filterValue) => {
            const { value, hidden } = filterValue;
            const checked = ticked.has(value.toLowerCase());
            return (
              <Checkbox
                key={value.toLowerCase()}
                checked={checked}
                onChange={(next) => tick([filterValue], next)}
                label={label(value, checked && hidden)}
              />
            );
          })}
          {truncated ? (
            <div className="ic-auto-filter-note">
              {t("auto_filter.values_truncated")}
            </div>
          ) : null}
        </div>
        <div className="ic-auto-filter-values-actions">
          <Button
            size="sm"
            variant="ghost"
            disabled={matches.length === 0}
            onClick={() => tick(matches, true)}
          >
            {t("auto_filter.select_all")}
          </Button>
          <Button
            size="sm"
            variant="ghost"
            disabled={matches.length === 0}
            onClick={() => tick(matches, false)}
          >
            {t("auto_filter.clear")}
          </Button>
        </div>
      </div>
    );
  };

  const renderConditions = (filter: EditedConditions) => {
    const { conditions } = filter;
    const setConditions = (next: UiCondition[]) =>
      setDraftFilter({ ...filter, conditions: next });
    const setCondition = (index: number, condition: UiCondition) =>
      setConditions(conditions.map((c, i) => (i === index ? condition : c)));
    const typeOptions = CONDITION_TYPES.map((type) => ({
      value: type as string,
      label: t(`auto_filter.type_${type}`),
    }));
    return (
      <div
        className={
          conditions.length > 1
            ? "ic-auto-filter-conditions ic-auto-filter-conditions-joined"
            : "ic-auto-filter-conditions"
        }
      >
        {conditions.map((condition, conditionIndex) => (
          // biome-ignore lint/suspicious/noArrayIndexKey: conditions have no identity other than their position
          <Fragment key={conditionIndex}>
            {conditionIndex > 0 ? (
              <div className="ic-auto-filter-conditions-join">
                <ToggleButton
                  size="xs"
                  value={filter.and ? "and" : "or"}
                  options={[
                    { value: "and", label: t("auto_filter.match_and") },
                    { value: "or", label: t("auto_filter.match_or") },
                  ]}
                  onChange={(value) =>
                    setDraftFilter({ ...filter, and: value === "and" })
                  }
                />
              </div>
            ) : null}
            <div className="ic-auto-filter-condition">
              <div className="ic-auto-filter-condition-row">
                <Select
                  value={condition.type}
                  options={typeOptions}
                  onChange={(type) =>
                    setCondition(
                      conditionIndex,
                      withConditionType(condition, type as ConditionType),
                    )
                  }
                />
                {conditionNeedsValue(condition.type) ? (
                  <Select
                    value={condition.operator}
                    options={conditionOperators(condition.type).map(
                      (operator) => ({
                        value: operator as string,
                        label: t(`auto_filter.op_${operator}`),
                      }),
                    )}
                    onChange={(operator) =>
                      setCondition(conditionIndex, {
                        ...condition,
                        operator: operator as ConditionOperator,
                      })
                    }
                  />
                ) : (
                  <div className="ic-auto-filter-condition-spacer" />
                )}
                {conditions.length > 1 ? (
                  <Tooltip title={t("auto_filter.remove_condition")}>
                    <IconButton
                      size="md"
                      variant="ghost"
                      icon={<X />}
                      aria-label={t("auto_filter.remove_condition")}
                      onClick={() =>
                        setConditions(
                          conditions.filter((_, i) => i !== conditionIndex),
                        )
                      }
                    />
                  </Tooltip>
                ) : null}
              </div>
              {conditionNeedsValue(condition.type) ? (
                <Input
                  type="text"
                  value={condition.value}
                  aria-label={t("auto_filter.value")}
                  placeholder={t("auto_filter.value")}
                  error={isConditionInvalid(condition, parseNumber)}
                  helperText={
                    isConditionInvalid(condition, parseNumber)
                      ? t(
                          condition.type === "date"
                            ? "auto_filter.invalid_date"
                            : "auto_filter.invalid_number",
                        )
                      : undefined
                  }
                  onChange={(e) =>
                    setCondition(conditionIndex, {
                      ...condition,
                      value: e.target.value,
                    })
                  }
                  onKeyDown={(e: KeyboardEvent<HTMLInputElement>) => {
                    if (e.key === "Enter") {
                      applyDraft();
                    }
                    // The sheet must not see the keys typed here
                    e.stopPropagation();
                  }}
                />
              ) : null}
            </div>
          </Fragment>
        ))}
      </div>
    );
  };

  const cardProps = (column: number) => ({
    className:
      highlighted === column
        ? "ic-auto-filter-card ic-auto-filter-card--highlighted"
        : "ic-auto-filter-card",
    ref: (element: HTMLDivElement | null) => {
      if (element) {
        cards.current.set(column, element);
      } else {
        cards.current.delete(column);
      }
    },
  });

  /** What a filter does, in a few words */
  const summary = (filter: Filter): string => {
    if (filter.type === "Values") {
      const names = filter.values.slice(0, MAX_SUMMARY_VALUES);
      if (filter.blanks) {
        names.unshift(t("auto_filter.blanks"));
      }
      if (filter.values.length > MAX_SUMMARY_VALUES) {
        names.push("…");
      }
      return names.length > 0 ? names.join(", ") : t("auto_filter.no_values");
    }
    return filter.conditions
      .map((c) => toUiCondition(c, numberFormatter))
      .map(({ type, operator, value }) =>
        conditionNeedsValue(type)
          ? `${t(`auto_filter.op_${operator}`)} ${value}`.trim()
          : t(`auto_filter.type_${type}`),
      )
      .join(
        ` ${t(filter.and ? "auto_filter.summary_and" : "auto_filter.summary_or")} `,
      );
  };

  /** A filter that is applied: what it does and the buttons to change it */
  const renderFilter = (column: FilterColumn) => {
    const { className, ref } = cardProps(column.column);
    return (
      <div
        key={column.column}
        className={`${className} ic-auto-filter-item`}
        ref={ref}
      >
        <div className="ic-auto-filter-item-text">
          <div className="ic-auto-filter-card-title">
            {columnLabel(column.column)}
          </div>
          <div className="ic-auto-filter-card-summary">
            {summary(column.filter)}
          </div>
        </div>
        <div className="ic-auto-filter-item-actions">
          <Tooltip title={t("auto_filter.edit_filter")}>
            <IconButton
              icon={<PencilLine />}
              aria-label={t("auto_filter.edit_filter")}
              disabled={editing !== null}
              onClick={() =>
                setDraft({
                  sheet,
                  original: column.column,
                  column: {
                    column: column.column,
                    filter:
                      column.filter.type === "Values"
                        ? column.filter
                        : {
                            ...column.filter,
                            conditions: column.filter.conditions.map((c) =>
                              toUiCondition(c, numberFormatter),
                            ),
                          },
                  },
                })
              }
            />
          </Tooltip>
          <Tooltip title={t("auto_filter.remove_filter")}>
            <IconButton
              icon={<Trash2 />}
              aria-label={t("auto_filter.remove_filter")}
              disabled={editing !== null}
              onClick={() =>
                save({
                  ...autoFilter,
                  columns: autoFilter.columns.filter(
                    (c) => c.column !== column.column,
                  ),
                })
              }
            />
          </Tooltip>
        </div>
      </div>
    );
  };

  /** The filter that is being edited */
  const renderEditor = ({ original, column }: FilterEdit) => {
    const { filter } = column;
    // This column and the ones without a filter
    const options = columnOffsets
      .filter(
        (c) => c === column.column || c === original || !filteredColumns.has(c),
      )
      .map((c) => ({ value: `${c}`, label: columnLabel(c) }));
    if (!options.some((o) => o.value === `${column.column}`)) {
      options.push({
        value: `${column.column}`,
        label: columnLabel(column.column),
      });
    }
    return (
      <div key={`editing-${original}`} {...cardProps(column.column)}>
        <Select
          value={`${column.column}`}
          options={options}
          onChange={(value) => {
            const offset = Number(value);
            setDraftColumn({
              column: offset,
              // The ticked values belong to the old column
              filter:
                filter.type === "Values" ? allValuesFilter(offset) : filter,
            });
          }}
        />
        <ToggleButton
          size="md"
          fullWidth
          value={filter.type}
          options={[
            { value: "Values", label: t("auto_filter.by_values") },
            { value: "Custom", label: t("auto_filter.by_condition") },
          ]}
          onChange={(type) => {
            if (type === filter.type) {
              return;
            }
            setDraftColumn({
              column: column.column,
              filter:
                type === "Values"
                  ? allValuesFilter(column.column)
                  : {
                      type: "Custom",
                      and: true,
                      conditions: addCondition([]),
                    },
            });
          }}
        />
        {filter.type === "Values"
          ? renderValues(column, filter)
          : renderConditions(filter)}
        {filter.type === "Custom" &&
        filter.conditions.length < MAX_CONDITIONS ? (
          <Button
            size="sm"
            variant="ghost"
            startIcon={<Plus />}
            className="ic-auto-filter-add-condition"
            onClick={() =>
              setDraftFilter({
                ...filter,
                conditions: addCondition(filter.conditions),
              })
            }
          >
            {t("auto_filter.add_condition")}
          </Button>
        ) : null}
        <div className="ic-auto-filter-card-footer">
          <Button size="sm" variant="secondary" onClick={() => setDraft(null)}>
            {t("auto_filter.cancel")}
          </Button>
          <Button
            size="sm"
            startIcon={<Check />}
            disabled={!isComplete(filter, parseNumber)}
            onClick={applyDraft}
          >
            {t("auto_filter.apply")}
          </Button>
        </div>
      </div>
    );
  };

  const sort = autoFilter.sort ?? null;

  return (
    <div className="ic-auto-filter-container">
      {header}
      <div className="ic-auto-filter-content">
        <div className="ic-auto-filter-section">
          <div className="ic-auto-filter-section-title">
            {t("auto_filter.range")}
          </div>
          <CommitInput
            aria-label={t("auto_filter.range")}
            placeholder={t("auto_filter.range_placeholder")}
            value={autoFilter.range}
            error={!!rangeError}
            helperText={rangeError || t("auto_filter.range_helper")}
            onCommit={changeRange}
            endAdornment={
              <Tooltip title={t("auto_filter.use_selection")}>
                <IconButton
                  size="sm"
                  variant="secondary"
                  icon={<SquareMousePointer />}
                  aria-label={t("auto_filter.use_selection")}
                  className="ic-auto-filter-range-button"
                  onClick={() => changeRange(selectionAsRange())}
                />
              </Tooltip>
            }
          />
        </div>

        <div className="ic-auto-filter-section">
          <div className="ic-auto-filter-section-title">
            {t("auto_filter.sort_by")}
          </div>
          <div className="ic-auto-filter-sort">
            <Select
              value={sort ? `${sort.column}` : "none"}
              options={[
                { value: "none", label: t("auto_filter.sort_none") },
                ...sortOffsets.map((c) => ({
                  value: `${c}`,
                  label: columnLabel(c),
                })),
              ]}
              onChange={(value) =>
                save({
                  ...autoFilter,
                  sort:
                    value === "none"
                      ? null
                      : {
                          column: Number(value),
                          descending: sort?.descending ?? false,
                        },
                })
              }
            />
            <ToggleButton
              size="md"
              disabled={!sort}
              value={sort?.descending ? "descending" : "ascending"}
              options={[
                {
                  value: "ascending",
                  icon: <ArrowUpAZ />,
                  "aria-label": t("auto_filter.sort_ascending"),
                },
                {
                  value: "descending",
                  icon: <ArrowDownAZ />,
                  "aria-label": t("auto_filter.sort_descending"),
                },
              ]}
              onChange={(value) => {
                if (sort) {
                  save({
                    ...autoFilter,
                    sort: { ...sort, descending: value === "descending" },
                  });
                }
              }}
            />
          </div>
        </div>

        <div className="ic-auto-filter-section ic-auto-filter-section-filters">
          <div className="ic-auto-filter-section-header">
            <div className="ic-auto-filter-section-title">
              {t("auto_filter.filters")}
            </div>
            <Tooltip title={t("auto_filter.add_filter")}>
              <IconButton
                variant="ghost"
                icon={<Plus />}
                aria-label={t("auto_filter.add_filter")}
                disabled={editing !== null || freeColumns.length === 0}
                onClick={() =>
                  setDraft({
                    sheet,
                    original: null,
                    column: {
                      column: freeColumns[0],
                      filter: allValuesFilter(freeColumns[0]),
                    },
                  })
                }
              />
            </Tooltip>
          </div>
          {autoFilter.columns.length === 0 && !editing ? (
            <div className="ic-auto-filter-no-filters">
              <div>
                {t("auto_filter.no_filters")}
                <br />
                {t("auto_filter.no_filters_hint")}
              </div>
            </div>
          ) : null}
          {autoFilter.columns.length > 0 || editing ? (
            <div className="ic-auto-filter-list">
              {[
                ...autoFilter.columns.map((column) =>
                  editing?.original === column.column
                    ? renderEditor(editing)
                    : renderFilter(column),
                ),
                ...(editing && !filteredColumns.has(editing.original ?? -1)
                  ? [renderEditor(editing)]
                  : []),
              ].map((card, index) => (
                <Fragment key={card.key}>
                  {index > 0 ? (
                    <div className="ic-auto-filter-divider" />
                  ) : null}
                  {card}
                </Fragment>
              ))}
            </div>
          ) : null}
        </div>
      </div>
      {error ? (
        <div className="ic-auto-filter-error" role="alert">
          {error}
        </div>
      ) : null}
      <div className="ic-auto-filter-footer">
        <Button variant="secondary" startIcon={<Trash2 />} onClick={remove}>
          {t("auto_filter.delete")}
        </Button>
        <Tooltip title={t("auto_filter.reapply_helper")}>
          <Button startIcon={<RefreshCcw />} onClick={reapply}>
            {t("auto_filter.reapply")}
          </Button>
        </Tooltip>
      </div>
    </div>
  );
};

export default AutoFilterPanel;
