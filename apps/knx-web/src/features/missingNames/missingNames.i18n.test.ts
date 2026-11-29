/** WP-51.4l: every missing-names message exists, is translated and keeps its placeholders. */
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { messages as en } from "../../messages/en";
import { messages as de } from "../../messages/de";
import { messages as bar } from "../../messages/bar";
import { messages as tlh } from "../../messages/tlh";
import { GAP_DETAIL_CODES } from "./client";

type Catalogue = Record<string, string>;
const PREFIX = "missingNames.";
const slice = (catalogue: Catalogue) => Object.entries(catalogue).filter(([key]) => key.startsWith(PREFIX));
const EN = Object.fromEntries(slice(en));
const DE = Object.fromEntries(slice(de));
// Language-neutral text that is legitimately the same in English and German.
const SAME_IN_BOTH = new Set(["missingNames.stableId", "missingNames.source"]);
const placeholders = (text: string) => (text.match(/\{[A-Za-z0-9_]+\}/g) ?? []).slice().sort().join("|");

describe("missing-names translations (WP-51.4l)", () => {
  it("has a non-trivial message set in the full catalogues", () => {
    expect(Object.keys(EN).length).toBeGreaterThan(50);
  });

  it("German defines exactly the English keys, none empty", () => {
    expect(Object.keys(DE).sort()).toEqual(Object.keys(EN).sort());
    for (const [key, text] of [...Object.entries(EN), ...Object.entries(DE)]) expect(text.trim(), key).not.toBe("");
  });

  it("German differs from English except for language-neutral text", () => {
    const same = Object.keys(EN).filter(key => EN[key] === DE[key] && !SAME_IN_BOTH.has(key));
    expect(same).toEqual([]);
  });

  it("German keeps the English placeholders", () => {
    const bad = Object.keys(EN).filter(key => placeholders(EN[key]!) !== placeholders(DE[key]!));
    expect(bad).toEqual([]);
  });

  it("the fun packs only carry known keys, with English placeholders and no empty text", () => {
    for (const [name, pack] of [["bar", bar], ["tlh", tlh]] as const) {
      for (const [key, text] of slice(pack)) {
        expect(EN[key], `${name} ${key}`).toBeDefined();
        expect(text.trim(), `${name} ${key}`).not.toBe("");
        expect(placeholders(text), `${name} ${key}`).toBe(placeholders(EN[key]!));
      }
    }
  });

  it("every missing-names key used by the wizard sources exists in English", () => {
    const used = new Set<string>();
    for (const file of readdirSync(__dirname)) {
      if (!/\.tsx?$/.test(file) || /\.test(-fixtures|\.)/.test(file) || /\.test\./.test(file)) continue;
      const source = readFileSync(join(__dirname, file), "utf8");
      for (const match of source.matchAll(/["'`](missingNames\.[A-Za-z0-9.]+)["'`]/g)) used.add(match[1]!);
    }
    expect(used.size).toBeGreaterThan(20);
    // A plural family is used by its stem (`stem.one` / `stem.other`).
    const known = (key: string) => EN[key] !== undefined || Object.keys(EN).some(name => name.startsWith(`${key}.`));
    expect([...used].filter(key => !known(key))).toEqual([]);
  });

  // WP-51.4o: the client's code list and English text match the server's `GapDetailCode`.
  it("covers exactly the server's gap detail codes with its English text", () => {
    const rust = readFileSync(join(__dirname, "../../../../../crates/knx-edit/src/missing_names.rs"), "utf8");
    const body = rust.slice(rust.indexOf("impl GapDetailCode {"));
    const arms = [...body.slice(0, body.indexOf("\n}\n")).matchAll(/Self::([A-Za-z]+) =>\s*\{?\s*"([^"]+)"/g)];
    const snake = (name: string) => name.replace(/(?<!^)([A-Z])/g, "_$1").toLowerCase();
    const server = Object.fromEntries(arms.map(([, name, text]) => [snake(name!), text]));
    expect(Object.keys(server).length).toBeGreaterThan(20);
    expect([...GAP_DETAIL_CODES].sort()).toEqual(Object.keys(server).sort());
    for (const code of GAP_DETAIL_CODES) expect(EN[`missingNames.gapDetail.${code}`], code).toBe(server[code]);
  });
});
