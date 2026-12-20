/** Read-only list of the project group addresses linked to the object a resolved key points at. */
import { useTranslate } from "./i18n";
import type { ComObjectNode } from "./bindings/ComObjectNode";

/** Most group addresses listed per object; the rest is counted, never dropped silently. */
export const MAX_LISTED_GAS = 20;

export function LinkedGroupAddresses({ index, comObjects }: { index: number | null; comObjects: readonly ComObjectNode[] }) {
  const t = useTranslate();
  if (index === null) return null;
  const matches = comObjects.filter((o) => o.number === index);
  if (matches.length === 0) return <span className="device-config-ga" data-ga-state="noObject"> — {t("deviceConfig.ga.noObject", { index: String(index) })}</span>;
  return <>{matches.map((o, n) => {
    const shown = o.links.slice(0, MAX_LISTED_GAS);
    return (
      <span key={o.id} className="device-config-ga" data-ga-state={o.links.length === 0 ? "noLinks" : "linked"}>
        {" — "}{t("deviceConfig.ga.object", { index: String(index) })}
        {matches.length > 1 && <> ({t("deviceConfig.ga.duplicate", { n: String(n + 1), count: String(matches.length) })})</>}
        {": "}
        {o.links.length === 0 ? t("deviceConfig.ga.noLinks") : (
          <>
            {shown.map((l, i) => <span key={`${i}-${l.ga_id}-${l.direction}`}>{i > 0 && ", "}<code>{l.address ?? `#${l.ga_id}`}</code>{l.name ? ` ${l.name}` : ""} ({l.direction})</span>)}
            {o.links.length > shown.length && <> {t("deviceConfig.ga.omitted", { count: String(o.links.length - shown.length) })}</>}
          </>
        )}
      </span>
    );
  })}</>;
}
