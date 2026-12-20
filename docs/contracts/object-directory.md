# Object directory

Status: WP-42.5 slices 1 (format, engine, CLI) and 2 (stateless validate route, read-only findings
display). A differential test of the controls module against the firmware validator ran offline
(20 December 2026); key resolution against a directory is not covered by it.
Decision: [ADR-0195](../adr/0195-open-object-directory-mapping-contract.md).

An **object directory** is an open, versioned, declarative list of the communication objects a
firmware exposes: a symbolic key, the object number, the size, the flags and the datapoint type.
A device configuration module ([contract](device-configuration-modules.md), format version 2) may
refer to an object by key instead of by number. KNXBench contains no code for any particular
device and no directory content; the files in the test fixtures are fictional.

## Package

```json
{
  "format": "knxbench-object-directory",
  "format_version": 1,
  "id": "example.demo-objects",
  "version": "1.2.0",
  "title": "Demo object directory (fictional)",
  "entries": [
    { "key": "demo.switch.cmd", "index": 60, "size_bits": 1, "flags": "CWT",
      "dpt": "1.001", "title": "Demo switch command" }
  ]
}
```

Strict admission as for modules: UTF-8, one JSON value, no duplicate member names, integers only
(`-0` refused), at most **262144 bytes**, unknown members refused. `id` and `version` follow the
module rules (`MAJOR.MINOR.PATCH`, 0..65535, no leading zeros). 1..4096 entries.

| Entry member | Rule |
| --- | --- |
| `key` | 1..64 bytes, `[a-z0-9]` first, then `[a-z0-9._-]`; unique |
| `index` | integer 0..65535; unique |
| `size_bits` | one of the KNX size classes: 1..8, 16, 24, 32, 48, 64, 80, 112 (bits; 2, 3, 4, 6, 8, 10 and 14 bytes) |
| `flags` | *optional*; 1..5 distinct letters of `C R W T U`, kept verbatim |
| `dpt` | **mandatory**; `main` or `main.sub` (digits, main 1..999 without leading zero, sub 1..4 digits) or `none` |
| `title` | 1..80 printable characters |
| `deprecated_by` | *optional*; key of another entry; no self reference and no cycle |

A directory with any violation is refused as a whole. `dpt` `none` loads and yields a
**warning** (`Directory::warnings`, listed by `check-directory`): bindings to such an object need an
explicit encoding.

## Derived direction

`direction` is not stored; it is derived from `flags` by a fixed table. Only `R` and `W` decide;
`C`, `T` and `U` never change it.

| `flags` | `direction` |
| --- | --- |
| contains `R`, no `W` | `read_only` |
| contains `W`, no `R` | `write_only` |
| contains both `R` and `W` | `read_write` |
| neither (no `flags` member, or only `C`/`T`/`U`) | `read_write` |

## Binding in modules

Module format version 2 declares the needed directory and uses keys:

```json
"requires_directory": { "id": "example.demo-objects", "version_range": ">=1.0.0 <2.0.0" }
```

`version_range` is exactly `>=LOW <HIGH`: two full `MAJOR.MINOR.PATCH` versions, one space between,
`LOW < HIGH`; a version matches when `LOW <= version < HIGH`. Nothing else is accepted.

A document member or table column of type `object_key` holds a key text; the empty text means "no
key" (the module may offer a raw `object` number beside it and require, by an ordinary rule, that
exactly one is set). The expression `{"entry": E}` returns the directory entry of key `E`, or `null`
when it cannot be resolved; `{"get": [{"entry": E}, m]}` reads `key`, `index`, `size_bits`,
`direction` (compare with `"read_only"`, `"write_only"`, `"read_write"`), `dpt` or `deprecated_by`
(`null` when unset). The compatibility checks of ADR-0195 (c) are ordinary module rules over
these; the engine has no device-specific or binding-specific code.

**Exclusivity is a module rule, by design.** The engine does not force exactly one of `object` and
`object_key`: modules differ (a v1-style raw-only column, an optional feedback pair, a key that
refines a raw number), so the choice stays an ordinary, visible rule such as `one-binding` in the
demo module instead of hidden engine behavior.

**`dpt` `none` warning.** Every non-empty `object_key` that resolves to an entry with `dpt` `none`
yields one `warning` at the path of that key (per binding, not only once per directory).

**`rawNumberHasKey` (ADR-0195 (b)).** For an `int` member or column `NAME` that has a sibling
`object_key` member `NAME_key` (e.g. `object` / `object_key`, `feedback_object` /
`feedback_object_key`) in the same row or root: when `NAME_key` is empty and the usable directory
has an entry whose `index` equals the raw number, a `warning` is reported at the path of `NAME`; the
message starts with `rawNumberHasKey` and names the key. It is a hint only: the document is never
rewritten, the raw number stays valid and exports unchanged. With no usable directory no hint is
given.

## Finding classes

| Class | Finding kind | Meaning | Document valid? | Export |
| --- | --- | --- | --- | --- |
| `invalid` | `structure`, `rule` | document or rule violation | no | refused |
| `unresolved` | `unresolved` | key not in the directory; no directory given; directory id is not the required one; directory version outside `version_range` | yes (alone) | refused |
| `warning` | `warning` | key is deprecated (message names `deprecated_by`); key resolves to an entry whose `dpt` is `none`; `rawNumberHasKey` (below) | yes | allowed |
| `resolved` | HTTP row; CLI count only | directory entry found (independent of rule findings) | yes (alone) | allowed |

When no usable directory applies, each otherwise admissible non-empty `object_key` is reported unresolved with the
reason in the message; the document is never rewritten. Rules still run; `entry` is `null` there,
so modules guard with `is_null`. `Validation::summary()` counts invalid, unresolved, warnings and
resolved (counted beyond the 1000-finding report cap too).

## CLI

```text
knx devconf check-directory <directory> [--json]
knx devconf validate <module> <document> [--directory <directory>] [--json]
knx devconf export <module> <document> --export <id> --output <file> [--directory <directory>]
knx devconf export-stored <project.knxdb> --device <id> --module <module> --export <id> --output <file> [--directory <directory>]
```

Exit 0: success (`validate`: no invalid finding, even with unresolved or warning findings).
Exit 1: invalid document, refused export, or unresolved references at export. Exit 2: unusable
input, including an unreadable directory, `--directory` for a module without `requires_directory`,
and a directory whose `id` is not the module's `requires_directory.id`. A directory with the right
`id` but a version outside the range is not an input error: it makes every reference unresolved.
`--json` of `validate` carries `valid`, `summary` (`invalid`, `unresolved`, `warnings`, `resolved`)
and findings with `kind` and `class`.

## Not claimed

- Key reuse (a retired key reused for another meaning across directory versions) cannot be checked
  from one directory file and is not tested offline.
- The differential test against the firmware validator covers the controls module with raw
  object numbers (27556 cases, 0 disagreements). The firmware side has no directory or
  `object_key`, so key resolution is not differentially tested.
- No directory storage in profiles; the findings view works on files loaded for one check only.
- No linked group addresses for raw `object` numbers; only resolved `object_key` rows show them.

## Stateless validate route (slice 2)

`POST /api/devconf/validate` takes `{ moduleB64, documentB64, directoryB64? }` (base64url, no
padding; unknown members refused; omitted or `null` `directoryB64` means no directory).
Inclusive decoded caps: module and directory 256 KiB each, document 1 MiB (413 `devconfTooLarge`).
The JSON body cap is 3 MiB (413); a module may impose a smaller semantic document limit.
Unusable module, document encoding or directory: 422 `devconfModuleInvalid`,
`devconfDocumentInvalid`, `devconfDirectoryInvalid`; a directory for a module without
`requires_directory` or with another id: 422 `devconfDirectoryMismatch`. Document findings are a
200 answer: `valid`, `summary` (`invalid`, `unresolved`, `warnings`, `resolved`), `findings`
(`class`, `path`, `rule`, `message`, `index`) and `omitted`. Up to 1000 rows are listed: diagnostics first,
then resolved lookups in schema/document order (`path` is the binding path, `message` is the key,
`rule` is null, `index` is the directory entry's object number; every non-resolved row has
`index` null). Totals include unlisted rows. Without a directory, otherwise admissible key
references are `unresolved`, not structural errors; separate document and rule errors still apply
(ADR-0195 (e)). The route reads no project, file, bus or device and stores nothing.
The panel shows the same findings read-only and never rewrites the stored document.

**Linked group addresses (ADR-0195 (d)).** Next to each resolved row the panel joins `index` to
the communication objects of the open device (`number == index`, already in the loaded project)
and lists the linked group addresses (address, name, direction), at most 20 per object with an
omitted count. The route itself knows no project. A device with no object of that number, an
object without links, and a number held by several objects are each stated visibly (duplicates
are all listed). Unresolved rows and a missing directory show no addresses. Display only: no
command, no document rewrite, and profiles still store no group addresses.
