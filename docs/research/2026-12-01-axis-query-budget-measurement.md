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
  Run three times on the dev machine; VM-step counts were identical across all
  three runs, wall times are reported as ranges.
- Synthetic fictional product data only: one application program `A-1` whose `Dynamic`
  declares literal `Layout="Table"` blocks, each with `rows` Row and `columns` Column
  elements; one `Program`-scoped `translation` row per axis per language, plus
  `blocks * 4` unrelated noise rows keyed on ids that no axis binds. The fixture is a
  database file under a temporary directory, not an in-memory database.
- Counter: a SQLite progress handler (`sqlite3_progress_handler`, period 1) counts VM
  steps (one per executed opcode) during exactly one `parameter_grid_axis_captions`
  call with a fresh default `TextProjectionBudget` and `definition=""`. Wall time is
  `Instant` around the same call. The progress handler is a callback invoked on every
  VM step, so the wall timings with the handler installed include that callback
  overhead and are reported as an upper bound; a separate timing pass runs the same
  multi-definition loop WITHOUT the handler installed and reports clean wall time.
  Statement preparation happens inside the call, so the per-call preparation
  of the four statements plus the once-per-call language enumeration is included;
  parse/ingest of the synthetic XML is not.
- The per-axis slope is computed inside the example from two measured single-
  definition runs (100 and 4000 axes: 4140 and 160252 steps, i.e. 40.029 steps/axis),
  not from a hardcoded constant. Attributing the fitted per-call intercept to
  statement preparation plus language enumeration is an assumption; the language
  count was varied (1, 4 and 8 stored languages) to bound its contribution.
- `translation` is covered by its primary key `(scope, scope_id, language, ref_id,
  attribute_name)` plus index `translation_lookup (scope, scope_id, language, ref_id)`
  (migration 3158), so each per-axis lookup is an index seek.

## Numbers (release build, dev machine, three runs; fictional data)

```
axes,languages,vm_steps,wall_ns,steps_per_axis
100,1,4140,~0.78-0.87 ms,41.40
100,4,4188,~0.83-0.88 ms,41.88
200,4,8188,~1.49-1.62 ms,40.94
200,4,8188,~1.49-1.62 ms,40.94
200,8,8252,~1.58-2.03 ms,41.26
1000,4,40188,~7.3-8.3 ms,40.19
2000,8,80252,~15.2-16.9 ms,40.13
2000,8,80252,~15.2-16.9 ms,40.13
2000,8,80252,~15.2-16.9 ms,40.13
2000,4,80188,~15.3-15.9 ms,40.09
4000,8,160252,~32.7-33.6 ms,40.06
slope_from_measurement: axes 100->4000, steps 4140->160252, 40.029 steps/axis
```

VM steps scale linearly in the number of selected axes (measured slope 40.029 VM
steps per axis from the 100- and 4000-axis runs, consistent with ~40.0-41.9 per-axis
across 100–4000 axes); wall time scales linearly too (8–10 µs per axis, i.e.
about 200–250 ns per VM step; the wall times include the progress-handler callback on
every step, so they are inflated and are an upper bound — the clean no-handler pass
below shows the inflation is small at these sizes). The per-axis cost barely depends
on the number of stored languages: at 100 axes, 1 vs 4 stored languages is 4140 vs
4188 steps; at 2000 axes, 4 vs 8 stored languages is 80188 vs 80252 steps. In this
fixture only `lang-000` matches the requested language, so extra stored languages
cost only non-matching key enumeration, not per-axis work. With several matching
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
- Extrapolation for a large real program: 4000 axes resolve in ~33–34 ms wall in a
  release build (with the progress handler installed); 10 000 axes would be ~80 ms.
  This is linear, single-pass, indexed work per definition — not quadratic, not a
  repeated full-table query.

## Conclusion

Single-definition cost is linear and cheap: a measured 40.029 VM steps and 8–10 µs
(wall, inflated by the progress callback) per selected axis, and no bottleneck
evidence was found in this single-definition case. The example makes one call with a
fresh budget and `definition=""`; the multi-definition follow-up below now measures
cross-definition calls, the faithful per-section caller model, and the per-call
re-preparation of the four statements plus the language enumeration. Budget charging is
per admitted caption but not a single charge: the id and candidate language are
charged at probe time and the id and text are charged again at the payload read. No
product-code change is justified by this measurement; the only artifacts are this
measurement example and this record. If a future profile shows a product where axis
resolution is slow, the first thing to check is whether `translation_lookup` (or the
primary key) is present in that database, not the per-definition loop.

## Limits of this measurement

Synthetic fictional data on one dev machine, release build, database file under a
temporary directory (not in-memory). It measures VM-step count and wall time of
resolution calls with synthetic definitions — not UI repaint, not a real product
package, and not a real device session. It does not claim anything about manufacturer
behavior.

## Multi-definition follow-up (measured 1 December 2026, same example extended)

The real call path (`apps/knx-server/src/domain.rs`, `CaptionFills::load_grid_axes` in
`apps/knx-server/src/parameter_captions.rs`) calls `load_grid_axes("")` once up front
(domain.rs ~line 7002) and then once PER SECTION inside the section loop
(domain.rs ~line 7168, `section_definition` = the section scope's `module_def_id`, or
`""` for unscoped sections) — with no dedupe — sharing one sticky
`TextProjectionBudget`. So sections that share a definition (or unscoped sections)
repeat the call. The example now models both shapes: (a) one call per DISTINCT
definition (`""`, then `MD-000` …) as the dedupe-free lower bound, and (b) the
faithful per-section model: one up-front `""` call plus `sections_per_definition`
calls per definition, against one shared budget. The synthetic program has `modules`
fictional `ModuleDef` trees plus the program tree, each declaring the same number of
`Layout="Table"` blocks with the same axis count. Axis ids are prefixed per scope so
no id is shared across trees (a non-program tree's axis must be document-unique to
bind, per `scoped_axis_caption_ids`). Same progress-handler counter and wall-clock
caveats as above.

### Numbers — one call per distinct definition (release build, three runs; fictional data)

```
definitions,axes_per_def,per_def_vm_steps,total_vm_steps,total_wall_ns,fixed_overhead_steps,steps_per_axis_total
1,200,[8188],8188,~1.5-1.6 ms,182,40.94
4,200,[8188 x4],32752,~6.2-6.4 ms,729,40.94
16,200,[8188 x16],131008,~25.2-25.6 ms,2916,40.94
1,100,[4188],4188,~0.87-1.0 ms,185,41.88
4,100,[4188 x4],16752,~3.1-3.3 ms,741,41.88
16,100,[4188 x16],67008,~12.7-13.4 ms,2962,41.88
1,1000,[40188],40188,~7.3-8.0 ms,159,40.19
4,1000,[40188 x4],160752,~30.6-32.0 ms,637,40.19
16,1000,[40188 x16],643008,~126.8-131.9 ms,2549,40.19
```

### Numbers — faithful per-section model, repeated calls, no dedupe (three runs)

```
sections_per_def,definitions,total_calls,per_call_vm_steps,total_vm_steps,total_wall_ns,steps_per_call
1,1,2,[8188 x2],16376,~2.9-4.6 ms,8188.00
4,1,5,[8188 x5],40940,~7.4-8.2 ms,8188.00
16,1,17,[8188 x17],139196,~25.0-26.3 ms,8188.00
4,4,17,[8188 x17],139196,~25.7-26.9 ms,8188.00
16,4,65,[4188 x65],272220,~49.8-60.2 ms,4188.00
16,16,257,[4188 x257],1076316,~204-214 ms,4188.00
```

### Numbers — clean wall time WITHOUT the progress handler (three runs)

```
definitions,axes_per_def,clean_wall_ns
1,200,~1.5-1.8 ms
16,200,~25.3 ms
16,1000,~126-135 ms   (16 definitions x 1000 axes = 16 000 axes)
```

### Derivation and conclusion

- Per-definition cost is **identical across definitions**: every definition with 200
  axes costs exactly 8188 VM steps, every 100-axis definition 4188, every 1000-axis
  definition 40188 — the same per-definition numbers as the single-definition runs.
  Total scales exactly linearly in definitions: 1/4/16 definitions give
  8188 / 32752 / 131008 steps (200 axes each), i.e. 4x and 16x.
- Repeated per-section calls scale exactly linearly in the NUMBER OF CALLS, not in
  distinct definitions: 1/4/16 sections on one 200-axis definition give 2/5/17 calls
  and 16376 / 40940 / 139196 steps (each call exactly 8188), and 16 definitions x 16
  sections give 257 calls and 1076316 steps (each call exactly 4188). There is no
  cross-definition reuse, and each repeat call re-pays both the per-call intercept
  and the full per-axis cost.
- The per-call fixed overhead (intercept = total steps minus the measured 40.029
  steps/axis slope) is ~182 VM steps per call: 182 at 1 definition, 729 at 4 (~182 x
  4), 2916 at 16 (~182 x 16). Attributing that intercept to preparation of the four
  statements plus the once-per-call language enumeration is an assumption; it was
  measured with 1, 4 and 8 stored languages, and the stored-language count moves the
  step count only by ~48–64 steps per call. Against ~40 steps per axis that is
  **~0.91 fixed steps per axis in a 200-axis call (2.3% of the call) and ~0.18 in a
  1000-axis call (0.45%)**. It is not significant versus the per-axis cost at any
  measured axis count.
- Wall-time judgment rests on the clean no-handler pass, not on an invented threshold:
  the largest measured shape, 16 definitions x 1000 axes = 16 000 axes, resolves in
  ~126–135 ms clean wall (~127–132 ms with the handler, so the handler inflates only
  slightly at these sizes). No numeric bottleneck line is asserted here; for scale,
  16 000 axes across 16 definitions is an unrealistic shape for a real product page
  (typical products declare far fewer axes per definition), and even that shape is
  ~0.13 s of single-pass indexed work for the whole parameter-page request.
- **No bottleneck observed in the multi- or per-section cases.** A dedupe/memoisation
  of `load_grid_axes` per definition would remove the repeated per-section calls
  (linear saving equal to the number of duplicate sections times the per-definition
  cost) and would matter only if a real page has many sections sharing one
  definition; no such real bottleneck is shown by these numbers, so no change is
  made. Per-call statement re-preparation plus language enumeration (~182 VM
  steps/call) is not significant versus the ~40 VM steps/axis per-axis cost. No
  production-code change is justified; the artifacts are the extended example and
  this record.

### Limits of the multi-definition measurement

Synthetic fictional data; definitions are synthetic module trees with equal axis
counts, not real module mixes (real sections share one program, so a real page's
definitions come from one program's `ModuleDef`s). Wall times with the progress
handler carry the callback on every VM step and are upper bounds; the clean no-handler
pass is reported separately above. The shared-budget interaction is exercised (one
sticky budget across all calls, including the repeated per-section calls) but the
budget is nowhere near exhaustion at these sizes, so budget-refusal behavior across
definitions or repeated calls is not tested here.
