import { useEffect, useRef } from "react";
import { MenuItem } from "../Menu/MenuItem";
import type { SheetOptions } from "./types";
import "./sheet-list-menu.css";

function isWhiteColor(color: string): boolean {
  return ["", "#FFF", "#FFFFFF"].includes(color);
}

interface SheetListMenuProps {
  onSheetSelected: (index: number) => void;
  sheetOptionsList: SheetOptions[];
  selectedIndex: number;
  /**
   * When false, hidden sheets are not listed: choosing one would unhide it,
   * and a read-only workbook cannot change.
   */
  canEdit: boolean;
}

const SheetListMenu = ({
  onSheetSelected,
  sheetOptionsList,
  selectedIndex,
  canEdit,
}: SheetListMenuProps) => {
  const containerRef = useRef<HTMLDivElement>(null);
  // The sheets in the list, with their index in the workbook
  const listedSheets = sheetOptionsList
    .map((tab, index) => ({ tab, index }))
    .filter(({ tab }) => canEdit || tab.state === "visible");
  const hasColors = listedSheets.some(({ tab }) => !isWhiteColor(tab.color));
  const selectedPosition = listedSheets.findIndex(
    ({ index }) => index === selectedIndex,
  );

  useEffect(() => {
    const frame = requestAnimationFrame(() => {
      const items = containerRef.current?.querySelectorAll<HTMLButtonElement>(
        '[role="menuitemradio"]',
      );
      items?.[selectedPosition]?.focus();
    });
    return () => cancelAnimationFrame(frame);
  }, [selectedPosition]);

  return (
    <div ref={containerRef}>
      {listedSheets.map(({ tab, index }) => (
        <MenuItem
          key={tab.sheetId}
          checked={index === selectedIndex}
          icon={
            hasColors ? (
              <span
                className="ic-sheet-list-menu-color"
                style={{ backgroundColor: tab.color }}
              />
            ) : undefined
          }
          onClick={() => onSheetSelected(index)}
        >
          <span
            className={
              [
                index === selectedIndex && "ic-sheet-list-menu-name--selected",
                tab.state !== "visible" && "ic-sheet-list-menu-name--hidden",
              ]
                .filter(Boolean)
                .join(" ") || undefined
            }
          >
            {tab.name}
          </span>
        </MenuItem>
      ))}
    </div>
  );
};

export default SheetListMenu;
