# Per-definition axis-query budget reuse — measurement, 1 December 2026

## Question (WP-05 open item)

Whether the per-definition axis-caption query (`parameter_grid_axis_captions` in
`crates/knx-productdb/src/query/caption_templates.rs`) reuses its work/budget across
definitions or repeats per-axis query work, and whether that is a real bottleneck.
"Before any claim" — this file is the targeted performance check, not a claim from
reading code.

## Method

- Instrumented example `crates/knx-productdb/examples/axis_budget_measure.rs`
  (registered in `crates/knx-productdb/Cargo.toml` with `test = true`, so it is a
  test target like its sibling examples and builds under `cargo test`; run
  explicitly via `cargo run -p knx-productdb --release --example axis_budget_measure`).
- Synthetic fictional product data only: one application program `A-1` whose `Dynamic`
  declares literal `Layout="Table"` blocks, each with `rows` Row and `columns` Column
  elements; one `Program`-scoped `translation` row per axis per language, plus
  `blocks * 4` unrelated noise rows keyed on ids that no axis binds. The fixture is a
  database file under a temporary directory, not an in-memory database.
- Counter: a SQLite progress handler (`sqlite3_progress_handler`, period 1) counts VM
  steps (one per executed opcode) during exactly one `parameter_grid_axis_captions`
  call with a fresh default `TextProjectionBudget` and `definition=""`. Wall time is
  `Instant` around the same call. The progress handler is a callback invoked on every
  VM step, so the wall timings include that callback overhead and are inflated relative
  to a clean release run; they are reported as an upper bound, not clean per-step
  timings. Statement preparation happens inside the call, so the per-call preparation
  of the four statements plus the once-per-call language enumeration is included;
  parse/ingest of the synthetic XML is not.
- `translation` is covered by its primary key `(scope, scope_id, language, ref_id,
  attribute_name)` plus index `translation_lookup (scope, scope_id, language, ref_id)`
  (migration 3158), so each per-axis lookup is an index seek.

## Numbers (release build, dev machine, three runs; fictional data)

```
axes,languages,vm_steps,wall_ns,steps_per_axis
100,4,4188,~0.8-1.2 ms,41.88
200,4,8188,~1.6-1.8 ms,40.94
200,4,8188,~1.6-1.8 ms,40.94
200,8,8252,~1.7 ms,41.26
1000,4,40188,~8.0-8.3 ms,40.19
2000,8,80252,~16.2-17.2 ms,40.13
2000,8,80252,~16.2-17.2 ms,40.13
2000,8,80252,~16.2-17.2 ms,40.13
4000,8,160252,~35.7-39.2 ms,40.06
```

VM steps scale linearly in the number of selected axes (about 40.0 VM steps per axis,
constant across 100–4000 axes); wall time scales linearly too (8–10 µs per axis, i.e.
about 200–250 ns per VM step; the wall times include the progress-handler callback on
every step, so they are inflated and are an upper bound, not clean per-step timings).
The per-axis cost does not depend on the number of stored translations: with 4 versus
8 stored languages the step count moves only slightly (200-axis rows: 8188 vs 8252
steps), because in this fixture only `lang-000` matches the requested language, so
extra languages cost only non-matching key enumeration, not per-axis work. Cost is
independent of the language count for non-matching languages; with several matching
language variants the cost would grow as axes × matching languages. The claim that
noise rows add no steps is untested as stated, because the fixture always adds
`blocks * 4` noise rows — no run varied the noise count.

## Derivation

- The budget object (`TextProjectionBudget`) is passed in by the caller and is per
  resolution, not reused across definitions; but the measurement shows what that costs:
  per selected axis the code issues a candidate lookup per matching language plus a
  second payload `SELECT` per selected axis, plus one language enumeration per
  distinct language — roughly two indexed lookups plus overhead per axis, not exactly
  one lookup per axis. There is no hidden repeated scan of the translation table.
- ~40 VM steps per axis is the floor of the per-axis index seeks on the primary key;
  no query is issued per row of the translation table or per noise entry.
- Extrapolation for a large real program: 4000 axes resolve in ~36–39 ms wall in a
  release build; 10 000 axes would be ~90 ms. This is linear, single-pass, indexed work
  per definition — not quadratic, not a repeated full-table query.

## Conclusion

Single-definition cost is linear and cheap: about 40 VM steps and 8–10 µs (wall,
inflated by the progress callback) per selected axis, and no bottleneck evidence was
found in this single-definition case. The example makes one call with a fresh budget
and `definition=\"\"`; it does not measure cross-definition reuse, and the per-call
re-preparation of the four statements plus the language enumeration is included in
every measured call but its cost across definitions is untested. Budget charging is
per admitted caption but not a single charge: the id and candidate language are
charged at probe time and the id and text are charged again at the payload read. No
product-code change is justified by this measurement; the only artifacts are this
measurement example and this record. If a future profile shows a product where axis
resolution is slow, the first thing to check is whether `translation_lookup` (or the
primary key) is present in that database, not the per-definition loop.

## Limits of this measurement

Synthetic fictional data on one dev machine, release build, database file under a
temporary directory (not in-memory). It measures VM-step count and inflated wall time
of one resolution call with a single definition and a fresh budget — not UI repaint,
not multi-definition sessions, not cross-definition reuse, and not a real product
package. It does not claim anything about manufacturer behavior.
