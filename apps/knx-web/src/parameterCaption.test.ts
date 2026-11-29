/** Caption fallbacks preserve source evidence without interpreting manufacturer templates. */
import { describe, expect, it } from "vitest";
import { parameterCaption } from "./parameterCaption";
import { messages } from "./messages/en";
import { translateFor, type Translate } from "./i18n";

const t: Translate = (key, values) => translateFor("en", key, values);

describe("parameterCaption", () => {
  it("shows filled values verbatim and explains their exact source", () => {
    for (const source of ["StoredValue", "ProductDefault", "TemplateDefault", "EmptyValue"] as const) {
      const caption = parameterCaption({ label: "Functions: Kitchen", labelFill: { template: "Functions: {{0}}", source } }, "Group", t);
      expect(caption.label).toBe("Functions: Kitchen");
      const key = source === "EmptyValue" || source === "TemplateDefault" ? `parameters.caption.fill.${source}` : `comTable.textFill.${source}`;
      expect(caption.title).toContain(messages[key as keyof typeof messages]);
      expect(caption.title).toContain("Functions: {{0}}");
    }
  });

  it.each([
    ["en", "EmptyValue", "Placeholder filled with the empty parameter value"],
    ["en", "TemplateDefault", "Placeholder filled with the template's default value"],
    ["de", "EmptyValue", "Platzhalter mit leerem Parameterwert gefüllt"],
    ["de", "TemplateDefault", "Platzhalter mit Standardwert der Vorlage gefüllt"],
  ] as const)("%s words the %s origin as the owner decided, below the template line", (language, source, wording) => {
    const translate: Translate = (key, values) => translateFor(language, key, values);
    const caption = parameterCaption({ label: "Küche", labelFill: { template: "{{0}}", source } }, "Group", translate);
    expect(caption.title?.split("\n")[0]).toBe(wording);
  });

  it("describes no substitution source for a plain translated caption without a fill", () => {
    for (const labelFill of [undefined, null]) {
      const caption = parameterCaption({ label: "Küche übersetzt", labelFill }, "Group", t);
      expect(caption.label).toBe("Küche übersetzt");
      expect(caption.title).toBeUndefined();
    }
  });

  it.each([
    ["en", "Fallback caption shown", "literal delimiters in resolved values"],
    ["de", "Ersatztitel", "wörtlichen Klammern in aufgelösten Werten"],
  ] as const)("%s explains conservative delimiter fallback without changing resolver provenance", (language, policy, literalExplanation) => {
    for (const [label, template, source] of [
      ["Kitchen {{North}}", "{{0}}", "StoredValue"],
      ["Kitchen / {{1:Keep}}", "{{0}} / {{1:Keep}}", "StoredValue"],
      ["Kitchen / {{1:Keep}}", "{{0}} / {{1:Keep}}", "ProductDefault"],
    ] as const) {
      const input = { label, labelFill: { template, source } };
      const before = structuredClone(input);
      const translate: Translate = (key, values) => translateFor(language, key, values);
      const caption = parameterCaption(input, "Group 1", translate);
      expect(caption.label).toBe("Group 1");
      expect(caption.title).toContain(policy);
      expect(caption.title).toContain(literalExplanation);
      expect(caption.title).not.toMatch(/unresolved|unaufgelöst/i);
      expect(caption.title).toContain(label);
      expect(caption.title).toContain(template);
      expect(caption.title).toContain(translate(`comTable.textFill.${source}`));
      expect(input).toEqual(before);
    }
  });

  it("keeps missing references explicit and never guesses the template's default", () => {
    for (const source of ["NoReference", "UnknownParameter", "NotTextParameter", "Undecided"] as const) {
      const input = { label: "{{0:Not verified}}", labelFill: { template: "{{0:Not verified}}", source } };
      const caption = parameterCaption(input, "Group 3", t);
      expect(caption.label).toBe("Group 3");
      expect(caption.title).toContain(messages[`comTable.textFill.${source}`]);
      expect(input.label).toBe("{{0:Not verified}}");
    }
  });

  it("safely labels unsupported, malformed, empty and marker-only captions without changing them", () => {
    for (const label of [null, "", "   ", "#", " # ", "{{0}}", "{{1:Keep}}", "a {{unclosed", "stray }}"]) {
      const input = { label };
      const caption = parameterCaption(input, "Group 2", t);
      expect(caption.label).toBe("Group 2");
      expect(caption.title).toContain("caption");
      expect(input.label).toBe(label);
    }
    expect(parameterCaption({ label: "Function #1" }, "Group", t)).toEqual({ label: "Function #1", title: undefined });
  });
});
