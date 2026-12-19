# ADR 0195: Open mapping contract between device-configuration modules and the open coupler object directory

Date: 2026-12-19
Status: Accepted
Session: WP-42.5 (planning)

## Context

Verified (repository documents): device configuration modules are declarative
data packages ([ADR-0175](0175-device-configuration-modules-are-declarative-data.md),
[contract](../contracts/device-configuration-modules.md)). A module has `id`,
`version`, SHA-256 identity, `document`, `rules`, `exports`. Stored documents
are opaque bytes next to the module identity; module validation is a separate
level that project edit routes do not run. Nothing in the contract talks to a
device, and downloading a configuration is out of scope.

Verified (owner statements, not re-checked against the private firmware
repository): the first module (operating unit controls, maintained in the
private firmware repository) binds menu rows, keys and LEDs through `bindings`
records `{id, kind, object, encoding, feedback_object, feedback_encoding,
payload[2], min, max}`. `object` is an integer 0..205 (resolved range
0x3A..0xCD, 0 = unresolved). Owner decision Q14 (15 November 2026): bindings
use explicitly entered object numbers only; today these are fictional, no real
coupler object meanings, DPTs or group addresses are admitted, and SEND refuses
unresolved profiles.

Owner decision, 19 December 2026 (option A): the coupler side gets its **own
open object-directory module**, an open, versioned, declarative data package
naming the communication objects (index, size, flags, DPT) of the open
firmware. The firmware is a fully open replacement system; no closed vendor
tool or its data is a source or a model for this work.

Assumed: the firmware side can export or hand-maintain such a directory and
ships a validator that can be run differentially against KNXBench's.

## Decision

**(a) Module kind.** A second declarative package kind, `object-directory`
(`format: knxbench-object-directory`, `format_version: 1`), with `id`, `version`
(`MAJOR.MINOR.PATCH`, as modules), `title`, and `entries`. It is identified by
`id` + `version` + SHA-256 of the package bytes, using the same strict JSON and
size rules as module packages. It is authored and versioned by the firmware
side; KNXBench only reads it. A device configuration module declares which
directory it may bind against (`requires_directory: {id, version_range}`, new
optional member; format bump of modules to 2 when added, v1 modules stay valid).
Entry members: `key` (stable symbolic key, 1..64 bytes `[a-z0-9]` then
`[a-z0-9._-]`, unique, never reused for a different meaning), `index` (integer
object number), `size_bits` (1..112 for the KNX object size classes the
firmware supports, exact list fixed by the firmware owner), `direction`
(`read_only` | `write_only` | `read_write`; maps to the firmware's
communication/read/write/transmit flags, exact flag mapping pending), `dpt`
(main[.sub], or `none`), `title`, optional `deprecated_by` (a key).

**(b) Binding reference.** A binding may carry exactly one of `object` (raw
number, unchanged semantics: Q14 path stays valid and needs no directory) or
`object_key` (new, string). Same for `feedback_object` / `feedback_object_key`.
With a directory, the key resolves to `index`, and the numeric object is
derivable (and exported as today, so the firmware byte layout is unchanged).
Both present, or a key that is not in the bound directory, is a validation
error. A raw number that matches a directory index is accepted and reported as
an informational hint (`rawNumberHasKey`), never rewritten automatically.

**(c) Compatibility checks** (rules run during module validation, with the
directory as a second input; all produce reported findings, none drops data):

| Rule | Result |
| --- | --- |
| key not in directory / directory absent | `unresolved`: reported, stays unresolved (maps to today's 0 = unresolved); SEND-style export refuses, as today |
| `kind` needs a command (`bool`, `value`, `scene`, dim/blind/step) but entry is `read_only` | error |
| `feedback_*` entry is `write_only` | error |
| payload/`encoding` width vs `size_bits` (`u8` vs 8, `i16le` vs 16, `literal2` vs 16) | error on mismatch, not on smaller-fits-larger unless the directory says `size_class` permits |
| `kind` vs `dpt` (for example `dim_*` needs a 4-bit dimming DPT 3.007, `bool` needs 1.xxx) | error; `dpt: none` entries are permitted only with explicit `encoding` and report a warning |
| entry `deprecated_by` set | warning with the replacement key |

Unknown stays visible: every reference ends in `resolved`, `unresolved`
(missing directory or key) or `invalid`, and the editor/CLI lists all three.

**(d) Group addresses.** Recommendation: the profile stores object references
only, never group addresses. Group addresses are KNXBench project data (group
objects linked to group addresses through the normal project model, undoable
commands, ADR-0039); the directory entry's index is the join point. Reasons:
one source of truth for addressing, so renaming/renumbering a GA needs no
profile edit; profiles stay reusable across projects; the module/project
separation chosen on 15 November 2026 is kept; and the profile does not need a
second GA-consistency check. Cost: a GA-to-object link is shown from the
project side, so the editor must display the linked GAs read-only next to each
binding.

**(e) Versioning and stored documents.** Directory `MAJOR` changes may remove
or retype keys; `MINOR` only adds keys; `PATCH` only fixes titles. A module's
`requires_directory` range expresses what it was tested with. Stored
documents stay opaque bytes as today and are never rewritten because a
directory is missing or changed: with the directory missing or out of range
the document is shown read-only with all key references `unresolved`; after a
directory change, validation is re-run on demand and findings are listed.
Migration of a document to a newer module/directory is an explicit user action
producing a new document through the normal replace command, with a preview
of changed bindings. The project stores the directory identity
(`id`, `version`, SHA-256) next to the module identity only when a later schema
decision approves it (open question 3); until then validation takes the
directory from the installed package set.

**(f) Test plan.** Golden vectors: valid directory, valid binding set with
keys and raw numbers, exported bytes byte-identical to the raw-number
equivalent. Differential test: the same (module, directory, document) triples
through KNXBench's validator and the firmware validator, equal findings by
code and path. Negative cases: duplicate key, duplicate index, key reuse
between versions, size mismatch, read-only used as command, DPT/kind mismatch,
both `object` and `object_key`, unknown key, missing directory, directory out
of range, oversize package, duplicate JSON members, `-0`, deprecated key.

**(g) Non-goals.** No download or SEND to a device, no bus, USB or flash access;
no real device claims beyond what the firmware's directory states; no group
addresses in the profile; no EIS/DPT inference from names; no import of any
closed vendor data or tool and no mimicry of one; no automatic rewrite of
stored documents; no change to Q14 raw-number bindings.

## Alternatives considered

- **Observe a closed device/tool for the object list**: rejected by the owner
  decision; not open, not reproducible.
- **Embed the directory inside each module**: keeps one file, but duplicates
  data per module and lets modules disagree about the same firmware. Not chosen.
- **Store group addresses in the profile**: allows one-file export but creates
  a second addressing source of truth. Not chosen (see d).
- **Replace `object` with keys only**: breaks Q14 and v1 documents. Not chosen.

## Consequences

- Easier: bindings are readable and survive renumbering; checks catch size,
  direction and DPT mistakes before any export.
- Harder: a second package kind, a module format bump, a second validator input
  and a differential test dependency on the firmware repository.
- Must be enforced: v1 modules/documents validate exactly as before; no stored
  byte is changed by validation; the directory format is strict like modules.

## Owner decisions (19 December 2026)

Question 4 was answered by the owner; the owner delegated the rest to the
architect ("decide what makes sense"). Recorded decisions:

1. **Size classes and flags:** an entry carries explicit `size_bits` limited to
   the standard KNX object size classes (1..8 bit, 2, 3, 4, 6, 8, 10, 14 bytes)
   and an optional `flags` string (`C R W T U`) kept verbatim. `direction` is
   derived from the flags by a fixed table; the firmware owner may tighten the
   list per directory version.
2. **`dpt`:** mandatory member. The value `none` stays allowed and yields a
   warning (explicit encoding required).
3. **Directory identity:** installation-wide for now, no project schema bump.
   Revisit when a stored document needs to pin a directory.
4. **Group addresses:** accepted, not stored in profiles (owner).
5. **First module:** stays on raw object numbers; moving to `object_key` is an
   explicit migration step once a directory exists.
6. **Location and sign-off:** the authoritative directory lives with the
   firmware (open repository); KNXBench ships only a fictional demo directory
   for docs and tests. The firmware owner signs off directory versions.

Implementation of WP-42.5 stays offline (validator, CLI, editor display, tests);
no device, bus, USB or flash access.

## Amendment 2026-12-19 (WP-42.5 slice 1)

Status stays Accepted. Two points of (b) are refined by the implementation:

- "Exactly one of `object` and `object_key`" is **not** an engine validation error. Exclusivity is
  an ordinary module rule by design (see "Exclusivity is a module rule" in
  `docs/contracts/object-directory.md`), because modules differ in how they pair the two members.
  The demo module enforces it with the rule `one-binding`.
- The `rawNumberHasKey` hint is reported in finding class `warning` (allowed on export, document
  stays valid), not as a separate informational class.

