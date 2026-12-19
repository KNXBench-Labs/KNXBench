# Object directory

Status: WP-42.5 slice 1 (format, engine, CLI). Editor display and the differential test against
a firmware validator are open.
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

## Finding classes

| Class | Finding kind | Meaning | Document valid? | Export |
| --- | --- | --- | --- | --- |
| `invalid` | `structure`, `rule` | document or rule violation | no | refused |
| `unresolved` | `unresolved` | key not in the directory; no directory given; directory id is not the required one; directory version outside `version_range` | yes (alone) | refused |
| `warning` | `warning` | key is deprecated (message names `deprecated_by`) | yes | allowed |
| (resolved) | count only | reference found | yes | allowed |

When no usable directory applies, **every** non-empty `object_key` is reported unresolved with the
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
- No differential test against a firmware validator yet (open acceptance item of WP-42.5).
- No editor display of the directory yet (slice 2).
