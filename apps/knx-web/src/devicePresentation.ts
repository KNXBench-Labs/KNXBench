/** Display-only device names shared by every device consumer; stored names stay untouched. */
import { isBlankName } from "./blankName";
import type { Translate } from "./i18n";

/** The exact nonblank name; a blank one shows an unnamed marker with the stable ID. */
export function deviceLabel(t: Translate, device: { id: number; name: string }): string {
  return isBlankName(device.name) ? t("device.unnamed", { id: device.id }) : device.name;
}

/**
 * A server-provided name that carries no device ID: nonblank stays exact; a blank one takes the
 * fallback of its one project candidate (matched by physical address), else stays as sent.
 */
export function serverDeviceLabel(t: Translate, name: string, candidates: ReadonlyArray<{ id: number; name: string }>): string {
  if (!isBlankName(name)) return name;
  return candidates.length === 1 ? deviceLabel(t, { id: candidates[0].id, name }) : name;
}
