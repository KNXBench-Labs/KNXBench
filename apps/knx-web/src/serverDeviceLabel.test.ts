/** Display rule for server-provided device names without an ID and for hand-off outcomes. */
import { expect, it } from "vitest";
import { serverDeviceLabel } from "./devicePresentation";
import { downloadHandoff, resolveHandoff } from "./downloadHandoff";
import { translateFor } from "./i18n";
import type { ProjectTree } from "./bindings/ProjectTree";

const tr = (language: "en" | "de") => (k: Parameters<typeof translateFor>[1], p?: Parameters<typeof translateFor>[2]) => translateFor(language, k, p);

it.each([["en", "Unnamed device (ID 7)"], ["de", "Unbenanntes Gerät (ID 7)"]] as const)("labels a blank name by its one candidate (%s)", (language, expected) => {
  expect(serverDeviceLabel(tr(language), " \t", [{ id: 7, name: "" }])).toBe(expected);
});

it("keeps nonblank names exact and blank names as sent without exactly one candidate", () => {
  const t = tr("en");
  expect(serverDeviceLabel(t, " Lamp ", [{ id: 7, name: "" }])).toBe(" Lamp ");
  expect(serverDeviceLabel(t, "", [])).toBe("");
  expect(serverDeviceLabel(t, "", [{ id: 1, name: "" }, { id: 2, name: "" }])).toBe("");
});

it("hand-off keeps raw names and carries the id for the display label", () => {
  const device = (id: number, address: string | null) => ({ id, name: "", address, description: null, com_object_count: 0 });
  const tree = { installations: [{ id: 0, name: "T", topology: [], buildings: [], unassigned: [device(5, null), device(6, "1.1.6")], group_addresses: [], group_ranges: [] }] } as unknown as ProjectTree;
  expect(resolveHandoff(downloadHandoff(tree, 5, 1), tree, "idle")).toEqual({ kind: "noAddress", deviceId: 5, name: "" });
  expect(resolveHandoff(downloadHandoff(tree, 6, 2), tree, "idle")).toEqual({ kind: "selected", deviceId: 6, name: "", address: "1.1.6" });
});
