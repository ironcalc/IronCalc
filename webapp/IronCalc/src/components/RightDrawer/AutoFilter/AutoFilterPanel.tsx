import type { AutoFilter, Filter, FilterColumn, Model } from "@ironcalc/wasm";
import { columnNameFromNumber } from "@ironcalc/wasm";
import {
  ArrowDownAZ,
  ArrowUpAZ,
  Check,
  Funnel,
  Plus,
  SquareMousePointer,
  Trash2,
  X,
} from "lucide-react";
import { type KeyboardEvent, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { Button } from "../../Button/Button";
import { IconButton } from "../../Button/IconButton";
import { Checkbox } from "../../Checkbox/Checkbox";
import { Input } from "../../Input/Input";
import { Select } from "../../Select/Select";
import { ToggleButton } from "../../ToggleButton/ToggleButton";
import { Tooltip } from "../../Tooltip/Tooltip";
import {
  CONDITION_KINDS,
  type ConditionKind,
  collectColumnValues,
  conditionNeedsValue,
  coveredHeaderColumns,
  dataRegionAround,
  filterRangeToString,
  fromUiCondition,
  parseFilterRange,
  toUiCondition,
  type UiCondition,
} from "./autoFilterUtil";
import "./auto-filter.css";

// The column pickers do not list more columns than this
const MAX_LISTED_COLUMNS = 500;
// The values filter does not look at more rows than this
const MAX_SCANNED_ROWS = 50_000;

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
      size="sm"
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

  // The sheet whose criteria changed since they were last applied, if any
  const [pendingSheet, setPendingSheet] = useState<number | null>(null);
  const [error, setError] = useState("");
  const [rangeError, setRangeError] = useState("");
  // The range typed for a new filter. `null` follows the selection
  const [newRange, setNewRange] = useState<string | null>(null);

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

  const isPending = pendingSheet === sheet;

  const errorMessage = (e: unknown): string =>
    e instanceof Error ? e.message : `${e}`;

  /** The selected range or, if it is a single cell, the data around it */
  const guessRange = (): string => {
    const {
      row,
      column,
      range: [rowStart, columnStart, rowEnd, columnEnd],
    } = model.getSelectedView();
    if (rowStart !== rowEnd || columnStart !== columnEnd) {
      return filterRangeToString({
        rowStart: Math.min(rowStart, rowEnd),
        columnStart: Math.min(columnStart, columnEnd),
        rowEnd: Math.max(rowStart, rowEnd),
        columnEnd: Math.max(columnStart, columnEnd),
      });
    }
    return filterRangeToString(
      dataRegionAround(
        row,
        column,
        (r, c) => model.getFormattedCellValue(sheet, r, c) === "",
      ),
    );
  };

  const save = (next: AutoFilter): boolean => {
    try {
      model.setAutoFilter(sheet, next);
    } catch (e) {
      setError(errorMessage(e));
      return false;
    }
    setError("");
    setPendingSheet(sheet);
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

  // There is no filter in the sheet: offer to create one
  if (!autoFilter || !range) {
    const candidate = newRange ?? guessRange();
    const create = () => {
      if (!parseFilterRange(candidate)) {
        setRangeError(t("auto_filter.invalid_range"));
        return;
      }
      setRangeError("");
      if (save({ range: candidate, columns: [] })) {
        setNewRange(null);
        setPendingSheet(null);
      }
    };
    return (
      <div className="ic-auto-filter-container">
        {header}
        <div className="ic-auto-filter-content">
          <div className="ic-auto-filter-empty">
            <div className="ic-auto-filter-empty-icon">
              <Funnel />
            </div>
            {t("auto_filter.empty_message")}
          </div>
          <div className="ic-auto-filter-section">
            <Input
              type="text"
              size="sm"
              label={t("auto_filter.range")}
              placeholder={t("auto_filter.range_placeholder")}
              value={candidate}
              error={!!rangeError || !!error}
              helperText={rangeError || error || t("auto_filter.range_helper")}
              onChange={(e) => {
                setNewRange(e.target.value);
                setRangeError("");
              }}
              onKeyDown={(e) => {
                if (e.key === "Enter") {
                  create();
                }
                e.stopPropagation();
              }}
              endAdornment={
                <Tooltip title={t("auto_filter.use_selection")}>
                  <IconButton
                    size="sm"
                    variant="secondary"
                    icon={<SquareMousePointer />}
                    aria-label={t("auto_filter.use_selection")}
                    className="ic-auto-filter-range-button"
                    onClick={() => {
                      setNewRange(null);
                      setRangeError("");
                    }}
                  />
                </Tooltip>
              }
            />
          </div>
        </div>
        <div className="ic-auto-filter-footer">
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

  const setColumns = (columns: FilterColumn[]) =>
    save({ ...autoFilter, columns });

  const setFilter = (index: number, filter: Filter) =>
    setColumns(
      autoFilter.columns.map((c, i) => (i === index ? { ...c, filter } : c)),
    );

  const columnValues = (offset: number) =>
    collectColumnValues(
      range.rowStart + 1,
      Math.min(range.rowEnd, range.rowStart + MAX_SCANNED_ROWS),
      (row) =>
        model.getFormattedCellValue(sheet, row, range.columnStart + offset),
    );

  /** A filter that shows every row: all the values of the column are ticked */
  const allValuesFilter = (offset: number): Filter => ({
    type: "Values",
    values: columnValues(offset).values,
    blanks: true,
  });

  const apply = () => {
    try {
      model.applyAutoFilter(sheet);
    } catch (e) {
      setError(errorMessage(e));
      return;
    }
    setError("");
    setPendingSheet(null);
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
    setPendingSheet(null);
    onUpdate();
  };

  const renderValues = (
    index: number,
    column: FilterColumn,
    filter: Extract<Filter, { type: "Values" }>,
  ) => {
    const { values, hasBlanks, truncated } = columnValues(column.column);
    const ticked = new Set(filter.values.map((v) => v.toLowerCase()));
    // Values of the filter that are no longer in the column stay in the list
    // so that they can be removed
    const inColumn = new Set(values.map((v) => v.toLowerCase()));
    const listed = [
      ...values,
      ...filter.values.filter((v) => !inColumn.has(v.toLowerCase())),
    ];
    const toggle = (value: string, checked: boolean) => {
      const key = value.toLowerCase();
      const next = checked
        ? [...filter.values, value]
        : filter.values.filter((v) => v.toLowerCase() !== key);
      setFilter(index, { ...filter, values: next });
    };
    return (
      <div className="ic-auto-filter-values">
        <div className="ic-auto-filter-values-actions">
          <Button
            size="xs"
            variant="ghost"
            onClick={() =>
              setFilter(index, { type: "Values", values: listed, blanks: true })
            }
          >
            {t("auto_filter.select_all")}
          </Button>
          <Button
            size="xs"
            variant="ghost"
            onClick={() =>
              setFilter(index, { type: "Values", values: [], blanks: false })
            }
          >
            {t("auto_filter.clear")}
          </Button>
        </div>
        <div className="ic-auto-filter-values-list">
          {hasBlanks || filter.blanks ? (
            <Checkbox
              checked={filter.blanks}
              onChange={(blanks) => setFilter(index, { ...filter, blanks })}
              label={
                <span className="ic-auto-filter-blanks">
                  {t("auto_filter.blanks")}
                </span>
              }
            />
          ) : null}
          {listed.map((value) => (
            <Checkbox
              key={value.toLowerCase()}
              checked={ticked.has(value.toLowerCase())}
              onChange={(checked) => toggle(value, checked)}
              label={value}
            />
          ))}
        </div>
        {truncated ? (
          <div className="ic-auto-filter-note">
            {t("auto_filter.values_truncated")}
          </div>
        ) : null}
      </div>
    );
  };

  const renderConditions = (
    index: number,
    filter: Extract<Filter, { type: "Custom" }>,
  ) => {
    const conditions = filter.conditions.map(toUiCondition);
    const setConditions = (next: UiCondition[]) =>
      setFilter(index, { ...filter, conditions: next.map(fromUiCondition) });
    const kindOptions = CONDITION_KINDS.map((kind) => ({
      value: kind as string,
      label: t(`auto_filter.condition_${kind}`),
    }));
    return (
      <div className="ic-auto-filter-conditions">
        {conditions.map((condition, conditionIndex) => (
          <div
            className="ic-auto-filter-condition"
            // biome-ignore lint/suspicious/noArrayIndexKey: conditions have no identity other than their position
            key={conditionIndex}
          >
            <Select
              size="sm"
              value={condition.kind}
              options={kindOptions}
              onChange={(kind) =>
                setConditions(
                  conditions.map((c, i) =>
                    i === conditionIndex
                      ? {
                          kind: kind as ConditionKind,
                          value: conditionNeedsValue(kind as ConditionKind)
                            ? c.value
                            : "",
                        }
                      : c,
                  ),
                )
              }
            />
            {conditionNeedsValue(condition.kind) ? (
              <CommitInput
                value={condition.value}
                aria-label={t("auto_filter.value")}
                placeholder={t("auto_filter.value")}
                onCommit={(value) =>
                  setConditions(
                    conditions.map((c, i) =>
                      i === conditionIndex ? { ...c, value } : c,
                    ),
                  )
                }
              />
            ) : (
              <div className="ic-auto-filter-condition-spacer" />
            )}
            <Tooltip title={t("auto_filter.remove_condition")}>
              <IconButton
                size="sm"
                variant="ghost"
                icon={<X />}
                aria-label={t("auto_filter.remove_condition")}
                disabled={conditions.length <= 1}
                onClick={() =>
                  setConditions(
                    conditions.filter((_, i) => i !== conditionIndex),
                  )
                }
              />
            </Tooltip>
          </div>
        ))}
        <div className="ic-auto-filter-conditions-footer">
          {conditions.length > 1 ? (
            <ToggleButton
              size="xs"
              value={filter.and ? "and" : "or"}
              options={[
                { value: "and", label: t("auto_filter.match_all") },
                { value: "or", label: t("auto_filter.match_any") },
              ]}
              onChange={(value) =>
                setFilter(index, { ...filter, and: value === "and" })
              }
            />
          ) : (
            <span />
          )}
          <Button
            size="xs"
            variant="ghost"
            startIcon={<Plus />}
            onClick={() =>
              setConditions([...conditions, { kind: "contains", value: "" }])
            }
          >
            {t("auto_filter.add_condition")}
          </Button>
        </div>
      </div>
    );
  };

  const renderFilter = (column: FilterColumn, index: number) => {
    const { filter } = column;
    // This column and the ones without a filter
    const options = columnOffsets
      .filter((c) => c === column.column || !filteredColumns.has(c))
      .map((c) => ({ value: `${c}`, label: columnLabel(c) }));
    if (!options.some((o) => o.value === `${column.column}`)) {
      options.push({
        value: `${column.column}`,
        label: columnLabel(column.column),
      });
    }
    return (
      <div
        className={
          highlighted === column.column
            ? "ic-auto-filter-card ic-auto-filter-card--highlighted"
            : "ic-auto-filter-card"
        }
        key={column.column}
        ref={(element) => {
          if (element) {
            cards.current.set(column.column, element);
          } else {
            cards.current.delete(column.column);
          }
        }}
      >
        <div className="ic-auto-filter-card-header">
          <Select
            size="sm"
            value={`${column.column}`}
            options={options}
            onChange={(value) => {
              const offset = Number(value);
              setColumns(
                autoFilter.columns.map((c, i) =>
                  i === index
                    ? {
                        column: offset,
                        // The ticked values belong to the old column
                        filter:
                          c.filter.type === "Values"
                            ? allValuesFilter(offset)
                            : c.filter,
                      }
                    : c,
                ),
              );
            }}
          />
          <Tooltip title={t("auto_filter.remove_filter")}>
            <IconButton
              size="sm"
              variant="ghost"
              icon={<Trash2 />}
              aria-label={t("auto_filter.remove_filter")}
              onClick={() =>
                setColumns(autoFilter.columns.filter((_, i) => i !== index))
              }
            />
          </Tooltip>
        </div>
        <ToggleButton
          size="xs"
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
            setFilter(
              index,
              type === "Values"
                ? allValuesFilter(column.column)
                : {
                    type: "Custom",
                    and: true,
                    conditions: [
                      fromUiCondition({ kind: "contains", value: "" }),
                    ],
                  },
            );
          }}
        />
        {filter.type === "Values"
          ? renderValues(index, column, filter)
          : renderConditions(index, filter)}
      </div>
    );
  };

  const sort = autoFilter.sort ?? null;

  return (
    <div className="ic-auto-filter-container">
      {header}
      <div className="ic-auto-filter-content">
        <div className="ic-auto-filter-section">
          <CommitInput
            label={t("auto_filter.range")}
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
              size="sm"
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
              size="sm"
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

        <div className="ic-auto-filter-section">
          <div className="ic-auto-filter-section-title">
            {t("auto_filter.filters")}
          </div>
          {autoFilter.columns.length === 0 ? (
            <div className="ic-auto-filter-note">
              {t("auto_filter.no_filters")}
            </div>
          ) : null}
          {autoFilter.columns.map(renderFilter)}
          <div>
            <Button
              size="sm"
              variant="secondary"
              startIcon={<Plus />}
              disabled={freeColumns.length === 0}
              onClick={() =>
                setColumns([
                  ...autoFilter.columns,
                  {
                    column: freeColumns[0],
                    filter: allValuesFilter(freeColumns[0]),
                  },
                ])
              }
            >
              {t("auto_filter.add_filter")}
            </Button>
          </div>
        </div>
      </div>
      {error ? (
        <div className="ic-auto-filter-error" role="alert">
          {error}
        </div>
      ) : isPending ? (
        <div className="ic-auto-filter-pending">{t("auto_filter.pending")}</div>
      ) : null}
      <div className="ic-auto-filter-footer">
        <Button variant="secondary" startIcon={<Trash2 />} onClick={remove}>
          {t("auto_filter.delete")}
        </Button>
        <Button startIcon={<Check />} onClick={apply}>
          {t("auto_filter.apply")}
        </Button>
      </div>
    </div>
  );
};

export default AutoFilterPanel;
