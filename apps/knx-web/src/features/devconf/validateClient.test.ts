import { describe, expect, it, vi } from "vitest";
import { DevconfValidateError, encodeBytes, validateDevconf } from "./validateClient";

const view = { valid: true, moduleId: "m", moduleVersion: "1", requiresDirectory: true, directory: null, summary: { invalid: 0, unresolved: 1, warnings: 0, resolved: 0 }, findings: [{ class: "unresolved", path: "/a", rule: null, message: "x" }], omitted: 0 };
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
  it("refuses oversize input before any request", async () => {
    const transport = reply(view);
    await expect(validateDevconf({ module: new Uint8Array(1024 * 1024 + 1), document: bytes("{}") }, transport)).rejects.toMatchObject({ kind: "devconfTooLarge" });
    expect(transport).not.toHaveBeenCalled();
  });
  it("surfaces server refusals with their kind", async () => {
    await expect(validateDevconf({ module: bytes("{}"), document: bytes("{}") }, reply({ error: "bad", kind: "devconfModuleInvalid" }, 422))).rejects.toMatchObject({ message: "bad", kind: "devconfModuleInvalid", status: 422 });
  });
  it("rejects unknown members, classes and bad counts", async () => {
    for (const broken of [{ ...view, extra: 1 }, { ...view, findings: [{ ...view.findings[0], class: "fatal" }] }, { ...view, summary: { ...view.summary, invalid: -1 } }, { ...view, directory: { id: "d" } }]) {
      await expect(validateDevconf({ module: bytes("{}"), document: bytes("{}") }, reply(broken))).rejects.toBeInstanceOf(DevconfValidateError);
    }
  });
});
