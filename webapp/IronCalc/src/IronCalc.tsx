import type { Model } from "@ironcalc/wasm";
import {
  forwardRef,
  useEffect,
  useImperativeHandle,
  useLayoutEffect,
  useRef,
} from "react";
import { I18nextProvider } from "react-i18next";
import type { CollabProvider } from "./collab/CollabProvider.ts";
import Workbook from "./components/Workbook/Workbook.tsx";
import type { WorkbookActions } from "./components/Workbook/workbookActions";
import { WorkbookState } from "./components/workbookState.ts";
import i18n from "./i18n";
import "./theme/theme.css";
import "./index.css";
import {
  type PartialIronCalcThemeVariables,
  setThemeVariables,
  unsetThemeVariables,
} from "./theme";

interface IronCalcProperties {
  model: Model;
  themeVariables?: PartialIronCalcThemeVariables;
  rootContainer?: HTMLElement | null;
  /** When false, renders without the toolbar, the formula bar is read-only and all edits are blocked. */
  canEdit?: boolean;
  /** When set, remote collaboration updates repaint the workbook. */
  collabProvider?: CollabProvider;
}

export interface IronCalcHandle {
  setLanguage: (language: string) => void;
  readonly workbook: WorkbookActions | null;
}

const IronCalc = forwardRef<IronCalcHandle, IronCalcProperties>(
  (
    { themeVariables, model, rootContainer, canEdit = true, collabProvider },
    ref,
  ) => {
    const root = rootContainer ?? document.body;
    const workbookRef = useRef<WorkbookActions>(null);
    useEffect(() => {
      if (root.classList.contains("ic-root")) {
        console.warn("rootContainer already in use:", root);
      }
      root.classList.add("ic-root");
      return () => root.classList.remove("ic-root");
    }, [root]);

    useLayoutEffect(() => {
      if (themeVariables) {
        setThemeVariables(themeVariables, root);
        return () => unsetThemeVariables(root);
      }
    }, [root, themeVariables]);

    useImperativeHandle(ref, () => ({
      setLanguage(language: string) {
        if (i18n.language !== language) {
          i18n.changeLanguage(language);
          const lang = language.split("-")[0];
          model.setLanguage(lang);
        }
      },
      // A getter so the host always sees the actions of the latest render
      get workbook() {
        return workbookRef.current;
      },
    }));

    return (
      <div className="ic-widget">
        <I18nextProvider i18n={i18n}>
          <Workbook
            ref={workbookRef}
            model={model}
            workbookState={new WorkbookState()}
            canEdit={canEdit}
            collabProvider={collabProvider}
          />
        </I18nextProvider>
      </div>
    );
  },
);

IronCalc.displayName = "IronCalc";

export default IronCalc;
