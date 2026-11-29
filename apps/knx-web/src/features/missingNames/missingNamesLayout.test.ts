/** Keeps the wizard footer reachable: the panel height must fit inside its overlay's inset. */
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";

const css = readFileSync(join(dirname(fileURLToPath(import.meta.url)), "missingNames.css"), "utf8");
const rule = (selector: string) => {
  const start = css.indexOf(`${selector} {`);
  expect(start, selector).toBeGreaterThanOrEqual(0);
  return css.slice(start, css.indexOf("}", start));
};

describe("missing-names wizard layout", () => {
  it("insets the overlay by exactly the room the panel height leaves", () => {
    // Regression (WP-51.4c): the shared 10vh overlay offset pushed the footer below a 900px viewport.
    expect(rule(".search-panel.missing-names-panel")).toContain("max-height: calc(100dvh - 32px);");
    const overlay = rule(".search-overlay:has(> .missing-names-panel)");
    expect(overlay).toContain("box-sizing: border-box;");
    expect(overlay).toContain("padding: 16px;");
  });
});
