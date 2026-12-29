import type {
  BorderOptions,
  Color,
  FmtSettings,
  HorizontalAlignment,
  IronCalcTheme,
  VerticalAlignment,
} from "@ironcalc/wasm";
import {
  AlignCenter,
  AlignCenterHorizontal,
  AlignLeft,
  AlignRight,
  ArrowDownToLine,
  ArrowsToAxisHorizontal,
  ArrowUpToLine,
  Bold,
  Brush,
  ChevronDown,
  ChevronLeft,
  ChevronRight,
  Columns3,
  DecimalsArrowLeft,
  DecimalsArrowRight,
  DollarSign,
  Euro,
  Grid2X2,
  Grid2x2Check,
  Grid2x2X,
  ImageDown,
  Italic,
  Layers,
  Link2,
  ListFilter,
  ListFilterPlus,
  Minus,
  PaintBucket,
  PaintRoller,
  Percent,
  Plus,
  PoundSterling,
  Redo2,
  RefreshCcw,
  RemoveFormatting,
  Rows3,
  ScanSquare,
  SquareFunction,
  Strikethrough,
  SwatchBook,
  TableCellsMerge,
  TableCellsSplit,
  Trash2,
  Type,
  Underline,
  Undo2,
  WrapText,
  ZoomIn,
  ZoomOut,
} from "lucide-react";
import { useCallback, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { ListFilterActive, ListFilterX } from "../../icons";
import BorderPicker from "../BorderPicker/BorderPicker";
import { Button } from "../Button/Button";
import { IconButton } from "../Button/IconButton";
import ColorPicker from "../ColorPicker/ColorPicker";
import { resolveColorToHex } from "../ColorPicker/util";
import FormatMenu from "../FormatMenu/FormatMenu";
import {
  decreaseDecimalPlaces,
  increaseDecimalPlaces,
  NumberFormats,
} from "../FormatMenu/formatUtil";
import { Menu } from "../Menu/Menu";
import { MenuDivider } from "../Menu/MenuDivider";
import { MenuItem } from "../Menu/MenuItem";
import ThemeMenu from "../ThemeMenu/ThemeMenu";
import "./toolbar.css";
import { Tooltip } from "../Tooltip/Tooltip";

// The zoom levels offered by the zoom menu, in percent
const ZOOM_LEVELS = [50, 100, 150, 200];

export type MergeCellsOperation =
  | "merge"
  | "merge_center"
  | "merge_across"
  | "merge_down"
  | "unmerge";

type ToolbarProperties = {
  canUndo: boolean;
  canRedo: boolean;
  onRedo: () => void;
  onUndo: () => void;
  onToggleUnderline: (u: boolean) => void;
  onToggleBold: (v: boolean) => void;
  onToggleItalic: (v: boolean) => void;
  onToggleStrike: (v: boolean) => void;
  onToggleHorizontalAlign: (v: string) => void;
  onToggleVerticalAlign: (v: string) => void;
  onToggleWrapText: (v: boolean) => void;
  onFormatPainter: () => void;
  onTextColorPicked: (color: Color) => void;
  onFillColorPicked: (color: Color) => void;
  onNumberFormatPicked: (numberFmt: string) => void;
  onBorderChanged: (border: BorderOptions) => void;
  onClearFormatting: () => void;
  onIncreaseFontSize: (delta: number) => void;
  onSetFontSize: (size: number) => void;
  onDownloadPNG: () => void;
  // The zoom of the sheet, in percent
  zoom: number;
  onZoomIn: () => void;
  onZoomOut: () => void;
  onSetZoom: (zoom: number) => void;
  fillColor: Color;
  fontColor: Color;
  fontSize: number;
  bold: boolean;
  underline: boolean;
  italic: boolean;
  strike: boolean;
  horizontalAlign: HorizontalAlignment;
  verticalAlign: VerticalAlignment;
  wrapText: boolean;
  // what the merge menu can do with the current selection
  mergeCellsState: {
    canMerge: boolean;
    canMergeAcross: boolean;
    canMergeDown: boolean;
    canUnmerge: boolean;
  };
  onMergeCells: (operation: MergeCellsOperation) => void;
  canEdit: boolean;
  numFmt: string;
  showGridLines: boolean;
  onToggleShowGridLines: (show: boolean) => void;
  focusCell: boolean;
  onToggleFocusCell: (on: boolean) => void;
  formatOptions: FmtSettings;
  onOpenConditionalFormatting: () => void;
  isConditionalFormattingOpen: boolean;
  onOpenAutoFilter: () => void;
  isAutoFilterOpen: boolean;
  hasAutoFilter: boolean;
  isAutoFilterActive: boolean;
  onClearAutoFilter: () => void;
  onReapplyAutoFilter: () => void;
  onDeleteAutoFilter: () => void;
  onOpenNamedStyles: () => void;
  isNamedStylesOpen: boolean;
  onOpenNamedFunctions: () => void;
  isNamedFunctionsOpen: boolean;
  onOpenLinkDialog: () => void;
  themes: IronCalcTheme[];
  currentTheme: IronCalcTheme;
  onThemePicked: (theme: IronCalcTheme) => void;
  onOpenThemes: () => void;
};

function Toolbar(properties: ToolbarProperties) {
  const [fontColorPickerOpen, setFontColorPickerOpen] = useState(false);
  const [fillColorPickerOpen, setFillColorPickerOpen] = useState(false);
  const [borderPickerOpen, setBorderPickerOpen] = useState(false);
  const [showLeftArrow, setShowLeftArrow] = useState(false);
  const [showRightArrow, setShowRightArrow] = useState(false);
  const [fontSizeInput, setFontSizeInput] = useState(`${properties.fontSize}`);

  const fontColorButton = useRef(null);
  const fillColorButton = useRef(null);
  const borderButton = useRef(null);
  const toolbarRef = useRef<HTMLDivElement>(null);
  const fontSizeInputRef = useRef<HTMLInputElement>(null);
  const cancelFontSizeCommit = useRef(false);

  const { t } = useTranslation();

  const { canEdit, currentTheme, mergeCellsState } = properties;
  const zoomPercent = Math.round(properties.zoom);

  useEffect(() => {
    setFontSizeInput(`${properties.fontSize}`);
  }, [properties.fontSize]);

  const scrollLeft = () =>
    toolbarRef.current?.scrollBy({ left: -200, behavior: "smooth" });
  const scrollRight = () =>
    toolbarRef.current?.scrollBy({ left: 200, behavior: "smooth" });

  const updateArrows = useCallback(() => {
    if (!toolbarRef.current) {
      return;
    }
    const { scrollLeft, scrollWidth, clientWidth } = toolbarRef.current;
    setShowLeftArrow(scrollLeft > 0);
    setShowRightArrow(scrollLeft < scrollWidth - clientWidth);
  }, []);

  useEffect(() => {
    const toolbar = toolbarRef.current;
    if (!toolbar) {
      return;
    }

    updateArrows();
    toolbar.addEventListener("scroll", updateArrows);
    return () => toolbar.removeEventListener("scroll", updateArrows);
  }, [updateArrows]);

  let currencyIcon: React.ReactNode;

  switch (properties.formatOptions.currency) {
    case "EUR":
      currencyIcon = <Euro />;
      break;
    case "USD":
      currencyIcon = <DollarSign />;
      break;
    case "GBP":
      currencyIcon = <PoundSterling />;
      break;
  }

  return (
    <div className="ic-toolbar-wrapper">
      <div className="ic-toolbar-container" ref={toolbarRef}>
        {/* History/Edit Group */}
        <div className="ic-toolbar-button-group">
          <Tooltip title={t("toolbar.undo")}>
            <IconButton
              icon={<Undo2 />}
              aria-label={t("toolbar.undo")}
              onClick={properties.onUndo}
              disabled={!properties.canUndo}
            />
          </Tooltip>
          <Tooltip title={t("toolbar.redo")}>
            <IconButton
              icon={<Redo2 />}
              aria-label={t("toolbar.redo")}
              onClick={properties.onRedo}
              disabled={!properties.canRedo}
            />
          </Tooltip>
        </div>

        <div className="ic-toolbar-divider" />

        {/* Format Tools Group */}
        <div className="ic-toolbar-button-group">
          <Tooltip title={t("toolbar.copy_styles")}>
            <IconButton
              icon={<PaintRoller />}
              aria-label={t("toolbar.copy_styles")}
              onClick={properties.onFormatPainter}
            />
          </Tooltip>
          <Tooltip title={t("toolbar.clear_formatting")}>
            <IconButton
              icon={<RemoveFormatting />}
              aria-label={t("toolbar.clear_formatting")}
              onClick={() => {
                properties.onClearFormatting();
              }}
              disabled={!canEdit}
            />
          </Tooltip>
          <Menu
            trigger={
              <div className="ic-toolbar-menu-anchor">
                <Tooltip title={t("toolbar.zoom")}>
                  <Button
                    variant="ghost"
                    size="sm"
                    className="ic-toolbar-zoom-button"
                    aria-label={`${t("toolbar.zoom")}: ${zoomPercent}%`}
                    style={{ gap: 0, paddingLeft: 4, paddingRight: 2 }}
                    endIcon={<ChevronDown size={12} strokeWidth={2.67} />}
                  >
                    {`${zoomPercent}%`}
                  </Button>
                </Tooltip>
              </div>
            }
          >
            <MenuItem
              icon={<ZoomIn />}
              onClick={properties.onZoomIn}
              secondaryText="Ctrl +"
            >
              {t("toolbar.zoom_menu.zoom_in")}
            </MenuItem>
            <MenuItem
              icon={<ZoomOut />}
              onClick={properties.onZoomOut}
              secondaryText="Ctrl -"
            >
              {t("toolbar.zoom_menu.zoom_out")}
            </MenuItem>
            <MenuDivider />
            {ZOOM_LEVELS.map((level) => (
              <MenuItem
                key={level}
                checked={level === zoomPercent}
                onClick={() => properties.onSetZoom(level)}
                secondaryText={level === 100 ? "Ctrl 0" : undefined}
              >
                {t("toolbar.zoom_menu.zoom_to", { percent: level })}
              </MenuItem>
            ))}
          </Menu>
        </div>

        <div className="ic-toolbar-divider" />

        {/* Number Format Group */}
        <div className="ic-toolbar-button-group">
          <Tooltip title={t("toolbar.currency")}>
            <IconButton
              icon={currencyIcon}
              aria-label={t("toolbar.currency")}
              onClick={(): void => {
                properties.onNumberFormatPicked(
                  properties.formatOptions.currency_format,
                );
              }}
              disabled={!canEdit}
            />
          </Tooltip>
          <Tooltip title={t("toolbar.percentage")}>
            <IconButton
              icon={<Percent />}
              aria-label={t("toolbar.percentage")}
              onClick={(): void => {
                properties.onNumberFormatPicked(NumberFormats.PERCENTAGE);
              }}
              disabled={!canEdit}
            />
          </Tooltip>
          <Tooltip title={t("toolbar.decimal_places_decrease")}>
            <IconButton
              icon={<DecimalsArrowLeft />}
              aria-label={t("toolbar.decimal_places_decrease")}
              onClick={(): void => {
                properties.onNumberFormatPicked(
                  decreaseDecimalPlaces(properties.numFmt),
                );
              }}
              disabled={!canEdit}
            />
          </Tooltip>
          <Tooltip title={t("toolbar.decimal_places_increase")}>
            <IconButton
              icon={<DecimalsArrowRight />}
              aria-label={t("toolbar.decimal_places_increase")}
              onClick={(): void => {
                properties.onNumberFormatPicked(
                  increaseDecimalPlaces(properties.numFmt),
                );
              }}
              disabled={!canEdit}
            />
          </Tooltip>
          <FormatMenu
            numFmt={properties.numFmt}
            onChange={(numberFmt): void => {
              properties.onNumberFormatPicked(numberFmt);
            }}
            formatOptions={properties.formatOptions}
          >
            <Tooltip title={t("toolbar.format_number")}>
              <Button
                variant="ghost"
                size="sm"
                disabled={!canEdit}
                style={{ gap: 0, paddingLeft: 4, paddingRight: 2 }}
                endIcon={<ChevronDown size={12} strokeWidth={2.67} />}
              >
                {"123"}
              </Button>
            </Tooltip>
          </FormatMenu>
        </div>

        <div className="ic-toolbar-divider" />

        {/* Font Size Group */}
        <div className="ic-toolbar-button-group">
          <Tooltip title={t("toolbar.decrease_font_size")}>
            <IconButton
              icon={<Minus />}
              aria-label={t("toolbar.decrease_font_size")}
              onClick={() => {
                properties.onIncreaseFontSize(-1);
              }}
              disabled={!canEdit}
            />
          </Tooltip>
          <input
            ref={fontSizeInputRef}
            className="ic-toolbar-font-size-box"
            type="text"
            inputMode="numeric"
            aria-label={t("toolbar.font_size")}
            value={fontSizeInput}
            disabled={!canEdit}
            onClick={(e) => {
              e.stopPropagation();
              e.currentTarget.select();
            }}
            onFocus={(e) => e.target.select()}
            onChange={(e) => setFontSizeInput(e.target.value)}
            onBlur={() => {
              if (cancelFontSizeCommit.current) {
                cancelFontSizeCommit.current = false;
                return;
              }
              const parsed = Number(fontSizeInput.trim());
              if (Number.isInteger(parsed) && parsed > 0 && parsed <= 400) {
                properties.onSetFontSize(parsed);
              } else {
                setFontSizeInput(`${properties.fontSize}`);
              }
            }}
            onKeyDown={(e) => {
              if (e.key === "Enter") {
                e.currentTarget.blur();
              } else if (e.key === "Escape") {
                cancelFontSizeCommit.current = true;
                setFontSizeInput(`${properties.fontSize}`);
                e.currentTarget.blur();
              } else if (e.key === "ArrowUp" || e.key === "ArrowDown") {
                e.preventDefault();
                const current = Number(fontSizeInput.trim());
                if (Number.isInteger(current)) {
                  const delta = e.shiftKey ? 10 : 1;
                  const next =
                    e.key === "ArrowUp"
                      ? Math.min(current + delta, 400)
                      : Math.max(current - delta, 1);
                  setFontSizeInput(`${next}`);
                  properties.onSetFontSize(next);
                  requestAnimationFrame(() =>
                    fontSizeInputRef.current?.focus(),
                  );
                }
              }
            }}
          />
          <Tooltip title={t("toolbar.increase_font_size")}>
            <IconButton
              icon={<Plus />}
              aria-label={t("toolbar.increase_font_size")}
              onClick={() => {
                properties.onIncreaseFontSize(1);
              }}
              disabled={!canEdit}
            />
          </Tooltip>
        </div>

        <div className="ic-toolbar-divider" />

        {/* Text Style Group */}
        <div className="ic-toolbar-button-group">
          <Tooltip title={t("toolbar.bold")}>
            <IconButton
              icon={<Bold />}
              aria-label={t("toolbar.bold")}
              pressed={properties.bold}
              onClick={() => properties.onToggleBold(!properties.bold)}
              disabled={!canEdit}
            />
          </Tooltip>
          <Tooltip title={t("toolbar.italic")}>
            <IconButton
              icon={<Italic />}
              aria-label={t("toolbar.italic")}
              pressed={properties.italic}
              onClick={() => properties.onToggleItalic(!properties.italic)}
              disabled={!canEdit}
            />
          </Tooltip>
          <Tooltip title={t("toolbar.underline")}>
            <IconButton
              icon={<Underline />}
              aria-label={t("toolbar.underline")}
              pressed={properties.underline}
              onClick={() =>
                properties.onToggleUnderline(!properties.underline)
              }
              disabled={!canEdit}
            />
          </Tooltip>
          <Tooltip title={t("toolbar.strike_through")}>
            <IconButton
              icon={<Strikethrough />}
              aria-label={t("toolbar.strike_through")}
              pressed={properties.strike}
              onClick={() => properties.onToggleStrike(!properties.strike)}
              disabled={!canEdit}
            />
          </Tooltip>
        </div>

        <div className="ic-toolbar-divider" />

        {/* Color & Border Group */}
        <div className="ic-toolbar-button-group">
          <Tooltip title={t("toolbar.font_color")}>
            <IconButton
              type="button"
              pressed={fontColorPickerOpen}
              disabled={!canEdit}
              ref={fontColorButton}
              aria-label={t("toolbar.font_color")}
              onClick={() => setFontColorPickerOpen(true)}
              icon={
                <>
                  <Type />
                  <div
                    className="ic-toolbar-color-line"
                    style={{
                      backgroundColor:
                        resolveColorToHex(properties.fontColor, currentTheme) ||
                        "var(--palette-sheet-default-text-color)",
                    }}
                  />
                </>
              }
            />
          </Tooltip>
          <Tooltip title={t("toolbar.fill_color")}>
            <IconButton
              type="button"
              pressed={fillColorPickerOpen}
              disabled={!canEdit}
              ref={fillColorButton}
              aria-label={t("toolbar.fill_color")}
              onClick={() => setFillColorPickerOpen(true)}
              icon={
                <>
                  <PaintBucket />
                  <div
                    className="ic-toolbar-color-line"
                    style={{
                      backgroundColor:
                        resolveColorToHex(properties.fillColor, currentTheme) ||
                        "var(--palette-common-white)",
                    }}
                  />
                </>
              }
            />
          </Tooltip>
          <Tooltip title={t("toolbar.borders.title")}>
            <IconButton
              type="button"
              pressed={borderPickerOpen}
              ref={borderButton}
              aria-label={t("toolbar.borders.title")}
              onClick={() => setBorderPickerOpen(true)}
              disabled={!canEdit}
              icon={<Grid2X2 />}
            />
          </Tooltip>
          <Tooltip title={t("toolbar.conditional_formatting")}>
            <IconButton
              icon={<Brush />}
              aria-label={t("toolbar.conditional_formatting")}
              pressed={properties.isConditionalFormattingOpen}
              onClick={properties.onOpenConditionalFormatting}
              disabled={!canEdit}
            />
          </Tooltip>
          <ThemeMenu
            themes={properties.themes}
            currentTheme={properties.currentTheme}
            onChange={properties.onThemePicked}
            onManageThemes={properties.onOpenThemes}
          >
            <Tooltip title={t("toolbar.themes")}>
              <IconButton
                icon={<SwatchBook />}
                aria-label={t("toolbar.themes")}
                disabled={!canEdit}
              />
            </Tooltip>
          </ThemeMenu>
          <Tooltip title={t("toolbar.named_styles")}>
            <IconButton
              icon={<Layers />}
              aria-label={t("toolbar.named_styles")}
              pressed={properties.isNamedStylesOpen}
              onClick={properties.onOpenNamedStyles}
              disabled={!canEdit}
            />
          </Tooltip>
          <Tooltip title={t("toolbar.named_functions")}>
            <IconButton
              icon={<SquareFunction />}
              aria-label={t("toolbar.named_functions")}
              pressed={properties.isNamedFunctionsOpen}
              onClick={properties.onOpenNamedFunctions}
              disabled={!canEdit}
            />
          </Tooltip>
        </div>

        <div className="ic-toolbar-divider" />

        {/* Alignment Group */}
        <div className="ic-toolbar-button-group">
          <Tooltip title={t("toolbar.align_left")}>
            <IconButton
              icon={<AlignLeft />}
              aria-label={t("toolbar.align_left")}
              pressed={properties.horizontalAlign === "left"}
              onClick={() =>
                properties.onToggleHorizontalAlign(
                  properties.horizontalAlign === "left" ? "general" : "left",
                )
              }
              disabled={!canEdit}
            />
          </Tooltip>
          <Tooltip title={t("toolbar.align_center")}>
            <IconButton
              icon={<AlignCenter />}
              aria-label={t("toolbar.align_center")}
              pressed={properties.horizontalAlign === "center"}
              onClick={() =>
                properties.onToggleHorizontalAlign(
                  properties.horizontalAlign === "center"
                    ? "general"
                    : "center",
                )
              }
              disabled={!canEdit}
            />
          </Tooltip>
          <Tooltip title={t("toolbar.align_right")}>
            <IconButton
              icon={<AlignRight />}
              aria-label={t("toolbar.align_right")}
              pressed={properties.horizontalAlign === "right"}
              onClick={() =>
                properties.onToggleHorizontalAlign(
                  properties.horizontalAlign === "right" ? "general" : "right",
                )
              }
              disabled={!canEdit}
            />
          </Tooltip>
          <Tooltip title={t("toolbar.vertical_align_top")}>
            <IconButton
              icon={<ArrowUpToLine />}
              aria-label={t("toolbar.vertical_align_top")}
              pressed={properties.verticalAlign === "top"}
              onClick={() => properties.onToggleVerticalAlign("top")}
              disabled={!canEdit}
            />
          </Tooltip>
          <Tooltip title={t("toolbar.vertical_align_middle")}>
            <IconButton
              icon={<ArrowsToAxisHorizontal />}
              aria-label={t("toolbar.vertical_align_middle")}
              pressed={properties.verticalAlign === "center"}
              onClick={() => properties.onToggleVerticalAlign("center")}
              disabled={!canEdit}
            />
          </Tooltip>
          <Tooltip title={t("toolbar.vertical_align_bottom")}>
            <IconButton
              icon={<ArrowDownToLine />}
              aria-label={t("toolbar.vertical_align_bottom")}
              pressed={properties.verticalAlign === "bottom"}
              onClick={() => properties.onToggleVerticalAlign("bottom")}
              disabled={!canEdit}
            />
          </Tooltip>
          <Tooltip title={t("toolbar.wrap_text")}>
            <IconButton
              icon={<WrapText />}
              aria-label={t("toolbar.wrap_text")}
              pressed={properties.wrapText}
              onClick={() => properties.onToggleWrapText(!properties.wrapText)}
              disabled={!canEdit}
            />
          </Tooltip>
          <Menu
            trigger={
              <div className="ic-toolbar-menu-anchor">
                <Tooltip title={t("toolbar.merge_cells")}>
                  <Button
                    variant="ghost"
                    size="sm"
                    aria-label={t("toolbar.merge_cells")}
                    disabled={
                      !canEdit ||
                      !(mergeCellsState.canMerge || mergeCellsState.canUnmerge)
                    }
                    style={{ gap: 0, paddingLeft: 4, paddingRight: 2 }}
                    startIcon={<TableCellsMerge />}
                    endIcon={<ChevronDown size={12} strokeWidth={2.67} />}
                  />
                </Tooltip>
              </div>
            }
          >
            <MenuItem
              icon={<TableCellsMerge />}
              disabled={!mergeCellsState.canMerge}
              onClick={() => properties.onMergeCells("merge")}
            >
              {t("toolbar.merge_menu.merge")}
            </MenuItem>
            <MenuItem
              icon={<AlignCenterHorizontal />}
              disabled={!mergeCellsState.canMerge}
              onClick={() => properties.onMergeCells("merge_center")}
            >
              {t("toolbar.merge_menu.merge_center")}
            </MenuItem>
            <MenuItem
              icon={<Rows3 />}
              disabled={!mergeCellsState.canMergeAcross}
              onClick={() => properties.onMergeCells("merge_across")}
            >
              {t("toolbar.merge_menu.merge_across")}
            </MenuItem>
            <MenuItem
              icon={<Columns3 />}
              disabled={!mergeCellsState.canMergeDown}
              onClick={() => properties.onMergeCells("merge_down")}
            >
              {t("toolbar.merge_menu.merge_down")}
            </MenuItem>
            <MenuDivider />
            <MenuItem
              icon={<TableCellsSplit />}
              disabled={!mergeCellsState.canUnmerge}
              onClick={() => properties.onMergeCells("unmerge")}
            >
              {t("toolbar.merge_menu.unmerge")}
            </MenuItem>
          </Menu>
        </div>

        <div className="ic-toolbar-divider" />

        {/* Links, checkboxes, dropdowns, filters */}
        <div className="ic-toolbar-button-group">
          <Tooltip title={t("toolbar.add_link")}>
            <IconButton
              icon={<Link2 />}
              aria-label={t("toolbar.add_link")}
              onClick={properties.onOpenLinkDialog}
              disabled={!canEdit}
            />
          </Tooltip>
        </div>

        <div className="ic-toolbar-button-group">
          {properties.hasAutoFilter ? (
            <Menu
              trigger={
                <div className="ic-toolbar-menu-anchor">
                  <Tooltip title={t("auto_filter.filters")}>
                    <Button
                      variant="ghost"
                      size="sm"
                      aria-label={t("auto_filter.filters")}
                      disabled={!canEdit}
                      style={{ gap: 0, paddingLeft: 6, paddingRight: 2 }}
                      startIcon={
                        properties.isAutoFilterActive ? (
                          <ListFilterActive />
                        ) : (
                          <ListFilter />
                        )
                      }
                      endIcon={<ChevronDown size={12} strokeWidth={2.67} />}
                    />
                  </Tooltip>
                </div>
              }
            >
              <MenuItem
                icon={<ListFilterX />}
                onClick={properties.onClearAutoFilter}
              >
                {t("auto_filter.clear_filter")}
              </MenuItem>
              <MenuItem
                icon={<RefreshCcw />}
                onClick={properties.onReapplyAutoFilter}
              >
                {t("auto_filter.reapply")}
              </MenuItem>
              <MenuItem
                icon={<Trash2 />}
                onClick={properties.onDeleteAutoFilter}
              >
                {t("auto_filter.delete")}
              </MenuItem>
              <MenuDivider />
              <MenuItem
                icon={<ListFilter />}
                onClick={properties.onOpenAutoFilter}
              >
                {t("auto_filter.manage_filters")}
              </MenuItem>
            </Menu>
          ) : (
            <Tooltip title={t("auto_filter.create")}>
              <IconButton
                icon={<ListFilterPlus />}
                aria-label={t("auto_filter.create")}
                pressed={properties.isAutoFilterOpen}
                onClick={properties.onOpenAutoFilter}
                disabled={!canEdit}
              />
            </Tooltip>
          )}
        </div>

        <div className="ic-toolbar-divider" />

        {/* View & Tools Group */}
        <div className="ic-toolbar-button-group">
          <Tooltip title={t("toolbar.selected_png")}>
            <IconButton
              icon={<ImageDown />}
              aria-label={t("toolbar.download_png")}
              onClick={() => properties.onDownloadPNG()}
              disabled={!canEdit}
            />
          </Tooltip>
          <Tooltip title={t("toolbar.show_hide_grid_lines")}>
            <IconButton
              icon={properties.showGridLines ? <Grid2x2Check /> : <Grid2x2X />}
              aria-label={t("toolbar.show_hide_grid_lines")}
              onClick={() =>
                properties.onToggleShowGridLines(!properties.showGridLines)
              }
              disabled={!canEdit}
            />
          </Tooltip>
          <Tooltip title={t("toolbar.focus_cell")}>
            <IconButton
              icon={<ScanSquare />}
              aria-label={t("toolbar.focus_cell")}
              pressed={properties.focusCell}
              onClick={() =>
                properties.onToggleFocusCell(!properties.focusCell)
              }
            />
          </Tooltip>
        </div>

        <ColorPicker
          color={properties.fontColor}
          defaultColor=""
          defaultSwatchColor="var(--palette-sheet-default-text-color)"
          title={t("color_picker.default")}
          onChange={(color): void => {
            properties.onTextColorPicked(color);
            setFontColorPickerOpen(false);
          }}
          onClose={() => {
            setFontColorPickerOpen(false);
          }}
          anchorEl={fontColorButton}
          open={fontColorPickerOpen}
          theme={currentTheme}
        />
        <ColorPicker
          color={properties.fillColor}
          defaultColor=""
          title={t("color_picker.default")}
          onChange={(color): void => {
            if (color !== null) {
              properties.onFillColorPicked(color);
            }
            setFillColorPickerOpen(false);
          }}
          onClose={() => {
            setFillColorPickerOpen(false);
          }}
          anchorEl={fillColorButton}
          open={fillColorPickerOpen}
          theme={currentTheme}
        />
        <BorderPicker
          onChange={(border): void => {
            properties.onBorderChanged(border);
          }}
          onClose={() => {
            setBorderPickerOpen(false);
          }}
          anchorEl={borderButton}
          open={borderPickerOpen}
          currentTheme={currentTheme}
        />
      </div>

      {showLeftArrow && (
        // biome-ignore lint/a11y/noStaticElementInteractions: we need this
        // biome-ignore lint/a11y/useKeyWithClickEvents: TODO!
        <div
          className="ic-toolbar-scroll-arrow ic-toolbar-scroll-arrow--left"
          onClick={scrollLeft}
        >
          <Tooltip title={t("toolbar.scroll_left")}>
            <ChevronLeft />
          </Tooltip>
        </div>
      )}

      {showRightArrow && (
        // biome-ignore lint/a11y/noStaticElementInteractions: we need this
        // biome-ignore lint/a11y/useKeyWithClickEvents: TODO!
        <div
          className="ic-toolbar-scroll-arrow ic-toolbar-scroll-arrow--right"
          onClick={scrollRight}
        >
          <Tooltip title={t("toolbar.scroll_right")}>
            <ChevronRight />
          </Tooltip>
        </div>
      )}
    </div>
  );
}

export default Toolbar;
