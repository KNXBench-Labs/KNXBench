/** Presentation-only caption safety; positional values are resolved exclusively by the server. */
import type { TextFill } from "./bindings/TextFill";
import type { Translate, TranslatableKey } from "./i18n";

export interface ParameterCaptionSource {
  label: string | null;
  labelFill?: TextFill | null;
}

/** Owner wording (29 Nov 2026) for the two empty-value origins; others share the com-table text. */
function fillKey(source: TextFill["source"]): TranslatableKey {
  return source === "EmptyValue" || source === "TemplateDefault" ? `parameters.caption.fill.${source}` : `comTable.textFill.${source}`;
}

/**
 * Conservative display policy: even resolved values may contain literal delimiters.
 * Keep the result and provenance in the tooltip; never parse or substitute here.
 */
export function parameterCaption(source: ParameterCaptionSource, fallback: string, t: Translate) {
  const { label, labelFill } = source;
  const unreadable = !label?.trim() || label.trim() === "#" || label.includes("{{") || label.includes("}}");
  const explanation = labelFill
    ? `${t(fillKey(labelFill.source))}\n${t("comTable.textFill.template", { value: labelFill.template })}`
    : "";
  return {
    label: unreadable ? fallback : label!,
    title: [unreadable ? t("parameters.caption.unavailable", { value: label ?? "" }) : "", explanation].filter(Boolean).join("\n") || undefined,
  };
}
