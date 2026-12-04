import { expect, test } from "vitest";
import de from "../src/locale/de_de.json";
import en from "../src/locale/en_us.json";
import es from "../src/locale/es_es.json";
import fr from "../src/locale/fr_fr.json";
import it from "../src/locale/it_it.json";

function keys(obj: object, prefix = ""): string[] {
  return Object.entries(obj).flatMap(([k, v]) =>
    typeof v === "object" && v !== null
      ? keys(v, `${prefix}${k}.`)
      : [`${prefix}${k}`],
  );
}

const reference = keys(en).sort();

test("accessible labels used by shared components are translated", () => {
  for (const key of [
    "common.close",
    "common.decrease",
    "common.increase",
    "common.pick_icon",
  ]) {
    expect(reference).toContain(key);
  }
});

test.each([
  ["de_de", de],
  ["es_es", es],
  ["fr_fr", fr],
  ["it_it", it],
])("%s has exactly the keys of en_us", (_name, locale) => {
  expect(keys(locale).sort()).toEqual(reference);
});
