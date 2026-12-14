import type { CellLink } from "@ironcalc/wasm";
import { Copy, Globe, Link2Off, PencilLine } from "lucide-react";
import { useLayoutEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type { LinkHoverCell } from "../WorksheetCanvas/cellLinks";
import {
  headerColumnWidth,
  headerRowHeight,
} from "../WorksheetCanvas/constants";

function linkLabel(link: CellLink): string {
  if (link.type === "Internal") {
    return link.location;
  }
  const target = link.target;
  try {
    const url = new URL(target);
    if (url.protocol === "http:" || url.protocol === "https:") {
      return url.hostname.replace(/^www\./, "");
    }
    if (url.protocol === "mailto:") {
      return url.pathname;
    }
  } catch {
    // not a valid URL: fall through and show the raw target
  }
  return target;
}

const LinkTooltip = (props: {
  cell: LinkHoverCell;
  // The zoom of the sheet, as a factor. The tooltip lives in the scaled sheet
  // container (so it is positioned in sheet pixels) but is counter-scaled so
  // that it always shows at the same size on screen.
  zoom: number;
  onFollow: (link: CellLink) => void;
  onEdit?: (row: number, column: number) => void;
  onDelete?: (row: number, column: number) => void;
  onHide: () => void;
  onPointerEnter: () => void;
  onPointerLeave: () => void;
}) => {
  const { cell, zoom, onFollow, onEdit, onDelete, onHide } = props;
  const { t } = useTranslation();
  const rootElement = useRef<HTMLDivElement>(null);
  const [height, setHeight] = useState<number | null>(null);

  // The tooltip is kept invisible on its first paint so it can be measured
  // and positioned above (or below) the cell before it is shown. The height
  // depends on the content (a second line when the link has a tooltip text),
  // so measure after every render; the state only changes when the height does.
  useLayoutEffect(() => {
    const measured = rootElement.current?.offsetHeight || 26;
    setHeight((previous) => (previous === measured ? previous : measured));
  });

  const link = cell.link;

  // Position the tooltip above the cell (or below if there is no room),
  // flush with the cell edge: any gap in between would make the pointer
  // cross a neighboring cell on its way to the tooltip, hiding it (or
  // showing the neighbor's tooltip) before it can be reached.
  // The measured height is in screen pixels (layout ignores the transform):
  // in sheet pixels it is that over the zoom.
  let top = cell.y - (height ?? 26) / zoom + 1;
  if (top < headerRowHeight) {
    top = cell.y + cell.height - 1;
  }
  const left = Math.max(headerColumnWidth + 2, cell.x);

  return (
    <div
      ref={rootElement}
      className="ic-worksheet-link-tooltip"
      style={{
        left,
        top,
        transform: `scale(${1 / zoom})`,
        visibility: height === null ? "hidden" : "visible",
      }}
      onPointerEnter={props.onPointerEnter}
      onPointerLeave={props.onPointerLeave}
      // Interacting with the tooltip must not select the cells underneath
      onPointerDown={(event) => event.stopPropagation()}
    >
      <div className="ic-worksheet-link-tooltip-row">
        <span className="ic-worksheet-link-tooltip-icon">
          <Globe />
        </span>
        <button
          type="button"
          className="ic-worksheet-link-tooltip-label"
          onClick={() => {
            onHide();
            onFollow(link);
          }}
        >
          {linkLabel(link)}
        </button>
        <div className="ic-worksheet-link-tooltip-actions">
          <button
            type="button"
            className="ic-worksheet-link-tooltip-button"
            title={t("link_tooltip.copy")}
            aria-label={t("link_tooltip.copy")}
            onClick={() => {
              const text =
                link.type === "External" ? link.target : link.location;
              navigator.clipboard?.writeText(text).catch(() => {
                // clipboard access denied or unavailable: nothing to do
              });
            }}
          >
            <Copy />
          </button>
          {/* Dynamic links (created by formulas like HYPERLINK) cannot be edited
            or deleted: only the formula itself can change them. */}
          {onEdit && !link.dynamic && (
            <button
              type="button"
              className="ic-worksheet-link-tooltip-button"
              title={t("link_tooltip.edit")}
              aria-label={t("link_tooltip.edit")}
              onClick={() => {
                onHide();
                onEdit(cell.row, cell.column);
              }}
            >
              <PencilLine />
            </button>
          )}
          {onDelete && !link.dynamic && (
            <button
              type="button"
              className="ic-worksheet-link-tooltip-button"
              title={t("link_tooltip.break")}
              aria-label={t("link_tooltip.break")}
              onClick={() => {
                onHide();
                onDelete(cell.row, cell.column);
              }}
            >
              <Link2Off />
            </button>
          )}
        </div>
      </div>
      {link.tooltip ? (
        <div className="ic-worksheet-link-tooltip-text">{link.tooltip}</div>
      ) : null}
    </div>
  );
};

export default LinkTooltip;
