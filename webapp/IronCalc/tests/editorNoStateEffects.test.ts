import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { expect, test } from "vitest";

// The cell editor must not set state from an effect keyed on the caret or the
// text. Each caret move commits, the effect then sets state again, and React
// counts every commit that leaves an update behind as a nested update: fast
// Up/Down in the cell editor hit "Maximum update depth exceeded". The
// formula helper's state is reset in the handlers instead. The test setup has
// no DOM, so this inspects the source.
const source = readFileSync(
  resolve(__dirname, "../src/components/Editor/Editor.tsx"),
  "utf8",
);

/** Every `useEffect(() => { ... }, [deps])` with its body and dependencies */
function effects(code: string): { body: string; deps: string }[] {
  const found: { body: string; deps: string }[] = [];
  const start = /useEffect\(\s*\(\)\s*=>\s*\{/g;
  for (let match = start.exec(code); match; match = start.exec(code)) {
    let depth = 1;
    let i = match.index + match[0].length;
    while (depth > 0 && i < code.length) {
      if (code[i] === "{") {
        depth += 1;
      }
      if (code[i] === "}") {
        depth -= 1;
      }
      i += 1;
    }
    const body = code.slice(match.index + match[0].length, i - 1);
    const deps = /^\s*,\s*\[([^\]]*)\]/.exec(code.slice(i))?.[1] ?? "";
    found.push({ body, deps });
  }
  return found;
}

test("no effect keyed on the caret sets state", () => {
  const keyedOnCursor = effects(source).filter(({ deps }) =>
    /\bcursor\b/.test(deps),
  );
  expect(keyedOnCursor).toEqual([]);
});

test("the helper's state is never reset from an effect keyed on the text", () => {
  for (const { body, deps } of effects(source)) {
    if (/\btext\b/.test(deps)) {
      expect(body).not.toMatch(/setHelper(Selected|Dismissed)/);
    }
  }
});

test("a caret move and a text edit reset the helper in their handlers", () => {
  const onSelect = /onSelect=\{\(event\) => \{([\s\S]*?)\}\}/.exec(source)?.[1];
  expect(onSelect).toMatch(/setCursor\(/);
  expect(onSelect).toMatch(/setHelperSelected\(0\)/);
  const onChange =
    /const onChange = useCallback\(\(\) => \{([\s\S]*?)\n {2}\}, \[/.exec(
      source,
    )?.[1];
  expect(onChange).toMatch(/setHelperSelected\(0\)/);
  expect(onChange).toMatch(/setHelperDismissed\(false\)/);
});
