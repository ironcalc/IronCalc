import { Search, SearchX, X } from "lucide-react";
import { Fragment, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { IconButton } from "../../Button/IconButton";
import { Input } from "../../Input/Input";
import "./shortcuts.css";

// Mirrors what the workbook handles (useKeyboardNavigation and the cell editor)
// "Mod" is ⌘ on Mac and Ctrl elsewhere; " / " separates alternatives
const SECTIONS: [string, [string, string][]][] = [
  [
    "navigation",
    [
      ["move", "Arrows"],
      ["move_right", "Tab"],
      ["move_left", "Shift+Tab"],
      ["jump_to_edge", "Mod+Arrows"],
      ["first_column", "Home"],
      ["last_column", "End"],
      ["first_cell", "Mod+Home"],
      ["last_cell", "Mod+End"],
      ["page_up", "PageUp"],
      ["page_down", "PageDown"],
      ["previous_sheet", "Alt+↑"],
      ["next_sheet", "Alt+↓"],
    ],
  ],
  [
    "selection",
    [
      ["extend_selection", "Shift+Arrows"],
      ["extend_to_edge", "Mod+Shift+Arrows"],
      ["extend_to_first", "Mod+Shift+Home"],
      ["extend_to_last", "Mod+Shift+End"],
      ["select_column", "Ctrl+Space"],
      ["select_row", "Shift+Space"],
    ],
  ],
  [
    "editing",
    [
      ["edit_cell", "F2"],
      ["confirm_down", "Enter"],
      ["confirm_up", "Shift+Enter"],
      ["new_line", "Alt+Enter"],
      ["array_formula", "Ctrl+Shift+Enter"],
      ["cycle_reference", "F4"],
      ["cancel", "Esc"],
      ["delete", "Delete"],
      ["copy", "Mod+C"],
      ["cut", "Mod+X"],
      ["paste", "Mod+V"],
      ["undo", "Mod+Z"],
      ["redo", "Mod+Y / Mod+Shift+Z"],
    ],
  ],
  [
    "formatting",
    [
      ["bold", "Mod+B"],
      ["italic", "Mod+I"],
      ["underline", "Mod+U"],
      ["link", "Mod+K"],
    ],
  ],
  [
    "view",
    [
      ["zoom_in", "Mod++"],
      ["zoom_out", "Mod+-"],
      ["zoom_reset", "Mod+0"],
      ["show_shortcuts", "Mod+/"],
    ],
  ],
];

const isMac = /Mac|iPhone|iPad/.test(navigator.userAgent);

// Key names printed differently on non-English keyboards
const TRANSLATED_KEYS = /Arrows|Space|Home|End|PageUp|PageDown|Delete/g;

function formatKeys(combos: string, t: (id: string) => string): string {
  const keys = combos.replace(TRANSLATED_KEYS, (name) =>
    t(`shortcuts.keys.${name}`),
  );
  if (!isMac) {
    return keys.replace(/Mod/g, "Ctrl");
  }
  return keys.replace(/Mod/g, "⌘").replace(/Alt/g, "⌥");
}

function Shortcuts({ onClose }: { onClose: () => void }) {
  const { t } = useTranslation();
  const [searchQuery, setSearchQuery] = useState("");
  const searchRef = useRef<HTMLInputElement>(null);
  useEffect(() => {
    searchRef.current?.focus();
  }, []);

  // Matches the action's name or its keys; sections left empty are dropped
  const query = searchQuery.trim().toLowerCase();
  const sections = SECTIONS.map(
    ([section, shortcuts]): (typeof SECTIONS)[number] => [
      section,
      shortcuts.filter(([action, keys]) =>
        `${t(`shortcuts.actions.${action}`)} ${formatKeys(keys, t)}`
          .toLowerCase()
          .includes(query),
      ),
    ],
  ).filter(([, shortcuts]) => shortcuts.length > 0);

  return (
    <div className="ic-shortcuts-container">
      <div className="ic-shortcuts-header">
        <span>{t("shortcuts.title")}</span>
        <IconButton
          icon={<X />}
          aria-label={t("shortcuts.close")}
          onClick={onClose}
        />
      </div>
      <div className="ic-shortcuts-search">
        <Input
          ref={searchRef}
          type="text"
          size="sm"
          value={searchQuery}
          onChange={(e) => setSearchQuery(e.target.value)}
          // The workbook only hears Ctrl+/ while it has the focus
          onKeyDown={(e) => {
            if ((e.ctrlKey || e.metaKey) && e.key === "/") {
              e.preventDefault();
              onClose();
            }
          }}
          placeholder={t("shortcuts.search_placeholder")}
          aria-label={t("shortcuts.search_placeholder")}
          startAdornment={<Search />}
        />
      </div>
      <div className="ic-shortcuts-content">
        {sections.length === 0 && (
          <div className="ic-shortcuts-empty">
            <div className="ic-shortcuts-empty-icon">
              <SearchX />
            </div>
            {t("shortcuts.no_search_results")}
          </div>
        )}
        {sections.map(([section, shortcuts]) => (
          <section className="ic-shortcuts-section" key={section}>
            <h3 className="ic-shortcuts-title">
              {t(`shortcuts.sections.${section}`)}
            </h3>
            <dl className="ic-shortcuts-list">
              {shortcuts.map(([action, keys]) => (
                <div className="ic-shortcuts-list-row" key={action}>
                  <dt>{t(`shortcuts.actions.${action}`)}</dt>
                  <dd>
                    {formatKeys(keys, t)
                      .split(" / ")
                      .map((combo) => (
                        <span className="ic-shortcuts-combo" key={combo}>
                          {/* A trailing "+" is the key itself, as in "Ctrl++" */}
                          {combo.split(/\+(?=.)/).map((name, index) => (
                            <Fragment key={name}>
                              {index > 0 && "+"}
                              <kbd>{name}</kbd>
                            </Fragment>
                          ))}
                        </span>
                      ))}
                  </dd>
                </div>
              ))}
            </dl>
          </section>
        ))}
      </div>
    </div>
  );
}

export default Shortcuts;
