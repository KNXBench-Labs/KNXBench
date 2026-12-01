# Per-definition axis-query budget reuse — measurement, 1 December 2026

## Question (WP-05 open item)

Whether the per-definition axis-caption query (`parameter_grid_axis_captions` in
`crates/knx-productdb/src/query/caption_templates.rs`) reuses its work/budget across
definitions or repeats per-axis query work, and whether that is a real bottleneck.
"Before any claim" — this file is the targeted performance check, not a claim from
reading code.

## Method

- Instrumented example `crates/knx-productdb/examples/axis_budget_measure.rs`
  (registered in `crates/knx-productdb/Cargo.toml`, `test = true`, opt-in only; not part
  of any default test target). Run: `cargo run -p knx-productdb --release --example axis_budget_measure`.
- Synthetic fictional product data only: one application program `A-1` whose `Dynamic`
  declares literal `Layout="Table"` blocks, each with `rows` Row and `columns` Column
  elements; one `Program`-scoped `translation` row per axis per language, plus
  `blocks * 4` unrelated noise rows keyed on ids that no axis binds.
- Counter: a SQLite progress handler (`sqlite3_progress_handler`, period 1) counts VM
  steps (one per executed opcode) during exactly one `parameter_grid_axis_captions`
  call with a fresh default `TextProjectionBudget`. Wall time is `Instant` around the
  same call. Statement preparation happens inside the call, so prepare cost is
  included; parse/ingest of the synthetic XML is not.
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
constant across 100–4000 axes and 4–8 languages); wall time scales linearly too
(~8–10 µs per axis, i.e. ~4.2 ns per VM step). The per-axis cost does not depend on the
number of stored translations (noise rows do not add steps) and does not depend on the
language count.

## Derivation

- The budget object (`TextProjectionBudget`) is passed in by the caller and is per
  resolution, not reused across definitions; but the measurement shows what that costs:
  each selected axis runs exactly one indexed translation lookup (~40 VM steps) plus
  in-memory `budget.admit_copy` accounting. There is no hidden repeated scan of the
  translation table and no per-definition re-preparation inside the measured call.
- 40 VM steps per axis is the floor of one `SELECT ... WHERE scope=? AND scope_id=?
  AND language=? AND ref_id=? AND attribute_name=?` index seek on the primary key;
  no query is issued per row of the translation table, per language or per noise entry.
- Extrapolation for a large real program: 4000 axes resolve in ~36–39 ms wall in a
  release build; 10 000 axes would be ~90 ms. This is linear, single-pass, indexed work
  per definition — not quadratic, not a repeated full-table query.

## Conclusion

No real bottleneck: the per-definition axis query is already O(selected axes) with a
constant ~40 VM steps (~8–10 µs) per axis thanks to the primary-key index, and the
per-definition budget is charged once per admitted caption, which is the intended
semantics. No product-code change is justified by this measurement; the only artifact
is this measurement example and this record. If a future profile shows a product where
axis resolution is slow, the first thing to check is whether `translation_lookup` (or
the primary key) is present in that database, not the per-definition loop.

## Limits of this measurement

Synthetic fictional data on one dev machine, release build, in-memory temp database.
It measures VM-step count and wall time of one resolution call, not UI repaint, not
multi-definition sessions, and not a real product package. It does not claim anything
about manufacturer behavior.
