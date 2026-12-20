/** Verifies validation request limits and response admission. */
import { describe, expect, it, vi } from "vitest";
import { DevconfValidateError, encodeBytes, validateDevconf } from "./validateClient";

const view = { valid: true, moduleId: "m", moduleVersion: "1", requiresDirectory: true, directory: null, summary: { invalid: 0, unresolved: 1, warnings: 0, resolved: 0 }, findings: [{ class: "unresolved", path: "/a", rule: null, message: "x", index: null }], omitted: 0 };
const reply = (body: unknown, status = 200) => vi.fn().mockResolvedValue(new Response(JSON.stringify(body), { status })) as unknown as typeof fetch;
const bytes = (s: string) => new TextEncoder().encode(s);

describe("validateDevconf", () => {
  it("posts base64url members and omits an absent directory", async () => {
    const transport = reply(view);
    await expect(validateDevconf({ module: bytes("{}"), document: bytes("{}") }, transport)).resolves.toEqual(view);
    const call = (transport as unknown as ReturnType<typeof vi.fn>).mock.calls[0];
    expect(call[0]).toBe("/api/devconf/validate");
    expect(JSON.parse(call[1].body)).toEqual({ moduleB64: encodeBytes(bytes("{}")), documentB64: encodeBytes(bytes("{}")) });
  });
  it("sends the directory when given", async () => {
    const transport = reply(view);
    await validateDevconf({ module: bytes("{}"), document: bytes("{}"), directory: bytes("[]") }, transport);
    expect(JSON.parse((transport as unknown as ReturnType<typeof vi.fn>).mock.calls[0][1].body).directoryB64).toBe(encodeBytes(bytes("[]")));
  });
  it.each([["module", 256 * 1024], ["directory", 256 * 1024], ["document", 1024 * 1024]] as const)("admits %s at the cap and refuses one byte more locally", async (member, cap) => {
    const transport = reply(view);
    const input = { module: bytes("{}"), document: bytes("{}") };
    await expect(validateDevconf({ ...input, [member]: new Uint8Array(cap) }, transport)).resolves.toEqual(view);
    await expect(validateDevconf({ ...input, [member]: new Uint8Array(cap + 1) }, transport)).rejects.toMatchObject({ kind: "devconfTooLarge" });
    expect(transport).toHaveBeenCalledTimes(1);
  });
  it("surfaces server refusals with their kind", async () => {
    await expect(validateDevconf({ module: bytes("{}"), document: bytes("{}") }, reply({ error: "bad", kind: "devconfModuleInvalid" }, 422))).rejects.toMatchObject({ message: "bad", kind: "devconfModuleInvalid", status: 422 });
  });
  it("rejects unknown members, classes and bad counts", async () => {
    for (const broken of [{ ...view, extra: 1 }, { ...view, findings: [{ ...view.findings[0], class: "fatal" }] }, { ...view, summary: { ...view.summary, invalid: -1 } }, { ...view, directory: { id: "d" } }]) {
      await expect(validateDevconf({ module: bytes("{}"), document: bytes("{}") }, reply(broken))).rejects.toBeInstanceOf(DevconfValidateError);
    }
  });
  it("rejects a resolved row with a non-integer, string, unsafe or missing index", async () => {
    const resolved = { class: "resolved", path: "/a", rule: null, message: "x", index: 60 };
    const { index: _omit, ...withoutIndex } = resolved;
    for (const broken of [{ ...resolved, index: 1.5 }, { ...resolved, index: "60" }, { ...resolved, index: Number.MAX_SAFE_INTEGER + 1 }, withoutIndex]) {
      await expect(validateDevconf({ module: bytes("{}"), document: bytes("{}") }, reply({ ...view, findings: [broken] }))).rejects.toBeInstanceOf(DevconfValidateError);
    }
  });
});
