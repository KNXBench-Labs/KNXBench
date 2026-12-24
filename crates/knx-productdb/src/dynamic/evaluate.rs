//! Evaluates stored dynamic trees, retaining scoped activation and presentation ownership.
//! which `ParameterRefRef`s and `ComObjectRefRef`s are active, and what
//! could not be decided.
//!
//! This is design D6-D11
//! (`docs/superpowers/specs/2026-09-11-dynamic-tree-parse-and-evaluate-design.md`)
//! plus D12-D19
//! (`docs/superpowers/specs/2026-09-11-module-expansion-design.md`), which
//! adds `Module` expansion. `evaluate` itself is a pure function of
//! `(&ProgramTrees, &ValueMap)` — no database, no I/O, no logging.
//! `load_tree`/`load_program_trees` and `resolve_values` are the
//! DB-touching helpers that assemble its inputs; they are kept
//! deliberately separate so `evaluate`'s own logic can be unit-tested
//! against hand-built trees with no database at all (plan Task 2 step 1).
//!
//! D15's "exactly one level of expansion" policy is superseded by the
//! nested-expansion addendum in the same design document (goal-completion
//! task 11, 2026-09-14): a `Module` found while already inside an
//! expanded `ModuleDef`'s tree is now itself expanded, up to
//! [`MAX_MODULE_NESTING_DEPTH`], with a self-referential chain refused as
//! [`Diagnostic::ModuleCycleDetected`] rather than recursed into. The
//! corpus measured for that addendum still has zero nested `Module`
//! elements (see the design doc and `docs/RESEARCH.md` §4.4), so this
//! path is exercised only by hand-built unit tests today, not by
//! anything in `OriginalData/`.
//!
//! The no-match policy (D8) and the `@default`-is-fallback reading (below)
//! are inferences from corpus consistency, not documented rules — see
//! RESEARCH.md §4.3's `[D]`/`[V]`/`[A]` markers, preserved here in the same
//! spirit. Later rules observed in ETS 6.4 name their ADR (e.g. ADR-0160,
//! ADR-0168, ADR-0170: every matching `when` is active).

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

mod assign;
pub(crate) use assign::same_value;
pub use assign::{AssignSource, Assignment};
#[cfg(test)]
mod rename_tests;
#[cfg(test)]
mod scoped_values_tests;
#[cfg(test)]
mod work_budget_tests;

#[cfg(test)]
mod text_projection_tests;

use rusqlite::{params, Connection, OptionalExtension};

use crate::ProductDbError;

/// Upper bound on `Module` nesting depth `evaluate` will expand. A
/// program's own top-level `Module` is depth 1; a `Module` found inside
/// that expansion's `ModuleDef` tree is depth 2; and so on. Reaching a
/// `Module` that would sit at depth `MAX_MODULE_NESTING_DEPTH + 1`
/// produces [`Diagnostic::ModuleNestingTooDeep`] instead of a further
/// recursive `walk` call — this is what keeps the recursion in `walk`
/// bounded even if the cycle check below ever has a bug, and it is the
/// only thing standing between a pathological (or malicious) manufacturer
/// file and a *stack* overflow. It does **not**, by itself, bound total
/// work: fan-out multiplies per level, and nothing here dedups distinct
/// nesting chains, so a `ModuleDef` tree with `k` sibling `Module`s each
/// pointing at the next can reach on the order of `k^depth` expansions
/// without ever repeating a chain or tripping this check. See
/// [`MAX_MODULE_EXPANSIONS`] for the budget that bounds *that* case —
/// this constant alone is not "the only thing standing between a
/// pathological file and" trouble; it is the only thing standing between
/// one and a stack overflow specifically.
///
/// **[A]** No source states a numeric bound for AP-side `Module` nesting.
/// The KNX Standard extraction available to this project defines no
/// application-program-side `ModuleDef`/`Module` complexType at all
/// (`docs/RESEARCH.md` §4.4 Q2, re-confirmed by a fresh `pdftotext
/// -layout` extraction of `Project Schema23 v01.00.00.pdf` for this task:
/// grepping every `complexType`/`element`/`simpleType` heading containing
/// "module" finds only `ModuleDefArgType_t` (§1.1.2.38) and the
/// project-instance-side `ModuleInstance_t` family (§1.2.5.16-20) — no
/// AP-side `ModuleDef` complexType). The Standard is not silent about
/// module nesting everywhere, though: `ModuleInstance_t/@Id`'s documented
/// grammar (§1.2.5.18, project-instance side, **[D]**, already recorded
/// at `docs/RESEARCH.md` §4.4 Q6) gives exactly one extra level —
/// `MD-<n>_M-<m>_MI-<k>` for a plain instantiation,
/// `MD-<n>_M-<m>_MI-<k>_SM-<n>_M-<m>_MI-<k>` for a `SubModule` one, never
/// a second `SM-` segment. That is project-side, not AP-side, so it does
/// not settle this constant's value on its own — but it is the one
/// documented data point that speaks to nesting depth at all, and it
/// says 2, not 16. `16` is this project's own choice, deliberately far
/// above that one documented neighbour: deep enough that no legitimate
/// hand-authored product is expected to reach it, shallow enough that
/// hitting it is always worth a diagnostic rather than more silent
/// recursion. The installed corpus under `OriginalData/ProductDatabases/`
/// has zero nested `Module` elements, measured for this task (see the
/// corpus test below and the design doc addendum's D44/D45). Revisit if
/// a genuine corpus sample ever needs more.
pub const MAX_MODULE_NESTING_DEPTH: usize = 16;

/// Upper bound on the total number of `Module` expansions `evaluate` will
/// perform in one call, counted across the *whole* walk — every nesting
/// chain and every branch, not just the deepest one.
/// [`MAX_MODULE_NESTING_DEPTH`] bounds how deep any single chain goes and
/// is what stops a stack overflow; it does not bound how many chains
/// there are. Fan-out multiplies per level with nothing to dedup it —
/// every distinct nesting chain is its own `ScopeKey` by construction, so
/// `seen_params`/`seen_coms` cannot collapse them the way they collapse
/// repeats within one scope. A `ModuleDef` tree with `k` sibling
/// `Module`s each pointing at the next, walked `depth` levels deep,
/// produces on the order of `k^depth` expansions — no cycle, never as
/// deep as `MAX_MODULE_NESTING_DEPTH`'s own ceiling of 16 needs to be to
/// still be catastrophic: a measured probe (`depth=12, fanout=4`, a
/// 44-node input, goal-completion task 11 fix round 1) reached 4,194,304
/// `Module` activations, 11.5s wall time and a peak RSS of 8,170 MiB.
/// Once expanding a `Module` would be the `MAX_MODULE_EXPANSIONS + 1`th
/// expansion this call has performed, `walk` refuses it with
/// [`Diagnostic::ModuleExpansionBudgetExhausted`] instead — the same
/// contract as [`MAX_MODULE_NESTING_DEPTH`]: refuse loudly, never crash,
/// never truncate the rest of the walk silently.
///
/// **Correction (goal-completion task 11, fix round 2):** round 1's own
/// doc comment here claimed this constant alone stood between a
/// pathological file and the 8,170 MiB blowup above. That overstated it.
/// This constant bounds how many `Module` *expansions* happen; it does
/// nothing to bound how much a single expansion costs. Before round 2,
/// every activated `ParameterRefRef`/`ComObjectRefRef` deep-cloned its
/// entire `ModuleScope` ancestor chain into `ActiveRef::scope`, so a
/// `ModuleDef` tree with many ref children, expanded even a modest
/// number of times within this budget, still reached multi-GB peak RSS —
/// measured, standalone binary over the public API, `opt-level = 2`: a
/// 488-node file (fanout 4, 9 module levels, 50 refs/level) hit
/// 1,325,196 activations and 1,946 MiB; a 1,388-node file (150
/// refs/level) hit 3,825,596 activations and 5,691 MiB, well inside this
/// budget's 100,000-expansion ceiling the whole time. Round 2 closes
/// that gap two ways, together: `ActiveRef`/`ScopedDiagnostic` now store
/// `Rc<ModuleScope>` (a pointer-sized refcount bump, `size_of::<ActiveRef>()
/// == 32` bytes, measured) instead of a deep clone, and
/// [`MAX_MODULE_ACTIVATIONS`] separately bounds the total ref count so a
/// single wide expansion can no longer multiply unboundedly against this
/// budget's expansion count. What this constant delivers on its own is
/// exactly what its name says: a ceiling on expansion *count*. What
/// bounds total memory is both constants together — see
/// [`MAX_MODULE_ACTIVATIONS`] for that half.
///
/// **[A]** This project's own choice, not derived from any source.
/// Picked against the measured legitimate ceiling: the largest single
/// program in the installed corpus tops out at 382 total activations
/// (`prod3`'s `M-0083_A-0317-31-7DC6.xml`, `docs/IMPLEMENTATION_STATUS.md`
/// §"Corpus regression coverage"), from only 44 stored `Module` rows —
/// real files sit nowhere near this budget. `100_000` is roughly 260x
/// that measured ceiling, enormous headroom before it can bite a
/// legitimate file, while still stopping the fan-out probe above early:
/// a running total crosses 100,000 partway through the ninth level of a
/// fanout-4 tree (`(4^9 - 4) / 3 = 87,380` at the end of level eight,
/// `(4^10 - 4) / 3 = 349,525` at the end of level nine), nowhere near the
/// depth-12 level where the measured 8,170 MiB case occurs. Revisit if a
/// genuine corpus sample ever needs more.
pub const MAX_MODULE_EXPANSIONS: usize = 100_000;

/// Upper bound on the total number of activated
/// `ParameterRefRef`/`ComObjectRefRef` occurrences (`Activation::parameter_refs.len() +
/// Activation::com_object_refs.len()`, combined) `evaluate` will record
/// in one call. The complementary budget to [`MAX_MODULE_EXPANSIONS`]
/// (goal-completion task 11, fix round 2, blocking finding 1's residual):
/// that constant bounds how many times a `Module` gets expanded; this one
/// bounds how much each expansion is allowed to cost, in the currency
/// that actually drove the round-1 blowup — total activated refs, each
/// one an `ActiveRef` pushed onto a `Vec` for the lifetime of the call. A
/// `ModuleDef` tree with many sibling `ParameterRefRef`/`ComObjectRefRef`
/// children, expanded repeatedly (but still within the expansion budget),
/// multiplies refs-per-expansion by expansion-count with nothing else
/// bounding the product — this is exactly the shape of the round-1
/// residual (see [`MAX_MODULE_EXPANSIONS`]'s doc comment for the measured
/// numbers). Checked inside `Activation::activate_parameter_ref`/
/// `activate_com_object_ref` — ahead of the per-scope dedup, so that once
/// the budget is spent nothing further is allocated for a ref that cannot
/// be recorded anyway — and again in `walk`'s `Module` arm, where a spent
/// budget stops further expansion outright (fix round 3; round 2 checked
/// only at the activation sites and only after the dedup, which left the
/// `seen` sets growing unbounded while the walk ran on to the expansion
/// budget). A ref already seen in its scope still never counts against
/// the budget; once the combined count would be the
/// `MAX_MODULE_ACTIVATIONS + 1`th,
/// a single [`Diagnostic::ModuleExpansionBudgetExhausted`] is recorded
/// (the same variant `MAX_MODULE_EXPANSIONS` uses, distinguished only by
/// which constant appears in its `budget` field, per fix round 2's
/// instruction to reuse it rather than add a new variant) and every
/// further ref that would have crossed it is dropped without a repeat
/// diagnostic — unlike the expansion budget, activation sites are leaf
/// nodes with no subtree to refuse descending into, so without this
/// single-diagnostic rule the diagnostics `Vec` itself would grow
/// unboundedly in exactly the scenario this budget exists to prevent.
///
/// **[A]** This project's own choice, not derived from any source. Same
/// measured legitimate ceiling as [`MAX_MODULE_EXPANSIONS`] (382 total
/// activations, `docs/IMPLEMENTATION_STATUS.md`), but a wider multiplier
/// against it: a single legitimate expansion can already contribute all
/// 382 by itself, so this budget has to clear the expansion budget's own
/// worst case, not just one file's totals. `1_000_000` is roughly 2,600x
/// the measured ceiling. Peak memory at that cap is bounded and small
/// now that `ActiveRef` stores an `Rc` instead of a deep clone:
/// `size_of::<ActiveRef>() == 32` bytes (measured), plus a `ScopeKey`
/// entry in the relevant `seen` set (`(Vec<i64>, String)`, stack size 48
/// bytes, heap-bounded by [`MAX_MODULE_NESTING_DEPTH`] node ids plus one
/// short ref-id string) — measured directly (the test that trips this
/// budget, `a_wide_module_def_trips_the_activation_budget_without_tripping_the_expansion_budget`
/// in `dynamic_tree.rs`, `fanout=4, module_levels=6, refs_per_level=800`,
/// crossing this budget at 1,092,000 attempted activations from just
/// 5,461 `Module` expansions): 314,712 KiB (307 MiB) peak `VmHWM`, 1.96s
/// wall time. Nowhere near the multi-GB regime `MAX_MODULE_EXPANSIONS`
/// alone left open. Revisit if a genuine corpus sample ever needs more.
pub const MAX_MODULE_ACTIVATIONS: usize = 1_000_000;

/// ADR-0062: shared admission for visits, diagnostics, binding/choice scans
/// and placeholder lookup work, including visits producing no activations.
/// This is application policy, not a KNX limit or a complete byte/RSS bound.
/// Four activation caps leave headroom for the existing reference boundary;
/// diagnostics consume both a triggering visit/token and a diagnostic unit.
pub const MAX_EVALUATION_WORK: usize = MAX_MODULE_ACTIVATIONS * 4;

/// [D] `Condition_t`'s three alternatives (`Project Schema23 v01.00.00.md`
/// §1.1.3.18): a single number, a space-separated list of numbers, or a
/// comparison. All six operators are implemented even though the
/// researched corpus (RESEARCH.md §4.3) only ever exercises `>` (13 of
/// 22630 `when` elements) — this is the normative grammar, not a
/// corpus-shaped subset of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Test {
    Single(i64),
    List(Vec<i64>),
    Compare(Op, i64),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    Eq,
    Ne,
    Gt,
    Lt,
    Ge,
    Le,
}

/// `Test::parse` failed: the raw string is not a legal `Condition_t`
/// literal. Carries no detail of its own — the caller already has the raw
/// string that failed, and `Diagnostic::UnparsableTest` is where it is
/// reported.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnparsableTest;

impl Test {
    /// Parses one `@test` value per `Condition_t`. `quick-xml` has already
    /// decoded `&lt;`/`&gt;` to `<`/`>` by the time anything in this crate
    /// sees the attribute value (Task 1 stores `test` verbatim from that
    /// already-decoded string), so only the plain operator glyphs are
    /// matched here. Longer operators (`!=`, `>=`, `<=`) are tried before
    /// their single-character prefixes (`=`, `>`, `<`) so `>=` is never
    /// misread as `>` followed by a stray `=`.
    pub fn parse(raw: &str) -> Result<Test, UnparsableTest> {
        let raw = raw.trim();
        if raw.is_empty() {
            return Err(UnparsableTest);
        }
        for (glyph, op) in [
            ("!=", Op::Ne),
            (">=", Op::Ge),
            ("<=", Op::Le),
            ("=", Op::Eq),
            (">", Op::Gt),
            ("<", Op::Lt),
        ] {
            if let Some(rest) = raw.strip_prefix(glyph) {
                let n: i64 = rest.trim().parse().map_err(|_| UnparsableTest)?;
                return Ok(Test::Compare(op, n));
            }
        }
        let parts: Vec<&str> = raw.split_whitespace().collect();
        if parts.len() == 1 {
            let n: i64 = parts[0].parse().map_err(|_| UnparsableTest)?;
            return Ok(Test::Single(n));
        }
        let numbers: Result<Vec<i64>, _> = parts.iter().map(|p| p.parse::<i64>()).collect();
        numbers.map(Test::List).map_err(|_| UnparsableTest)
    }

    fn matches(&self, value: i64) -> bool {
        match self {
            Test::Single(n) => value == *n,
            Test::List(ns) => ns.contains(&value),
            Test::Compare(op, n) => match op {
                Op::Eq => value == *n,
                Op::Ne => value != *n,
                Op::Gt => value > *n,
                Op::Lt => value < *n,
                Op::Ge => value >= *n,
                Op::Le => value <= *n,
            },
        }
    }
}

/// A resolved controlling declaration: Number/Restriction are comparable
/// (`Condition_t`, ADR-0061), None retains design D9's sole-default policy,
/// and every other stored kind is unsupported even with a numeric value.
/// `None` on the owning `DynamicNode` means the declaration chain could not
/// be resolved; it is distinct from a known but unsupported kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ControlKind {
    TypeNone,
    Comparable,
    Unsupported(String),
}

/// One `dynamic_node` row, loaded for evaluation. `extra` plays no role in
/// evaluation and is left out on purpose, not by oversight — it is a
/// human-readable audit trail, documented as not re-parseable.
/// `element_id` (`Module/@Id`) is the one field slice 1 deliberately left
/// unloaded because nothing needed it yet; slice 2 needs it to fill
/// `ModuleScope::module_id` (design D14) for human-readable diagnostic and
/// activation reporting — it is never relied on for identity, which is
/// `module_node` (this row's own `node_id`). `text` and `value` joined it
/// in goal-completion task 12 (design D49/D47): `text` is what a `{{Name}}`
/// placeholder is substituted into, `value` is what a `NumericArg`/
/// `TextArg` binding binds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DynamicNode {
    pub node_id: i64,
    pub parent_id: Option<i64>,
    pub kind: String,
    pub element_id: Option<String>,
    pub ref_id: Option<String>,
    pub test: Option<String>,
    pub is_default: bool,
    /// `Channel`/`ParameterBlock`/`ParameterSeparator`'s `@Text`, verbatim
    /// — placeholders included. Substitution happens in `evaluate`, not
    /// here: the stored row must keep saying what the file said.
    pub text: Option<String>,
    /// `NumericArg`/`TextArg`'s `@Value`, verbatim.
    pub value: Option<String>,
    /// `Channel`'s `@Name`, verbatim (ADR-0052). `None` for every other
    /// kind and for a channel without the attribute.
    pub name: Option<String>,
    /// `Channel`'s `@Number`, verbatim: text, since not every corpus value
    /// is a number (ADR-0052).
    pub number: Option<String>,
    /// `ParameterBlock/@Inline = true/1` (WP-05 `inline-section-flatten-v1`),
    /// stored since product DB v34. `None` on older databases and for every
    /// other kind.
    pub inline: bool,
    /// Only meaningful when `kind == "choose"`. `load_tree` resolves this
    /// from `parameter_ref`/`parameter`/`parameter_type`; hand-built trees
    /// (unit tests) set it directly.
    pub control_kind: Option<ControlKind>,
    /// `TextParameterRefId` verbatim (WP-05 `rename-text-parameter-ref-v1`):
    /// lets a rename leaf's replacement text fill from the named text
    /// parameter. `None` on databases before product DB v35 and for every
    /// node without the attribute.
    pub text_parameter_ref: Option<String>,
}

/// A `Dynamic` tree (one `(program_id, module_def_id)` scope, design D2),
/// indexed for evaluation. Built either by `load_tree` from the database or
/// directly from a hand-built `Vec<DynamicNode>` (`from_nodes`) for unit
/// tests that need no database at all.
#[derive(Debug, Clone, Default)]
pub struct DynamicTree {
    nodes: HashMap<i64, DynamicNode>,
    // Keyed by `parent_id` (`None` for the tree's own roots — normally
    // exactly the one root `<Dynamic>` element). Children are kept in the
    // order they were supplied, which callers must supply in document
    // order (ascending `node_id`) for that to mean anything; `load_tree`'s
    // `ORDER BY node_id` query guarantees this for database-backed trees.
    children: HashMap<Option<i64>, Vec<i64>>,
    /// ADR-0139: `dynamic_node.access`, verbatim, for the nodes declaring
    /// one. Kept beside the nodes rather than in [`DynamicNode`], which
    /// hand-built trees spell out field by field.
    access: HashMap<i64, Rc<str>>,
    // Presence only: the human audit trail is never loaded or reparsed as semantics.
    has_unmodelled_attributes: bool,
    /// Nodes whose stored row keeps attributes outside the normalized model.
    opaque: HashSet<i64>,
    /// How often each addressable caption host's `@Id` is declared, for rename
    /// target uniqueness: `ParameterBlock`, the channel-owner kinds, which
    /// carry a label of their own (`Channel`, `ChannelIndependentBlock`), and
    /// `ParameterSeparator` (WP-05k separator targets), whose `@Text` is its
    /// caption like a block's.
    block_ids: HashMap<String, usize>,
    /// Caption-host `@Id` to `node_id`, for rename target resolution without a
    /// per-label scan (WP-05 cross-target renames). Same population as
    /// [`DynamicTree::block_ids`].
    host_ids: HashMap<String, i64>,
    /// How often each `ParameterBlockRename`/`Rename` `@Id` is declared.
    rename_ids: HashMap<String, usize>,
    /// Pre-order position and last descendant position per reachable node, built only when
    /// the tree holds a rename leaf: a refused subtree's rename leaves are then a range
    /// lookup in `renames_in_order`, not a second walk.
    spans: Spans,
    /// `(pre-order position, node_id)` of every rename leaf of any shape, ascending.
    renames_in_order: Vec<(usize, i64)>,
    /// ADR-0168: each `Assign` node's stored declaration, `None` when it
    /// could not be read. Absent for a node built without one.
    assignments: HashMap<i64, Option<Assignment>>,
}

impl DynamicTree {
    pub fn from_nodes(nodes: Vec<DynamicNode>) -> DynamicTree {
        let mut children: HashMap<Option<i64>, Vec<i64>> = HashMap::new();
        let mut block_ids: HashMap<String, usize> = HashMap::new();
        let mut host_ids: HashMap<String, i64> = HashMap::new();
        let mut rename_ids: HashMap<String, usize> = HashMap::new();
        let mut has_rename = false;
        for n in &nodes {
            children.entry(n.parent_id).or_default().push(n.node_id);
            has_rename |= is_rename(&n.kind);
            let Some(id) = n.element_id.as_ref() else {
                continue;
            };
            if n.kind == "ParameterBlock" || is_channel(&n.kind) || n.kind == "ParameterSeparator" {
                *block_ids.entry(id.clone()).or_default() += 1;
                host_ids.insert(id.clone(), n.node_id);
            } else if is_rename(&n.kind) {
                *rename_ids.entry(id.clone()).or_default() += 1;
            }
        }
        let nodes: HashMap<i64, DynamicNode> = nodes.into_iter().map(|n| (n.node_id, n)).collect();
        let (spans, renames_in_order) = if has_rename {
            rename_spans(&nodes, &children)
        } else {
            Default::default()
        };
        DynamicTree {
            nodes,
            children,
            access: HashMap::new(),
            has_unmodelled_attributes: false,
            opaque: HashSet::new(),
            block_ids,
            host_ids,
            rename_ids,
            spans,
            renames_in_order,
            assignments: HashMap::new(),
        }
    }

    /// The rename leaves at or below `node_id`, of any shape, in document order.
    fn renames_within(&self, node_id: i64) -> &[(usize, i64)] {
        let Some(&(pre, last)) = self.spans.get(&node_id) else {
            return &[];
        };
        let start = self.renames_in_order.partition_point(|&(at, _)| at < pre);
        let end = self.renames_in_order.partition_point(|&(at, _)| at <= last);
        &self.renames_in_order[start..end]
    }

    /// Marks nodes whose stored row keeps unmodelled attributes, as `load_tree` reads
    /// `dynamic_node.extra`. For hand-built trees.
    pub fn with_opaque(mut self, nodes: impl IntoIterator<Item = i64>) -> Self {
        self.opaque.extend(nodes);
        self.has_unmodelled_attributes |= !self.opaque.is_empty();
        self
    }

    /// Declares what `Assign` nodes assign (`None`: unreadable), as
    /// `load_tree` reads it from `dynamic_node.extra` (ADR-0168). For
    /// hand-built trees.
    pub fn with_assignments(
        mut self,
        declared: impl IntoIterator<Item = (i64, Option<Assignment>)>,
    ) -> Self {
        self.assignments.extend(declared);
        self
    }

    /// Declares `Access` on the given nodes, as `load_tree` reads it from
    /// `dynamic_node.access` (ADR-0139). For hand-built trees.
    pub fn with_access<'a>(mut self, declared: impl IntoIterator<Item = (i64, &'a str)>) -> Self {
        self.access.extend(
            declared
                .into_iter()
                .map(|(id, access)| (id, Rc::from(access))),
        );
        self
    }

    /// Whether any row retains attributes outside the normalized model, including excluded nodes.
    pub(crate) fn has_unmodelled_attributes(&self) -> bool {
        self.has_unmodelled_attributes
    }

    /// Structural inventory for write-only ownership proof; never evaluates a second branch policy.
    pub(crate) fn structural_nodes(&self) -> impl Iterator<Item = &DynamicNode> {
        self.nodes.values()
    }

    fn node(&self, id: i64) -> Option<&DynamicNode> {
        self.nodes.get(&id)
    }

    /// The `node_id` of the caption host declaring `element_id`, if this tree
    /// holds exactly one (WP-05 cross-target rename targets, incl. WP-05k
    /// separators).
    fn node_id_of_element(&self, element_id: &str) -> Option<&DynamicNode> {
        let id = *self.host_ids.get(element_id)?;
        self.nodes.get(&id)
    }

    fn children_of(&self, parent: Option<i64>) -> &[i64] {
        self.children.get(&parent).map(Vec::as_slice).unwrap_or(&[])
    }

    fn roots(&self) -> &[i64] {
        self.children_of(None)
    }
}

/// Node id to (pre-order position, last descendant's position).
type Spans = HashMap<i64, (usize, usize)>;

/// One iterative pre-order pass over the nodes reachable from the roots: each node's
/// position and its last descendant's, plus the rename leaves in position order. Linear in
/// the tree, built once per load, so a hostile depth cannot exhaust the stack.
fn rename_spans(
    nodes: &HashMap<i64, DynamicNode>,
    children: &HashMap<Option<i64>, Vec<i64>>,
) -> (Spans, Vec<(usize, i64)>) {
    let mut spans: Spans = HashMap::with_capacity(nodes.len());
    let mut renames = Vec::new();
    let mut clock = 0usize;
    let roots = children.get(&None).map(Vec::as_slice).unwrap_or(&[]);
    let mut pending: Vec<(i64, bool)> = roots.iter().rev().map(|&id| (id, false)).collect();
    while let Some((id, leaving)) = pending.pop() {
        if leaving {
            if let Some(span) = spans.get_mut(&id) {
                span.1 = clock - 1;
            }
            continue;
        }
        spans.insert(id, (clock, clock));
        if nodes.get(&id).is_some_and(|n| is_rename(&n.kind)) {
            renames.push((clock, id));
        }
        clock += 1;
        pending.push((id, true));
        if let Some(below) = children.get(&Some(id)) {
            pending.extend(below.iter().rev().map(|&child| (child, false)));
        }
    }
    (spans, renames)
}

/// Loads one `Dynamic` scope (`module_def_id = ""` for an
/// `ApplicationProgram`'s own tree, or a `ModuleDef`'s `@Id`) from
/// `dynamic_node`, resolving each `choose`'s controlling `ControlKind`
/// against `parameter_ref`/`parameter`/`parameter_type` as it goes (design
/// D9 needs to know this before it can pick a code path, and `evaluate`
/// itself must not touch the database to find out).
pub fn load_tree(
    conn: &Connection,
    program_id: &str,
    module_def_id: &str,
) -> Result<DynamicTree, ProductDbError> {
    let mut stmt = conn.prepare(
        "SELECT node_id, parent_id, kind, element_id, ref_id, test, is_default,
                text, value, name, number, access, extra IS NOT NULL,
                COALESCE(inline, 0), text_parameter_ref_id
         FROM dynamic_node
         WHERE program_id = ?1 AND module_def_id = ?2
         ORDER BY node_id",
    )?;
    // `control_kind` is resolved below, per `choose` row, once the
    // statement is done.
    let mut access: Vec<(i64, String)> = Vec::new();
    let rows: Vec<(DynamicNode, Option<String>, bool)> = stmt
        .query_map(params![program_id, module_def_id], |r| {
            Ok((
                DynamicNode {
                    node_id: r.get(0)?,
                    parent_id: r.get(1)?,
                    kind: r.get(2)?,
                    element_id: r.get(3)?,
                    ref_id: r.get(4)?,
                    test: r.get(5)?,
                    is_default: r.get::<_, Option<i64>>(6)? == Some(1),
                    text: r.get(7)?,
                    value: r.get(8)?,
                    name: r.get(9)?,
                    number: r.get(10)?,
                    inline: r.get::<_, i64>(13)? == 1,
                    control_kind: None,
                    text_parameter_ref: r.get(14)?,
                },
                r.get(11)?,
                r.get(12)?,
            ))
        })?
        .collect::<Result<_, _>>()?;
    drop(stmt);

    let mut nodes = Vec::with_capacity(rows.len());
    let mut has_unmodelled_attributes = false;
    let mut opaque_nodes = Vec::new();
    for (mut node, declared, opaque) in rows {
        has_unmodelled_attributes |= opaque;
        if opaque {
            opaque_nodes.push(node.node_id);
        }
        if let Some(declared) = declared {
            access.push((node.node_id, declared));
        }
        if node.kind == "choose" {
            if let Some(rid) = node.ref_id.as_deref() {
                node.control_kind = resolve_control_kind(conn, program_id, rid)?;
            }
        }
        nodes.push(node);
    }
    let mut stmt = conn.prepare(
        "SELECT node_id, extra FROM dynamic_node
         WHERE program_id = ?1 AND module_def_id = ?2 AND kind = 'Assign'",
    )?;
    let assignments: Vec<(i64, Option<Assignment>)> = stmt
        .query_map(params![program_id, module_def_id], |r| {
            let extra: Option<String> = r.get(1)?;
            Ok((
                r.get(0)?,
                extra.as_deref().and_then(assign::parse_stored_assignment),
            ))
        })?
        .collect::<Result<_, _>>()?;
    drop(stmt);
    let mut tree = DynamicTree::from_nodes(nodes)
        .with_access(access.iter().map(|(id, token)| (*id, token.as_str())))
        .with_opaque(opaque_nodes)
        .with_assignments(assignments);
    tree.has_unmodelled_attributes = has_unmodelled_attributes;
    Ok(tree)
}

/// The full set of `Dynamic` trees one program's evaluation can reach:
/// the program's own tree (`module_def_id = ""`), plus every `ModuleDef`
/// tree stored under this `program_id`, keyed by `ModuleDef/@Id` (design
/// D13). Nothing is copied or pre-expanded (design D12) — `evaluate`
/// follows a `Module` node into the matching entry here at walk time.
#[derive(Debug, Clone, Default)]
pub struct ProgramTrees {
    program: DynamicTree,
    modules: HashMap<String, DynamicTree>,
    /// Every `ModuleDef/Arguments/Argument` declared anywhere in this
    /// program, keyed by the declaration's own `@Id` — the id a
    /// `Module`'s `NumericArg`/`TextArg` binding names in its `@RefId`
    /// (design D48). Empty for a `ProgramTrees` built by `single` or by
    /// `from_parts` without `with_arguments`, which is what every
    /// pre-task-12 hand-built test tree is: no declarations, so no
    /// substitution, so those trees evaluate exactly as they did before.
    arguments: HashMap<String, ModuleDefArgument>,
    /// ADR-0168: each `ParameterRef`'s product default (its own `@Value`,
    /// else its parameter's), as [`resolve_values`] falls back to it. Empty
    /// for hand-built trees unless given with [`ProgramTrees::with_defaults`].
    defaults: HashMap<String, String>,
}

/// One `ModuleDef/Arguments/Argument` declaration (design D47). The
/// `ModuleDef`-scoped *name* is the interesting field: it is the token a
/// `{{Name}}` placeholder in that `ModuleDef`'s own `Dynamic` tree spells,
/// and the published schema gives it a type of its own — `Identifier50_t`,
/// "This type is for specifying the name of `ModuleDef\Arguments\Argument`"
/// (`Project Schema23 v01.00.00` §1.1.3.9, **[D]**).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleDefArgument {
    /// `Argument/@Id`.
    pub id: String,
    /// The `ModuleDef/@Id` this declaration belongs to.
    pub module_def_id: String,
    /// `Argument/@Name`. `None` when the file omitted it, which no file in
    /// the installed corpus does (**[V]**) and which leaves the argument
    /// permanently unresolvable by name.
    pub name: Option<String>,
    /// `Argument/@Type`, verbatim. `None` means the attribute was absent,
    /// which is how every numeric declaration in the installed corpus is
    /// written (**[V]**). See [`ArgumentKind`] for how it is read.
    pub arg_type: Option<String>,
    /// `Argument/@Allocates`, the memory-allocation facet. Stored, loaded,
    /// and deliberately not interpreted: the constructs that would consume
    /// it (`Memory/@BaseOffset`, `ComObject/@BaseNumber`) live in the
    /// `Static` half of the file, which `evaluate` cannot reach and this
    /// crate does not model.
    pub allocates: Option<i64>,
}

/// How an argument declaration's `@Type` is read (design D50). The
/// published `ModuleDefArgType_t` enumeration has exactly three facets —
/// `Numeric`, `Text`, `AllocatorRef` (`Project Schema23 v01.00.00`
/// §1.1.2.38, **[D]**) — and this build interprets two of them.
///
/// `AllocatorRef` is **unattested**: zero occurrences in the whole
/// installed corpus and zero hits in either KNX specification knowledge
/// base (**[V]**, goal-completion task 12 — see the design document's task
/// 12 addendum for what was searched). No source anywhere states what it
/// means, so nothing here guesses; a declaration that spells it is
/// reported as [`Diagnostic::UnsupportedModuleArgumentKind`] and its
/// bindings are not substituted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArgumentKind {
    /// `@Type` absent, or spelled `Numeric`.
    Numeric,
    /// `@Type="Text"`.
    Text,
    /// Anything else, `AllocatorRef` included.
    Unsupported,
}

impl ModuleDefArgument {
    pub fn kind(&self) -> ArgumentKind {
        match self.arg_type.as_deref() {
            None | Some("Numeric") => ArgumentKind::Numeric,
            Some("Text") => ArgumentKind::Text,
            Some(_) => ArgumentKind::Unsupported,
        }
    }
}

impl ProgramTrees {
    /// Whether the program's own `Dynamic` tree has any node at all
    /// (ISSUE-08). An empty tree activates nothing, which says nothing
    /// about the program's objects: there was nothing to evaluate.
    pub fn has_program_tree(&self) -> bool {
        !self.program.nodes.is_empty()
    }

    /// Builds a `ProgramTrees` from an already-loaded program tree and its
    /// already-loaded `ModuleDef` trees. The database-touching counterpart
    /// is `load_program_trees`.
    pub fn from_parts(program: DynamicTree, modules: HashMap<String, DynamicTree>) -> ProgramTrees {
        ProgramTrees {
            program,
            modules,
            arguments: HashMap::new(),
            defaults: HashMap::new(),
        }
    }

    /// Attaches the program's `ModuleDef` argument declarations. A separate
    /// step rather than a third `from_parts` parameter so that every
    /// pre-task-12 caller keeps compiling and keeps meaning what it meant:
    /// a tree set with no declarations substitutes nothing.
    /// Declares the product default of each named `ParameterRef`, as
    /// [`load_program_trees`] reads it (ADR-0168).
    pub fn with_defaults<K: Into<String>, V: Into<String>>(
        mut self,
        defaults: impl IntoIterator<Item = (K, V)>,
    ) -> ProgramTrees {
        self.defaults = defaults
            .into_iter()
            .map(|(k, v)| (k.into(), v.into()))
            .collect();
        self
    }

    pub fn with_arguments(
        mut self,
        arguments: impl IntoIterator<Item = ModuleDefArgument>,
    ) -> ProgramTrees {
        self.arguments = arguments.into_iter().map(|a| (a.id.clone(), a)).collect();
        self
    }

    fn argument(&self, id: &str) -> Option<&ModuleDefArgument> {
        self.arguments.get(id)
    }

    /// A program with no `ModuleDef` trees at all — every existing
    /// hand-built-tree unit test from before this slice becomes
    /// `evaluate(&ProgramTrees::single(tree), &values)`, a mechanical
    /// change (plan Task 1 step 4).
    pub fn single(program: DynamicTree) -> ProgramTrees {
        ProgramTrees {
            program,
            modules: HashMap::new(),
            arguments: HashMap::new(),
            defaults: HashMap::new(),
        }
    }

    fn module(&self, module_def_id: &str) -> Option<&DynamicTree> {
        self.modules.get(module_def_id)
    }

    /// Every `ParameterRef` id referenced anywhere in the `ModuleDef`'s own
    /// `Dynamic` tree: `ParameterRefRef/@RefId`, `choose/@ParamRefId` (stored
    /// as the node's `ref_id`), a rename leaf's `TextParameterRefId`, and
    /// `Assign` target/source parameter refs. WP-07 defect 3: a
    /// module-scoped value key may only name a reference this tree
    /// references — a program-level-only or other-`ModuleDef` id is refused.
    pub(crate) fn module_referenced_parameter_refs(&self, module_def_id: &str) -> HashSet<String> {
        let mut refs = HashSet::new();
        let Some(tree) = self.modules.get(module_def_id) else {
            return refs;
        };
        for node in tree.nodes.values() {
            match node.kind.as_str() {
                "ParameterRefRef" | "choose" => {
                    if let Some(r) = &node.ref_id {
                        refs.insert(r.clone());
                    }
                }
                "Assign" => {
                    if let Some(Some(assignment)) = tree.assignments.get(&node.node_id) {
                        refs.insert(assignment.target.clone());
                        if let AssignSource::Parameter(source) = &assignment.source {
                            refs.insert(source.clone());
                        }
                    }
                }
                _ => {}
            }
            if let Some(r) = &node.text_parameter_ref {
                refs.insert(r.clone());
            }
        }
        refs
    }
}

/// Loads every `Dynamic` scope this program's evaluation can reach: its
/// own tree, plus one tree per distinct `module_def_id` already stored for
/// it (design D13). `load_tree` itself needs no change beyond step 1 —
/// it is already scoped by `(program_id, module_def_id)`, which is exactly
/// what a `ModuleDef`'s own tree is keyed by (slice 1's D2).
pub fn load_program_trees(
    conn: &Connection,
    program_id: &str,
) -> Result<ProgramTrees, ProductDbError> {
    let program = load_tree(conn, program_id, "")?;

    let mut stmt =
        conn.prepare("SELECT DISTINCT module_def_id FROM dynamic_node WHERE program_id = ?1")?;
    let module_def_ids: Vec<String> = stmt
        .query_map([program_id], |r| r.get(0))?
        .collect::<Result<_, _>>()?;
    drop(stmt);

    let mut modules = HashMap::with_capacity(module_def_ids.len());
    for module_def_id in module_def_ids {
        // `""` is the program's own scope, already loaded above as
        // `program` — not a `ModuleDef` id, so it is not re-inserted here.
        if module_def_id.is_empty() {
            continue;
        }
        let tree = load_tree(conn, program_id, &module_def_id)?;
        modules.insert(module_def_id, tree);
    }
    Ok(ProgramTrees::from_parts(program, modules)
        .with_arguments(load_module_def_arguments(conn, program_id)?)
        .with_defaults(load_defaults(conn, program_id)?))
}

/// Each `ParameterRef`'s product default, `parameter_ref.value` before
/// `parameter.value`, as [`resolve_values`] falls back to them.
fn load_defaults(
    conn: &Connection,
    program_id: &str,
) -> Result<HashMap<String, String>, ProductDbError> {
    let mut stmt = conn.prepare(
        "SELECT pr.id, COALESCE(pr.value, p.value)
         FROM parameter_ref pr
         JOIN parameter p ON p.program_id = pr.program_id AND p.id = pr.parameter_id
         WHERE pr.program_id = ?1",
    )?;
    let rows = stmt
        .query_map([program_id], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, Option<String>>(1)?))
        })?
        .filter_map(|row| row.map(|(id, value)| value.map(|v| (id, v))).transpose())
        .collect::<Result<HashMap<_, _>, _>>()?;
    Ok(rows)
}

/// Loads every `ModuleDef/Arguments/Argument` declaration stored for one
/// program (design D48). Declarations live in `module_def_argument`, not in
/// any `Dynamic` tree — `Arguments` sits outside `Dynamic` — so this is a
/// query of its own rather than another `load_tree` scope.
pub fn load_module_def_arguments(
    conn: &Connection,
    program_id: &str,
) -> Result<Vec<ModuleDefArgument>, ProductDbError> {
    let mut stmt = conn.prepare(
        "SELECT id, module_def_id, name, arg_type, allocates
         FROM module_def_argument
         WHERE program_id = ?1
         ORDER BY module_def_id, position",
    )?;
    let rows = stmt
        .query_map([program_id], |r| {
            Ok(ModuleDefArgument {
                id: r.get(0)?,
                module_def_id: r.get(1)?,
                name: r.get(2)?,
                arg_type: r.get(3)?,
                allocates: r.get(4)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

/// `choose/@ParamRefId` -> `parameter_ref.parameter_id` ->
/// `parameter.parameter_type_id` -> `parameter_type.kind`. `None` when any
/// link in that chain is missing — a dangling reference, which the corpus
/// (RESEARCH.md §4.3) never shows but real manufacturer data is not
/// guaranteed to avoid.
fn resolve_control_kind(
    conn: &Connection,
    program_id: &str,
    param_ref_id: &str,
) -> Result<Option<ControlKind>, ProductDbError> {
    let kind: Option<String> = conn
        .query_row(
            "SELECT pt.kind
             FROM parameter_ref pr
             JOIN parameter p ON p.program_id = pr.program_id AND p.id = pr.parameter_id
             JOIN parameter_type pt ON pt.program_id = p.program_id AND pt.id = p.parameter_type_id
             WHERE pr.program_id = ?1 AND pr.id = ?2",
            params![program_id, param_ref_id],
            |r| r.get(0),
        )
        .optional()?;
    Ok(kind.map(|k| match k.as_str() {
        "None" => ControlKind::TypeNone,
        "Number" | "Restriction" => ControlKind::Comparable,
        _ => ControlKind::Unsupported(k),
    }))
}

/// Parameter values available to a `Dynamic` tree evaluation, in two
/// scopes (design D35). `unscoped` is keyed by declared `ParameterRef`
/// id — the same id `choose/@ParamRefId` and `ParameterRefRef/@RefId`
/// use, and the same one a project's program-level `ParameterInstance`
/// carries (`DATA_MODEL.md` §10). `scoped` is keyed by `(module_id,
/// declared_ref_id)`, where `module_id` is the program-side `Module/@Id`
/// (`ModuleScope::module_id`) — one `Module` instantiation's own stored
/// values, held apart from every other instantiation of the same
/// `ModuleDef` and from the program default (design D36). Not an opaque
/// type: `From<HashMap<String, String>>` lets a unit test build the
/// unscoped half with a literal, without going through `resolve_values`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ValueMap {
    unscoped: HashMap<String, String>,
    scoped: HashMap<(String, String), String>,
    /// Validated stored instance evidence, deliberately separate from the
    /// maps consumed by Dynamic evaluation (ADR-0107). Never seeded by defaults.
    instances: HashMap<(String, String, String), String>,
}

impl ValueMap {
    /// Exact stored value of one imported instance. Never returns a default
    /// or another sibling's value; not consumed by Dynamic evaluation.
    pub fn get_instance(&self, module_id: &str, instance_id: &str, ref_id: &str) -> Option<&str> {
        self.instances
            .get(&(module_id.into(), instance_id.into(), ref_id.into()))
            .map(String::as_str)
    }

    /// Insert a validated stored instance value (ADR-0107).
    pub fn insert_instance(
        &mut self,
        module_id: String,
        instance_id: String,
        ref_id: String,
        raw: String,
    ) {
        self.instances.insert((module_id, instance_id, ref_id), raw);
    }

    /// The value for `ref_id` within `scope`: the scope's own stored value
    /// if it has one, otherwise the program-level value (design D36).
    /// `scope: None` reads the program-level value only. Never falls back
    /// to another instantiation's scoped value, and a scope with no
    /// `module_id` (design D37) can never have a scoped value to find.
    pub fn get(&self, scope: Option<&ModuleScope>, ref_id: &str) -> Option<&str> {
        if let Some(module_id) = scope.and_then(|s| s.module_id.as_deref()) {
            if let Some(v) = self
                .scoped
                .get(&(module_id.to_string(), ref_id.to_string()))
            {
                return Some(v.as_str());
            }
        }
        self.unscoped.get(ref_id).map(String::as_str)
    }

    /// The program-level value for `ref_id`, ignoring scope entirely —
    /// the display path's `ProgramDefault` fallback.
    pub fn get_unscoped(&self, ref_id: &str) -> Option<&str> {
        self.unscoped.get(ref_id).map(String::as_str)
    }

    /// Stores one instantiation's own value, keyed by `(module_id,
    /// ref_id)` — never `module_node` (design D35: that `i64` is a
    /// product-database row number, meaningless to the project side and
    /// unstable across a package reinstall).
    pub fn insert_scoped(&mut self, module_id: String, ref_id: String, value: String) {
        self.scoped.insert((module_id, ref_id), value);
    }

    /// Number of stored scoped values, across every `module_id`.
    pub fn len_scoped(&self) -> usize {
        self.scoped.len()
    }
}

impl From<HashMap<String, String>> for ValueMap {
    /// Wraps a flat map as the unscoped half only — the shape every
    /// pre-T18-slice-4 caller already had.
    fn from(unscoped: HashMap<String, String>) -> Self {
        ValueMap {
            unscoped,
            scoped: HashMap::new(),
            instances: HashMap::new(),
        }
    }
}

/// Assembles a `ValueMap` per design D6's resolution order: `supplied`
/// wins where present; everything else falls back to `parameter_ref.value`,
/// then `parameter.value`. A ref with none of the three is simply absent
/// from the result — `evaluate` turns that absence into `Diagnostic::MissingValue`
/// only for the refs it actually needs during a given walk, rather than
/// pre-flagging every parameter a tree happens to declare, most of which a
/// given evaluation may never reach. Returns unscoped values only — no
/// per-`Module`-instantiation value enters here (that is Task 3's write
/// path); `evaluate` sees an empty `scoped` half for every caller of this
/// function today.
pub fn resolve_values(
    conn: &Connection,
    program_id: &str,
    supplied: &HashMap<String, String>,
) -> Result<ValueMap, ProductDbError> {
    let mut values = supplied.clone();
    let mut stmt = conn.prepare(
        "SELECT pr.id, pr.value, p.value
         FROM parameter_ref pr
         JOIN parameter p ON p.program_id = pr.program_id AND p.id = pr.parameter_id
         WHERE pr.program_id = ?1",
    )?;
    let rows: Vec<(String, Option<String>, Option<String>)> = stmt
        .query_map([program_id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
        .collect::<Result<_, _>>()?;
    for (id, ref_value, param_value) in rows {
        if let std::collections::hash_map::Entry::Vacant(e) = values.entry(id) {
            if let Some(v) = ref_value.or(param_value) {
                e.insert(v);
            }
        }
    }
    Ok(values.into())
}

/// [`resolve_values`] over a request's ordered values, answering the
/// unscoped effective values alone, ordered by `ParameterRef` id: what a
/// download's image was built from (ADR-0173). A supplied key the program
/// does not declare stays, as `resolve_values` keeps it.
pub fn resolve_unscoped_values(
    conn: &Connection,
    program_id: &str,
    supplied: &std::collections::BTreeMap<String, String>,
) -> Result<std::collections::BTreeMap<String, String>, ProductDbError> {
    let supplied: HashMap<String, String> = supplied.clone().into_iter().collect();
    Ok(resolve_values(conn, program_id, &supplied)?
        .unscoped
        .into_iter()
        .collect())
}

/// The module-scoped half of a written request, decomposed: every supplied
/// key that matches `^(.*)_M-(\d+)_MI-(\d+)_(.*)$` becomes
/// `(module_id, declared ref id) -> raw`, where `module_id` is the
/// reconstructed `Module/@Id` (`{prefix}_M-{module_digits}_MI-{mi_digits}`).
/// Keys that do not decompose stay unscoped and are ignored here (they are
/// reported by [`resolve_unscoped_values`]'s caller as today). A module id
/// without a parseable `_MI-<k>` counter is skipped, never guessed
/// (ADR-0189).
pub fn resolve_scoped_values(
    supplied: &std::collections::BTreeMap<String, String>,
) -> std::collections::BTreeMap<(String, String), String> {
    let mut scoped: std::collections::BTreeMap<(String, String), String> =
        std::collections::BTreeMap::new();
    for (ets_id, raw) in supplied {
        let Some((prefix, module_digits, mi_digits, suffix)) =
            crate::device_evaluation::decompose_module_qualified(ets_id)
        else {
            continue;
        };
        // The reconstructed key is injective in `ets_id` (rightmost marker),
        // so two distinct supplied ids can never collide on one key.
        let module_id = format!("{prefix}_M-{module_digits}_MI-{mi_digits}");
        scoped.insert((module_id, suffix), raw.clone());
    }
    scoped
}

/// Everything `evaluate` could not decide. Returned, never logged, never
/// swallowed (design D6). `choose_node`/`when_node`/`node_id` are the
/// `dynamic_node.node_id` of the element in question, within the tree
/// `evaluate` was called with — meaningful only alongside that tree's
/// `(program_id, module_def_id)`, which this type does not itself carry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Diagnostic {
    /// ADR-0062: the shared work quota refused admission at this source node.
    /// Recorded once per evaluation; its admitted prefix is incomplete, not
    /// an exhaustive inventory of omitted descendants or safe write authority.
    EvaluationWorkBudgetExhausted { node_id: i64, budget: usize },
    /// [A] Inferred from RESEARCH.md §4.3: 5570 of 8732 default-less
    /// `choose` elements in the corpus have a legal value no `when` covers.
    /// The conservative reading — activate nothing rather than guess a
    /// branch — is this project's data-integrity rule, not a documented
    /// KNX rule. Also covers the case where the controlling value could be
    /// resolved and parsed but simply matched nothing.
    NoBranchMatched {
        choose_node: i64,
        param_ref: Option<String>,
        observed_value: String,
    },
    /// A `when/@test` did not parse as `Condition_t` (D7). That `when` is
    /// treated as never matching — not as always matching, and not as an
    /// error that aborts evaluating its siblings.
    UnparsableTest { when_node: i64, raw: String },
    /// A `choose/@ParamRefId` does not resolve to a `parameter_ref` backed
    /// by a `parameter`/`parameter_type` this build can read. Nothing under
    /// the `choose` activates; unlike `MissingValue`, this is not about the
    /// *value* being absent, but about not knowing what kind of comparison
    /// (if any) even applies.
    UnresolvedParamRef {
        choose_node: i64,
        param_ref: Option<String>,
    },
    /// ADR-0061: the declaration resolves, but its stored catalogue kind
    /// is neither Number nor Restriction nor the existing None exception.
    /// No branch is evaluated, including the default; refs below are named
    /// through the bounded structural-refusal path, not activated.
    UnsupportedControlKind {
        choose_node: i64,
        param_ref: Option<String>,
        kind: String,
    },
    /// The controlling value resolved but is not a valid `Condition_t`
    /// number.
    NonNumericValue {
        choose_node: i64,
        param_ref: Option<String>,
        raw: String,
    },
    /// [A] Design D9: a `TypeNone`-controlled `choose` whose children are
    /// not exactly one `when default="true"` — the one shape all 604
    /// corpus occurrences share. The Standard states a `TypeNone` parameter
    /// cannot control a `choose` at all, so there is no defined behaviour
    /// for any other shape; nothing activates.
    UnexpectedTypeNoneShape { choose_node: i64 },
    /// An element kind this build does not recognize in this position
    /// (design D10). Its subtree is not evaluated; references inside are
    /// named by [`Diagnostic::RefBelowSkippedNode`] only within the shared
    /// activation budget (ADR-0041). A budget diagnostic marks truncation,
    /// not an exhaustive inventory of every omitted descendant.
    UnrecognizedNode { node_id: i64, kind: String },
    /// ADR-0041 (PDB-9), amending D10: a `ParameterRefRef`,
    /// `ComObjectRefRef` or `Module` below a node the walk refuses for a
    /// *structural* reason. `skipped_node` is that node: an unrecognized
    /// kind, a non-`when` child of a `choose`, a `choose` with
    /// `UnresolvedParamRef`, `UnsupportedControlKind` or `UnexpectedTypeNoneShape`, a recognized
    /// layout container (`Rows`/`Columns`), or a recognized leaf
    /// (`ParameterRefRef`, `ComObjectRefRef`, `ParameterSeparator`,
    /// `Assign`) that unexpectedly has children. The reference is *not*
    /// activated (that would guess at the skipped node's meaning) but it no
    /// longer vanishes. Reported in document order, every `choose` branch
    /// included; a `Module`'s own argument bindings are not references and
    /// are not descended (D19). Counted against `MAX_MODULE_ACTIVATIONS`.
    ///
    /// Deliberately *not* emitted for value-dependent refusals
    /// (`MissingValue`, `NonNumericValue`, `NoBranchMatched`): there the
    /// branches are conditionally hidden by design and the `choose` itself
    /// is already named. Nor for a `Module` that is not expanded
    /// (`ModuleDefNotFound`, cycle, depth, expansion budget): the `Module`
    /// is named by its own diagnostic, but its `ModuleDef`'s contents are
    /// not enumerated.
    RefBelowSkippedNode {
        skipped_node: i64,
        ref_node: i64,
        kind: String,
        ref_id: Option<String>,
    },
    /// Design D17: a `Module/@RefId` is absent, or names a `ModuleDef`
    /// with no stored tree for this program. The `Module` is not
    /// descended — not even its own `NumericArg`/`TextArg` children
    /// (design D19), which are argument bindings, not activations, in
    /// either outcome.
    ModuleDefNotFound {
        node_id: i64,
        ref_id: Option<String>,
    },
    /// A `Module` node whose expansion would repeat a `ModuleDef` already
    /// active somewhere up its own nesting chain — a genuine cycle, not
    /// merely a depth limit. Detected by walking the enclosing
    /// `ModuleScope` chain (`ModuleScope::parent`) and comparing
    /// `module_def_id`s *before* attempting to expand, so a cycle is
    /// caught at its first repeat rather than only once
    /// `MAX_MODULE_NESTING_DEPTH` is reached. The subtree is not
    /// descended — recursing into a cycle is exactly the stack-overflow
    /// risk this diagnostic exists to refuse instead of hitting.
    ModuleCycleDetected {
        node_id: i64,
        ref_id: Option<String>,
    },
    /// A `Module` node whose expansion would sit deeper than
    /// [`MAX_MODULE_NESTING_DEPTH`] allows. `depth` is the nesting depth
    /// the expansion would have occupied had it proceeded (always
    /// `MAX_MODULE_NESTING_DEPTH + 1` today, since `walk` checks before
    /// each recursive step rather than after). The subtree is not
    /// descended.
    ModuleNestingTooDeep {
        node_id: i64,
        ref_id: Option<String>,
        depth: usize,
    },
    /// One of two total-work budgets tripped, distinguished by which
    /// constant `budget` carries:
    ///
    /// - `budget == MAX_MODULE_EXPANSIONS`: `node_id` names a `Module`
    ///   node whose expansion would be the `MAX_MODULE_EXPANSIONS + 1`th
    ///   `Module` expansion performed by this `evaluate` call — not a
    ///   per-chain depth bound (see [`MAX_MODULE_EXPANSIONS`]'s own doc
    ///   comment for why the depth bound alone cannot catch this: fan-out
    ///   multiplies per level across many distinct, non-cyclic chains,
    ///   none of which individually reaches [`MAX_MODULE_NESTING_DEPTH`]).
    ///   The subtree is not descended, and no further `Module` anywhere
    ///   in this call is descended either once this budget is spent.
    /// - `budget == MAX_MODULE_ACTIVATIONS` (fix round 2): `node_id`
    ///   names the node at which the spent budget was first noticed —
    ///   either a `ParameterRefRef`/`ComObjectRefRef` whose activation
    ///   would be the `MAX_MODULE_ACTIVATIONS + 1`th recorded by this
    ///   call, combined across `parameter_refs` and `com_object_refs`,
    ///   or, since fix round 3, the `Module` node whose expansion was
    ///   refused because the budget was already spent when the walk
    ///   reached it. Which of the two it is depends on DFS order and on
    ///   nothing else; both are ordinary. See [`MAX_MODULE_ACTIVATIONS`]'s
    ///   own doc comment. Recorded once; every further ref or expansion
    ///   that would also cross the budget is dropped without a repeat
    ///   diagnostic.
    ///
    /// Either way: refused loudly, never crashed into, never silently
    /// truncated wholesale — only this one diagnostic marks where the
    /// budget was reached.
    ModuleExpansionBudgetExhausted {
        node_id: i64,
        ref_id: Option<String>,
        budget: usize,
    },
    /// A `choose`'s controlling `ParameterRef` resolved to a real
    /// comparable parameter, but no value for it exists anywhere in the
    /// resolution chain (supplied, `parameter_ref.value`, `parameter.value`).
    MissingValue {
        choose_node: i64,
        param_ref: Option<String>,
    },
    /// [V] `Module/@Id` is present on 102/102 corpus elements, but it is an
    /// optional attribute. Without it, this instantiation cannot be matched
    /// to a project-side `ModuleInstance`, so its stored per-channel values
    /// are unreachable and it evaluates against program defaults.
    ModuleWithoutId { node_id: i64 },
    /// A `Module` child that binds an argument (`NumericArg`/`TextArg`)
    /// but cannot be resolved to a declaration: no `@RefId`, no `@Value`,
    /// an `@RefId` naming no `ModuleDef/Arguments/Argument` this program
    /// declares, or a declaration with no `@Name` to bind to. The binding
    /// is reported, never dropped — an argument the evaluator cannot
    /// interpret is a compatibility fact, not a rounding error (design
    /// D50).
    ModuleArgumentNotBound {
        /// The binding element's own `node_id`, not the `Module`'s.
        node_id: i64,
        ref_id: Option<String>,
    },
    /// An argument construct this build does not interpret: a `Module`
    /// child that is neither `NumericArg` nor `TextArg`, or a declaration
    /// whose `@Type` is outside the two facets of `ModuleDefArgType_t`
    /// this build reads — `AllocatorRef` being the one such facet the
    /// published schema names (§1.1.2.38, **[D]**) and the one with zero
    /// attestation anywhere (**[V]**, task 12). Reported, never guessed at
    /// (design D50).
    UnsupportedModuleArgumentKind {
        node_id: i64,
        /// The element name, or the `@Type` spelling, that was met.
        kind: String,
    },
    /// A `{{Name}}` placeholder in an activated element's `@Text` whose
    /// `Name` matches no argument bound in the enclosing scope. The text
    /// keeps the placeholder verbatim — substituting an empty string would
    /// destroy the only evidence that something was meant to go there
    /// (design D50).
    ///
    /// Purely numeric placeholders (`{{0}}`, `{{1}}`) are a different,
    /// separately-attested family — 948 occurrences corpus-wide against
    /// 978 named ones (**[V]**, task 12) — tied to `TextParameterRefId`,
    /// not to module arguments. They are left verbatim and are *not*
    /// reported here: nothing about them is unresolved by this mechanism,
    /// because they were never this mechanism's to resolve.
    UnresolvedTextPlaceholder { node_id: i64, name: String },
    /// ADR-0168: a `choose` controller placed only in inactive branches is
    /// set by an active `Assign` to a value other than the one read for it
    /// (or to an unknown one). ETS evaluates such a controller with the
    /// assigned value; this build does not execute `Assign`, so the
    /// activation would differ and is reported instead.
    AssignedControllerDiffers {
        /// The `Assign` element's `node_id`.
        assign_node: i64,
        param_ref: String,
        assigned_value: Option<String>,
        observed_value: Option<String>,
    },
}

impl Diagnostic {
    fn node_id(&self) -> i64 {
        match self {
            Self::NoBranchMatched { choose_node, .. }
            | Self::UnresolvedParamRef { choose_node, .. }
            | Self::UnsupportedControlKind { choose_node, .. }
            | Self::NonNumericValue { choose_node, .. }
            | Self::UnexpectedTypeNoneShape { choose_node }
            | Self::MissingValue { choose_node, .. } => *choose_node,
            Self::UnparsableTest { when_node, .. } => *when_node,
            Self::RefBelowSkippedNode { ref_node, .. } => *ref_node,
            Self::EvaluationWorkBudgetExhausted { node_id, .. }
            | Self::UnrecognizedNode { node_id, .. }
            | Self::ModuleDefNotFound { node_id, .. }
            | Self::ModuleCycleDetected { node_id, .. }
            | Self::ModuleNestingTooDeep { node_id, .. }
            | Self::ModuleExpansionBudgetExhausted { node_id, .. }
            | Self::ModuleWithoutId { node_id }
            | Self::ModuleArgumentNotBound { node_id, .. }
            | Self::UnsupportedModuleArgumentKind { node_id, .. }
            | Self::UnresolvedTextPlaceholder { node_id, .. } => *node_id,
            Self::AssignedControllerDiffers { assign_node, .. } => *assign_node,
        }
    }

    /// Whether this diagnostic can stand between a ref and its activation
    /// (ISSUE-08): after it, "not activated" may be wrong, not just
    /// conditional. `false` only for the three that cannot:
    ///
    /// - `NoBranchMatched`: the `choose` read a known value and no `when`
    ///   covers it. Activating nothing is the evaluator's `[A]` rule, and
    ///   a device read back octet for octet agreed with it (RESEARCH
    ///   §19.2 "Unmatched `choose`"); the download planner accepts it on
    ///   the same evidence.
    /// - `UnresolvedTextPlaceholder`: about label text, never about which
    ///   refs activate.
    /// - `UnrecognizedNode` of a `Button`: a script handler that runs only
    ///   when clicked and never has children; a ref placed below one is
    ///   still reported as `RefBelowSkippedNode`.
    ///
    /// Every other variant means some subtree was not walked or not walked
    /// with a known value, so an object not activated may still be.
    pub fn may_hide_refs(&self) -> bool {
        match self {
            Diagnostic::NoBranchMatched { .. } | Diagnostic::UnresolvedTextPlaceholder { .. } => {
                false
            }
            Diagnostic::UnrecognizedNode { kind, .. } if kind == "Button" => false,
            Diagnostic::UnparsableTest { .. }
            | Diagnostic::UnresolvedParamRef { .. }
            | Diagnostic::UnsupportedControlKind { .. }
            | Diagnostic::NonNumericValue { .. }
            | Diagnostic::UnexpectedTypeNoneShape { .. }
            | Diagnostic::UnrecognizedNode { .. }
            | Diagnostic::RefBelowSkippedNode { .. }
            | Diagnostic::ModuleDefNotFound { .. }
            | Diagnostic::ModuleCycleDetected { .. }
            | Diagnostic::ModuleNestingTooDeep { .. }
            | Diagnostic::ModuleExpansionBudgetExhausted { .. }
            | Diagnostic::EvaluationWorkBudgetExhausted { .. }
            | Diagnostic::MissingValue { .. }
            | Diagnostic::ModuleWithoutId { .. }
            | Diagnostic::ModuleArgumentNotBound { .. }
            | Diagnostic::UnsupportedModuleArgumentKind { .. }
            | Diagnostic::AssignedControllerDiffers { .. } => true,
        }
    }
}

/// Which expansion produced a given activation or diagnostic (design D14).
/// `None` means the application program's own tree; `Some` names the
/// `Module` element in that tree whose expansion is being walked. Node ids
/// collide across `Dynamic` trees (`dynamic_node.node_id` restarts at
/// every `Dynamic` root, `dynamic/parse.rs`'s `handle_dynamic_element`) and
/// a `ModuleDef`'s local `ParameterRef`/`ComObjectRef` ids are reused
/// verbatim by every instantiating `Module` (RESEARCH.md §4.4) — an
/// unqualified result is ambiguous in both ways at once, which is why this
/// type exists and why every `ActiveRef`/`ScopedDiagnostic` carries one.
impl ModuleScope {
    /// The chain from the program root down to and including this scope, for
    /// `ActiveRename::scope` (WP-05 `rename-text-parameter-ref-v1`).
    pub fn into_chain(self) -> Vec<ModuleScope> {
        vec![self]
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ModuleScope {
    /// `dynamic_node.node_id` of the `Module` element that produced this
    /// scope, within the tree named by `parent` (the program's own tree
    /// when `parent` is `None`, otherwise `parent`'s own `module_def_id`
    /// tree). Unique within *that* tree, but — since nested expansion —
    /// no longer unique on its own across the whole evaluation: two
    /// different nesting chains can each reuse the same `node_id` at
    /// their own respective depth, because `dynamic_node.node_id` resets
    /// per `(program_id, module_def_id)`. Identity therefore needs the
    /// full chain (`ScopeKey` below), not `module_node` alone.
    pub module_node: i64,
    /// `Module/@Id`, for human-readable reporting. `None` if the element
    /// carries no `@Id`. Never relied on for identity.
    pub module_id: Option<String>,
    /// `Module/@RefId`, i.e. the `ModuleDef/@Id` whose tree was walked.
    pub module_def_id: String,
    /// This instantiation's resolved argument bindings, in the document
    /// order of the `Module`'s own `NumericArg`/`TextArg` children (design
    /// D48): each declaration's `@Name` paired with the `@Value` this
    /// `Module` bound it to. A `Vec`, not a map, because it holds three
    /// entries in the widest corpus sample and a linear scan of three is
    /// cheaper than hashing — and because `ModuleScope` is `Hash`, which a
    /// `HashMap` field would not be.
    ///
    /// This is what makes two instantiations of one `ModuleDef` differ:
    /// everything else in the scope describes *where* the expansion
    /// happened, this describes what it was told.
    pub arguments: Vec<BoundArgument>,
    /// The enclosing scope one level up the nesting chain: `None` when
    /// this `Module` was found in the application program's own tree
    /// (nesting depth 1); `Some` when it was found inside another
    /// expanded `ModuleDef`'s tree (nested-expansion addendum, task 11).
    /// `Rc`, not `Box` (fix round 2, blocking finding 1's residual): every
    /// activated `ParameterRefRef`/`ComObjectRefRef` clones its enclosing
    /// scope into `ActiveRef::scope`, and with a boxed chain that clone
    /// walked and reallocated every ancestor — `Rc::clone` is a refcount
    /// bump instead, turning a ~1.5 kB deep clone per ref into 8 bytes.
    /// The chain can never grow past [`MAX_MODULE_NESTING_DEPTH`] `Rc`s
    /// deep, because `walk` refuses to expand a `Module` any deeper than
    /// that.
    pub parent: Option<Rc<ModuleScope>>,
}

/// One resolved argument binding: a `ModuleDef/Arguments/Argument`'s
/// declared `@Name` and the `@Value` one `Module` bound to it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BoundArgument {
    /// `Argument/@Id`, the target of `Memory/@BaseOffset` (an IDREF).
    pub id: String,
    pub name: String,
    pub value: String,
}

impl ModuleScope {
    /// The value bound to the argument with `Argument/@Id` `id` in this
    /// scope, as `Memory/@BaseOffset` and `ComObject/@BaseNumber` refer to it.
    pub fn argument_by_id(&self, id: &str) -> Option<&str> {
        self.arguments
            .iter()
            .find(|a| a.id == id)
            .map(|a| a.value.as_str())
    }

    /// The value bound to `name` in *this* scope. Deliberately not
    /// recursive up the `parent` chain: `Identifier50_t` names a
    /// `ModuleDef`'s own argument (**[D]**, §1.1.3.9), the corpus has no
    /// nested `Module` at all to show otherwise (**[V]**), and inventing
    /// outer-scope inheritance would be inventing semantics.
    pub fn argument(&self, name: &str) -> Option<&str> {
        self.arguments
            .iter()
            .find(|a| a.name == name)
            .map(|a| a.value.as_str())
    }

    /// Nesting depth of this scope: 1 for a `Module` found directly in
    /// the application program's own tree, 2 for one found inside that
    /// expansion's `ModuleDef` tree, and so on.
    pub fn depth(&self) -> usize {
        1 + self.parent.as_deref().map_or(0, ModuleScope::depth)
    }

    /// Whether `module_def_id` already appears somewhere in this scope's
    /// own chain (this scope's own `module_def_id` included) — the cycle
    /// test: expanding `module_def_id` again from here would re-enter a
    /// `ModuleDef` already being walked.
    fn chain_contains(&self, module_def_id: &str) -> bool {
        self.module_def_id == module_def_id
            || self
                .parent
                .as_deref()
                .is_some_and(|p| p.chain_contains(module_def_id))
    }

    /// The `module_node` chain, outermost first, ending with this scope's
    /// own — the full-identity key nested dedup needs (see `module_node`'s
    /// own doc comment for why `module_node` alone is not enough). `pub`
    /// (fix round 1, blocking finding 4, goal-completion task 11) so
    /// callers outside this crate — `apps/knx-server`'s parameter-panel
    /// section grouping, specifically — can key on the same full chain
    /// this crate's own `Activation` dedup uses, instead of falling back
    /// to the flat `module_node` that two different nesting chains can
    /// share.
    pub fn node_chain(&self) -> Vec<i64> {
        let mut chain = self
            .parent
            .as_deref()
            .map_or_else(Vec::new, ModuleScope::node_chain);
        chain.push(self.module_node);
        chain
    }
}

/// One `Assign` that counts (ADR-0171), with the module scope it ran in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveAssign {
    pub scope: Option<Rc<ModuleScope>>,
    /// `None`: the stored declaration could not be read.
    pub assignment: Option<Assignment>,
    /// The target controls a `choose` the evaluation consulted: it selected
    /// that `choose`'s branches with the stored value, not the assigned one.
    pub target_controls_choose: bool,
}

/// One activated `ParameterRefRef`/`ComObjectRefRef` id, qualified by
/// where it was found (design D14).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveRef {
    pub scope: Option<Rc<ModuleScope>>,
    pub ref_id: String,
    /// The innermost `Channel` or `ChannelIndependentBlock` this ref was
    /// activated under (ISSUE-08), or `None` if the walk reached it
    /// outside every channel element. A `Module` instantiated inside a
    /// channel passes that channel on to the refs of its `ModuleDef` tree,
    /// unless that tree opens a channel of its own.
    pub channel: Option<ChannelOwner>,
    /// ADR-0139: the most restrictive `Access` an enclosing `ParameterBlock`
    /// declares on the path that activated this ref, `Module` boundaries
    /// included, verbatim; `None` when no enclosing block restricts it
    /// (`ReadWrite` restricts nothing). A ref activated along several paths
    /// of one scope keeps the least restrictive of them: wherever it is
    /// shown writable, it is writable.
    pub block_access: Option<String>,
}

/// One activated `ParameterSeparator` (ADR-0139), in document order. Its
/// text, when it has one, is the [`ActiveLabel`] with the same `scope` and
/// `node_id`; a separator without text (a ruler) has none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveSeparator {
    pub scope: Option<Rc<ModuleScope>>,
    /// Evaluated display owner, shared across reached presentation leaves.
    pub channel: Option<Rc<ChannelOwner>>,
    /// `dynamic_node.node_id` within the tree named by `scope`.
    pub node_id: i64,
    /// As [`ActiveRef::block_access`], for the path that activated it.
    pub block_access: Option<String>,
    /// How many entries `Activation::parameter_refs` held when this
    /// separator was activated: it sits before the ref at that index, in
    /// document order.
    pub parameter_refs_before: usize,
}

/// One `Button` this walk reached (`button-literal-passive-v1`), in document
/// order. Only the visit is recorded: its action stays unrecognized and its
/// children are never descended. Bounded by the work budget like a separator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveButton {
    pub scope: Option<Rc<ModuleScope>>,
    /// Shared evaluated display owner; no button action semantics are implied.
    pub channel: Option<Rc<ChannelOwner>>,
    /// `dynamic_node.node_id` within the tree named by `scope`.
    pub node_id: i64,
    /// As [`ActiveRef::block_access`], for the path that reached it.
    pub block_access: Option<String>,
}

/// The channel element that owns an activated ref (ISSUE-08).
///
/// Structural, not heuristic: it is the nearest enclosing `Channel`/
/// `ChannelIndependentBlock` on the evaluation path. Corpus: in the three
/// corpus projects' programs every `ComObjectRefRef` sits under exactly
/// one channel element (5,630 / 5,630 / 8), so the owner is unambiguous
/// there. Its display text is the matching [`ActiveLabel`] (same `scope`
/// and `node_id`), when the element carries a non-empty `@Text`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChannelOwner {
    /// The scope the channel element was found in. Not necessarily the
    /// ref's own scope: a module that opens no channel inherits the one
    /// around its `Module` element.
    pub scope: Option<Rc<ModuleScope>>,
    /// `dynamic_node.node_id` of the channel element within `scope`'s tree.
    pub node_id: i64,
    /// `Channel` or `ChannelIndependentBlock`.
    pub kind: String,
    /// The element's `@Id`, as stored.
    pub element_id: Option<String>,
    /// `Channel/@Name`, verbatim (ADR-0052). `None` for a
    /// `ChannelIndependentBlock` and for a channel without the attribute.
    pub name: Option<String>,
    /// `Channel/@Number`, verbatim (ADR-0052).
    pub number: Option<String>,
}

/// One activated label: the `@Text` of an activated `Channel`,
/// `ParameterBlock` or `ParameterSeparator`, with every `{{Name}}`
/// placeholder resolved against the enclosing scope's argument bindings
/// (design D49).
///
/// This is the evaluator's answer to "what does this module instance
/// actually say", and it is the one place where an argument value changes
/// the evaluated result: two `Module` elements naming the same `ModuleDef`
/// produce the same refs under different scopes, but different labels.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveLabel {
    pub scope: Option<Rc<ModuleScope>>,
    /// `dynamic_node.node_id` of the labelled element, within the tree
    /// named by `scope` — the same contract `Diagnostic`'s node ids have.
    pub node_id: i64,
    /// The element kind the label came from (`Channel`, `ParameterBlock`,
    /// `ParameterSeparator`).
    pub kind: String,
    /// `@Text` as stored, placeholders and all.
    pub raw_text: String,
    /// `@Text` after substitution. Equal to `raw_text` when there was
    /// nothing to substitute — the overwhelmingly common case, since only
    /// text inside a `ModuleDef` tree can carry an argument placeholder.
    pub text: String,
}

/// One active literal `ParameterBlockRename`/`Rename` leaf that retitles the addressed
/// caption host (WP-05 cross-target renames).
///
/// `target_node_id` names the addressed block's or channel's [`ActiveLabel`] in the
/// leaf's own tree (`scope` names the module expansion chain, `None` = program scope).
/// Base and replacement stay separate so a later evaluation with another value map
/// restores the base caption by simply not reporting the rename.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveRename {
    /// `dynamic_node.node_id` of the rename leaf; its `@Id` is the translation host.
    pub node_id: i64,
    /// The leaf's element kind, `ParameterBlockRename` or `Rename`.
    pub kind: String,
    /// The leaf's own `@Id`.
    pub rename_id: String,
    /// `dynamic_node.node_id` of the addressed caption host (block or channel owner).
    pub target_node_id: i64,
    /// The addressed host's `@Id`, equal to the leaf's `@RefId`.
    pub target_id: String,
    /// The leaf's `@Text` as stored.
    pub text: String,
    /// The leaf's `@TextParameterRefId`, when it has one: the replacement text
    /// fills from this text parameter (WP-05 `rename-text-parameter-ref-v1`).
    pub text_parameter_ref: Option<String>,
    /// The module expansion chain the leaf sits in (`None` = program scope).
    /// Only set for admitted candidates; refusal diagnostics do not need it.
    pub scope: Option<Vec<ModuleScope>>,
}

/// One `Diagnostic`, qualified by where it was found (design D14).
/// `Diagnostic`'s own variants are unchanged — the scope wraps them, it
/// does not move into them, so a diagnostic's `node_id`/`choose_node`/
/// `when_node` keeps meaning "a `node_id` within the tree named by this
/// `scope`", same contract as slice 1, now with the scope actually present.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScopedDiagnostic {
    pub scope: Option<Rc<ModuleScope>>,
    pub diagnostic: Diagnostic,
}

/// The result of evaluating a program's `Dynamic` trees against a
/// `ValueMap`: which `ParameterRefRef`s and `ComObjectRefRef`s are active,
/// and every diagnostic encountered along the way. Both id lists are in
/// document order — program tree first, then each `Module`'s expansion
/// inlined at its position (design D18) — deduplicated by first occurrence
/// per scope (design D11, qualified by D18): an id legitimately reachable
/// through more than one active branch *within the same scope* appears
/// once, at its first position; the same id under two different
/// instantiating `Module`s appears once per instantiation.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Activation {
    pub parameter_refs: Vec<ActiveRef>,
    pub com_object_refs: Vec<ActiveRef>,
    /// Activated `Channel`/`ParameterBlock`/`ParameterSeparator` labels in
    /// document order (design D49), one per activated element carrying a
    /// non-empty `@Text`.
    pub labels: Vec<ActiveLabel>,
    /// Activated `ParameterSeparator`s in document order (ADR-0139). Bounded
    /// by the work budget: each costs the visit that found it.
    pub separators: Vec<ActiveSeparator>,
    /// Reached `Button`s in document order; never an activation or a label.
    pub buttons: Vec<ActiveButton>,
    /// Reached nested `ParameterBlock`s in document order;
    /// `nested-block-cell-passive-v1` presents at most a passive cell caption,
    /// never an activation or a write target.
    pub nested_blocks: Vec<ActiveButton>,
    /// The one active replacement caption per renamed block, in document order. The block's
    /// own [`ActiveLabel`] keeps the base caption; the consumer chooses which to show.
    pub renames: Vec<ActiveRename>,
    /// ADR-0171: the `Assign` elements the final pass reached in an active
    /// branch, in document order. A controller marked inactive (ADR-0168)
    /// activates nothing, so nothing below it is listed.
    pub assigned: Vec<ActiveAssign>,
    pub diagnostics: Vec<ScopedDiagnostic>,
    /// `Module/@Id`s actually entered during evaluation (after cycle, depth,
    /// expansion-budget, activation-budget, and argument-binding checks),
    /// including modules whose inner `<Dynamic>` activates zero `ParameterRef`s.
    pub(crate) entered_module_ids: HashSet<String>,
    /// Entered `Module/@Id` -> the `ModuleDef/@Id` whose tree was expanded
    /// for it. Module-scoped value admission checks that a key's local
    /// reference is declared in *this* `ModuleDef`'s tree, not merely
    /// anywhere in the program (WP-07 defect 3).
    pub(crate) entered_modules: HashMap<String, String>,
    /// Supported rename leaves reached this pass, before target resolution. Internal.
    rename_candidates: Vec<ActiveRename>,
    /// The `@RefId` (`None`: none declared) of every other rename leaf this pass reached or
    /// skipped past structurally: an intent it cannot interpret, still naming a target.
    /// Internal; drained by `resolve_renames`.
    rename_intents: Vec<(Option<String>, Option<Vec<ModuleScope>>)>,
    /// How many [`Diagnostic::RefBelowSkippedNode`]s were emitted. Counted
    /// against [`MAX_MODULE_ACTIVATIONS`] like a ref or a label (ADR-0041):
    /// a `ModuleDef` wrapping its refs in an unrecognized node multiplies
    /// them with fan-out exactly as unwrapped refs would.
    skipped_refs_reported: usize,
    /// `choose` controllers, keyed like [`Seen`], that a previous pass found
    /// referenced but not active; their `choose` activates nothing
    /// ([`evaluate`]). Internal; reset before the result is returned.
    inactive_controllers: HashSet<ScopeKey>,
    /// Every `choose` controller this pass consulted. Internal, reset.
    consulted_controllers: HashSet<ScopeKey>,
    /// Every `Assign` this pass reached in an active branch (ADR-0168).
    /// Internal, reset.
    assignments: Vec<assign::ActiveAssignment>,
    /// Internal admission state; input trees and catalogue data stay intact.
    work_units_used: usize,
    work_budget_exhausted: bool,
    activation_budget_diagnosed: bool,
}

/// The dedup key design D18 specifies, qualified for nested expansion
/// (task 11): the *full* `module_node` chain (`ModuleScope::node_chain`,
/// not `module_node` alone — see that field's own doc comment for why a
/// single node id is not unique across different nesting chains), paired
/// with the raw `ref_id`. `module_id` plays no part in identity, same as
/// before.
type ScopeKey = (Vec<i64>, String);

/// Each activated ref's [`ScopeKey`] and its index in the list it went into,
/// so a repeated activation can loosen its `block_access` (ADR-0139).
type Seen = HashMap<ScopeKey, usize>;

/// What the path from the root to a node passes down (ISSUE-08, ADR-0139).
#[derive(Debug, Clone, Copy, Default)]
struct PathContext<'a> {
    /// The innermost channel element ([`ActiveRef::channel`]).
    channel: Option<&'a Rc<ChannelOwner>>,
    /// The most restrictive block `Access` so far ([`ActiveRef::block_access`]).
    block_access: Option<&'a Rc<str>>,
    /// The nearest enclosing caption host a rename may name: a
    /// `ParameterBlock`, or a channel owner (`Channel`/`ChannelIndependentBlock`)
    /// when no block sits between (WP-05 cross-target renames).
    block: Option<i64>,
}

/// `None` for an `Access` that restricts nothing (`ReadWrite`), otherwise its
/// rank: `None` hides (0); `Read` and any token this build does not know
/// forbid writing (1), as ADR-0080 treats an unknown parameter `Access`.
fn restriction_rank(access: &str) -> Option<u8> {
    match access {
        "ReadWrite" => None,
        "None" => Some(0),
        _ => Some(1),
    }
}

/// The more restrictive of the path's `outer` access and a block's
/// `declared` one; on a tie the outer one, which was declared first.
fn tighter(outer: Option<&Rc<str>>, declared: Option<&Rc<str>>) -> Option<Rc<str>> {
    let declared = declared.filter(|d| restriction_rank(d).is_some());
    match (outer, declared) {
        (Some(outer), Some(declared)) if restriction_rank(declared) < restriction_rank(outer) => {
            Some(declared.clone())
        }
        (Some(outer), _) => Some(outer.clone()),
        (None, declared) => declared.cloned(),
    }
}

/// Merges a repeated activation's path into a ref's `block_access`: an
/// unrestricted path wins, otherwise the less restrictive one; on a tie the
/// first one.
fn looser(first: Option<String>, again: Option<&Rc<str>>) -> Option<String> {
    let (first, again) = (first?, again?);
    if restriction_rank(again) > restriction_rank(&first) {
        Some(again.to_string())
    } else {
        Some(first)
    }
}

fn scope_key_chain(scope: Option<&Rc<ModuleScope>>) -> Vec<i64> {
    scope.map(|s| s.node_chain()).unwrap_or_default()
}

impl Activation {
    /// Admit before repeated work. The one refusal marker uses a reserved
    /// diagnostic slot, bypassing `diagnose` to avoid recursive admission.
    fn admit_work(&mut self, scope: Option<&Rc<ModuleScope>>, node_id: i64, units: usize) -> bool {
        if self.work_budget_exhausted {
            return false;
        }
        if units <= MAX_EVALUATION_WORK.saturating_sub(self.work_units_used) {
            self.work_units_used += units;
            return true;
        }
        self.work_budget_exhausted = true;
        self.diagnostics.push(ScopedDiagnostic {
            scope: scope.cloned(),
            diagnostic: Diagnostic::EvaluationWorkBudgetExhausted {
                node_id,
                budget: MAX_EVALUATION_WORK,
            },
        });
        false
    }

    /// Combined `parameter_refs.len() + com_object_refs.len()`, checked
    /// against [`MAX_MODULE_ACTIVATIONS`] by `activate_parameter_ref`/
    /// `activate_com_object_ref` before pushing (fix round 2, blocking
    /// finding 1's residual).
    /// Task 12 (design D51) folds `labels` in: a label is produced per
    /// activated element per expansion, so it multiplies with fan-out
    /// exactly the way a ref does, and a budget that counted refs but not
    /// labels would be a budget with a hole in it the width of a
    /// `ModuleDef` whose tree is all `Channel`s.
    fn activations_recorded(&self) -> usize {
        self.parameter_refs.len()
            + self.com_object_refs.len()
            + self.labels.len()
            + self.rename_candidates.len()
            + self.skipped_refs_reported
    }

    /// Constant-time marker state: scanning a large warning prefix on every
    /// refused ref would create another repeated-work amplification path.
    fn activation_budget_already_diagnosed(&self) -> bool {
        self.activation_budget_diagnosed
    }

    /// Whether the activation budget is spent, and — on the first call
    /// that finds it spent — the place its one diagnostic is recorded.
    /// `true` means the caller must stop: stop activating, and stop
    /// expanding.
    ///
    /// Fix round 3 (scoped re-review of round 2) moved this ahead of
    /// everything that allocates. Round 2 checked the budget *after*
    /// `seen.insert(key)`, and `walk`'s `Module` arm did not consult it
    /// at all, so a run that had spent its activation budget went right
    /// on expanding — up to the far larger [`MAX_MODULE_EXPANSIONS`] —
    /// and every ref it met still built and inserted a `ScopeKey`
    /// (`(Vec<i64>, String)`, two heap allocations) into a `seen` set no
    /// budget bounded. The refs stopped being recorded; the work did
    /// not. That is the same defect round 2 was dispatched to fix,
    /// relocated from `ActiveRef` cloning into `seen`-set growth.
    fn activation_budget_spent(
        &mut self,
        scope: Option<&Rc<ModuleScope>>,
        node_id: i64,
        ref_id: Option<&str>,
    ) -> bool {
        if self.activations_recorded() < MAX_MODULE_ACTIVATIONS {
            return false;
        }
        if !self.activation_budget_already_diagnosed() {
            self.activation_budget_diagnosed = true;
            self.diagnose(
                scope,
                Diagnostic::ModuleExpansionBudgetExhausted {
                    node_id,
                    ref_id: ref_id.map(str::to_string),
                    budget: MAX_MODULE_ACTIVATIONS,
                },
            );
        }
        true
    }

    fn activate_parameter_ref(
        &mut self,
        seen: &mut Seen,
        scope: Option<&Rc<ModuleScope>>,
        path: PathContext<'_>,
        node_id: i64,
        id: String,
    ) {
        if self.activation_budget_spent(scope, node_id, Some(&id)) {
            return;
        }
        let key = (scope_key_chain(scope), id.clone());
        if let Some(&index) = seen.get(&key) {
            let first = &mut self.parameter_refs[index];
            first.block_access = looser(first.block_access.take(), path.block_access);
            return;
        }
        seen.insert(key, self.parameter_refs.len());
        self.parameter_refs.push(ActiveRef {
            scope: scope.cloned(),
            ref_id: id,
            // Preserve the existing owned ActiveRef API; passive leaves share the path owner.
            channel: path.channel.map(|owner| owner.as_ref().clone()),
            block_access: path.block_access.map(|access| access.to_string()),
        });
    }

    fn activate_com_object_ref(
        &mut self,
        seen: &mut Seen,
        scope: Option<&Rc<ModuleScope>>,
        path: PathContext<'_>,
        node_id: i64,
        id: String,
    ) {
        if self.activation_budget_spent(scope, node_id, Some(&id)) {
            return;
        }
        let key = (scope_key_chain(scope), id.clone());
        if let Some(&index) = seen.get(&key) {
            let first = &mut self.com_object_refs[index];
            first.block_access = looser(first.block_access.take(), path.block_access);
            return;
        }
        seen.insert(key, self.com_object_refs.len());
        self.com_object_refs.push(ActiveRef {
            scope: scope.cloned(),
            ref_id: id,
            // Preserve the existing owned ActiveRef API; passive leaves share the path owner.
            channel: path.channel.map(|owner| owner.as_ref().clone()),
            block_access: path.block_access.map(|access| access.to_string()),
        });
    }

    fn diagnose(&mut self, scope: Option<&Rc<ModuleScope>>, diagnostic: Diagnostic) {
        if !self.admit_work(scope, diagnostic.node_id(), 1) {
            return;
        }
        self.diagnostics.push(ScopedDiagnostic {
            scope: scope.cloned(),
            diagnostic,
        });
    }
}

/// Evaluates `trees` against `values`: a pure function, single-pass,
/// depth-first, document order (design D6, extended by D12-D19 to a tree
/// set). No database, no I/O, no logging — every diagnostic is returned in
/// `Activation::diagnostics`. The walk starts at the program's own tree
/// (`module_def_id = ""`, unscoped); a `Module` node found there is
/// expanded into `trees`' matching `ModuleDef` tree, scoped to that
/// `Module` (design D19). Also bounded by [`MAX_MODULE_ACTIVATIONS`]
/// (fix round 2), the budget on total recorded refs complementing
/// [`MAX_MODULE_EXPANSIONS`]'s budget on total `Module` expansions.
/// ADR-0062's [`MAX_EVALUATION_WORK`] also admits repeated work producing
/// no activations. Refusal preserves an explicitly incomplete result prefix.
///
/// `[V]` A `choose` whose controlling `ParameterRef` is placed in the tree
/// (some `ParameterRefRef` names it) but is not active in that scope
/// activates nothing. ETS 6.4 download images, captured against KNXBench's
/// own simulator, wrote the value of the active controller's branch and
/// ignored the branch an inactive controller's stored value selected, also
/// where that branch would have written a larger value
/// (docs/research/2026-11-07-ldctrlwriteprop-and-byte-order.md, ADR-0160). Hence
/// passes: each one marks the controllers the previous pass left inactive,
/// until none is added. Skipping only removes activations, so the set only
/// grows and the passes end; they share one [`MAX_EVALUATION_WORK`]. A
/// controller named only inside its own `choose` is read as before, and a
/// pass with a diagnostic that may hide refs marks nothing.
///
/// ADR-0168 refines this: an unnamed controller competing with a placed one
/// for the same reference counts as placed
/// ([`unnamed_alternative_controllers`]); and a controller that an active
/// `Assign` sets is not marked, its `choose` is read with the stored value
/// when the assignment yields it, else reported
/// ([`Diagnostic::AssignedControllerDiffers`]).
pub fn evaluate(trees: &ProgramTrees, values: &ValueMap) -> Activation {
    let mut placed = placed_parameter_refs(trees);
    let alternatives = unnamed_alternative_controllers(trees, &placed)
        .into_iter()
        .filter(|controller| holds_its_default(trees, values, controller))
        .collect::<Vec<_>>();
    placed.extend(alternatives);
    let mut inactive_controllers = HashSet::new();
    let mut work_units_used = 0;
    loop {
        let mut activation = evaluate_pass(trees, values, inactive_controllers, work_units_used);
        let active: HashSet<ScopeKey> = activation
            .parameter_refs
            .iter()
            .map(|r| (scope_key_chain(r.scope.as_ref()), r.ref_id.clone()))
            .collect();
        let consulted = std::mem::take(&mut activation.consulted_controllers);
        let assignments = std::mem::take(&mut activation.assignments);
        let mut candidates: Vec<ScopeKey> = consulted
            .iter()
            .filter(|&key| placed.contains(key.1.as_str()) && !active.contains(key))
            .cloned()
            .collect();
        candidates.sort();
        // Inactivity is known only from a pass that walked everything with
        // known values (`Diagnostic::may_hide_refs`).
        let mut complete = !activation
            .diagnostics
            .iter()
            .any(|d| d.diagnostic.may_hide_refs());
        let mut newly = Vec::new();
        if complete && !activation.work_budget_exhausted && !candidates.is_empty() {
            // ADR-0168: an active `Assign` sets the controller, so it is not
            // inactive; agreeing values keep its `choose`, differing refuse.
            let settled = assign::settle(&candidates, &assignments, values);
            newly = settled.unassigned;
            let mut differing = settled.differing;
            differing.extend(assign::unreadable(&settled.effective));
            if !differing.is_empty() {
                for (scope, diagnostic) in differing {
                    activation.diagnose(scope.as_ref(), diagnostic);
                }
                complete = false;
            }
        }
        if activation.work_budget_exhausted || !complete || newly.is_empty() {
            // Admission state is local to this call, not part of result
            // equality. Completeness remains explicit in the retained
            // budget diagnostics.
            // Renames settle on this pass's own work budget, before its state is reset.
            resolve_renames(&trees.program, &mut activation);
            activation.assigned = assignments
                .into_iter()
                .map(|active| ActiveAssign {
                    target_controls_choose: active.assignment.as_ref().is_some_and(|a| {
                        let key = (scope_key_chain(active.scope.as_ref()), a.target.clone());
                        consulted.contains(&key)
                    }),
                    scope: active.scope,
                    assignment: active.assignment,
                })
                .collect();
            activation.inactive_controllers = HashSet::new();
            activation.work_units_used = 0;
            activation.work_budget_exhausted = false;
            activation.activation_budget_diagnosed = false;
            return activation;
        }
        work_units_used = activation.work_units_used;
        inactive_controllers = std::mem::take(&mut activation.inactive_controllers);
        inactive_controllers.extend(newly);
    }
}

/// Every `ParameterRefRef/@RefId` in the program's tree or a `ModuleDef`'s
/// that lies outside every `choose` it controls itself: a controller shown
/// only in its own branches has no visibility of its own to lose.
fn placed_parameter_refs(trees: &ProgramTrees) -> HashSet<&str> {
    let mut placed = HashSet::new();
    for tree in std::iter::once(&trees.program).chain(trees.modules.values()) {
        // Iterative, so a hostile nesting depth cannot exhaust the stack.
        let mut pending: Vec<(i64, Vec<&str>)> = tree
            .children_of(None)
            .iter()
            .map(|&id| (id, Vec::new()))
            .collect();
        while let Some((id, mut controllers)) = pending.pop() {
            let Some(node) = tree.node(id) else {
                continue;
            };
            match (node.kind.as_str(), node.ref_id.as_deref()) {
                ("ParameterRefRef", Some(r)) if !controllers.contains(&r) => {
                    placed.insert(r);
                }
                ("choose", Some(r)) => controllers.push(r),
                _ => {}
            }
            for &child in tree.children_of(Some(id)) {
                pending.push((child, controllers.clone()));
            }
        }
    }
    placed
}

/// The controllers of every `choose` enclosing `node_id` in `tree`, keyed
/// like [`Seen`]. Bounded by the tree's size, so a malformed parent chain
/// cannot loop.
fn enclosing_controllers(
    tree: &DynamicTree,
    node_id: i64,
    scope: Option<&Rc<ModuleScope>>,
) -> Vec<ScopeKey> {
    let chain = scope_key_chain(scope);
    let mut out = Vec::new();
    let mut current = tree.node(node_id).and_then(|node| node.parent_id);
    for _ in 0..tree.nodes.len() {
        let Some(node) = current.and_then(|id| tree.node(id)) else {
            break;
        };
        if node.kind == "choose" {
            if let Some(controller) = &node.ref_id {
                out.push((chain.clone(), controller.clone()));
            }
        }
        current = node.parent_id;
    }
    out
}

/// Whether the unscoped value of `controller` is its product default. A
/// value something else set (a stored edit, an `Assign` ETS ran) may select
/// what ETS shows, so such a controller is read as before (ADR-0168), and
/// an illegal value keeps being reported.
fn holds_its_default(trees: &ProgramTrees, values: &ValueMap, controller: &str) -> bool {
    match (values.get(None, controller), trees.defaults.get(controller)) {
        (Some(value), Some(default)) => assign::same_value(value, default),
        _ => false,
    }
}

/// ADR-0168: alternatives of a placed controller that nothing names. A
/// controller no `ParameterRefRef` names anywhere, whose every `choose`
/// selects by value (`Comparable`, no `default` branch), counts as placed
/// when its branches activate a `ParameterRefRef` that a branch of a placed
/// controller's `choose` also activates: it competes with a shown one for
/// the same reference, as push-button programs' virtual LED-status
/// controllers do, and only while it holds its default
/// ([`holds_its_default`]). Any other unnamed controller stays read as
/// before.
fn unnamed_alternative_controllers<'a>(
    trees: &'a ProgramTrees,
    placed: &HashSet<&'a str>,
) -> HashSet<&'a str> {
    let mut named = HashSet::new();
    let mut selective: HashMap<&str, bool> = HashMap::new();
    let mut branch_refs: HashMap<&str, HashSet<&str>> = HashMap::new();
    let program = std::iter::once((true, &trees.program));
    for (unscoped, tree) in program.chain(trees.modules.values().map(|tree| (false, tree))) {
        for node in tree.nodes.values() {
            match (node.kind.as_str(), node.ref_id.as_deref()) {
                ("ParameterRefRef", Some(r)) => {
                    named.insert(r);
                }
                ("choose", Some(r)) => {
                    let whens = tree.children_of(Some(node.node_id));
                    // Only the program's own tree: [`holds_its_default`]
                    // reads unscoped values.
                    let by_value = unscoped
                        && matches!(node.control_kind, Some(ControlKind::Comparable))
                        && !whens
                            .iter()
                            .any(|&child| tree.node(child).is_some_and(|when| when.is_default));
                    *selective.entry(r).or_insert(true) &= by_value;
                    let refs = branch_refs.entry(r).or_default();
                    for &when in whens {
                        refs.extend(tree.children_of(Some(when)).iter().filter_map(|&child| {
                            tree.node(child)
                                .filter(|leaf| leaf.kind == "ParameterRefRef")
                                .and_then(|leaf| leaf.ref_id.as_deref())
                        }));
                    }
                }
                _ => {}
            }
        }
    }
    let shown: HashSet<&str> = branch_refs
        .iter()
        .filter(|(controller, _)| placed.contains(*controller))
        .flat_map(|(_, refs)| refs.iter().copied())
        .collect();
    selective
        .into_iter()
        .filter(|(r, by_value)| *by_value && !named.contains(r))
        .filter(|(r, _)| {
            branch_refs
                .get(r)
                .is_some_and(|refs| !refs.is_disjoint(&shown))
        })
        .map(|(r, _)| r)
        .collect()
}

/// One single-pass, depth-first walk in document order (design D6).
fn evaluate_pass(
    trees: &ProgramTrees,
    values: &ValueMap,
    inactive_controllers: HashSet<ScopeKey>,
    work_units_used: usize,
) -> Activation {
    let mut activation = Activation {
        inactive_controllers,
        work_units_used,
        ..Activation::default()
    };
    let mut seen_params = Seen::new();
    let mut seen_coms = Seen::new();
    let mut expansions_used = 0usize;
    for &root in trees.program.roots() {
        if activation.work_budget_exhausted {
            break;
        }
        walk(
            trees,
            &trees.program,
            root,
            values,
            &mut activation,
            &mut seen_params,
            &mut seen_coms,
            &mut expansions_used,
            None,
            PathContext::default(),
        );
    }
    activation
}

/// Kinds recognized as transparent containers (design D10): they carry no
/// activation meaning of their own, so evaluation simply descends into
/// every child in document order.
fn is_transparent_container(kind: &str) -> bool {
    matches!(
        kind,
        "Dynamic" | "ChannelIndependentBlock" | "Channel" | "ParameterBlock" | "when"
    )
}

/// The transparent containers that own what is activated below them
/// (ISSUE-08, [`ChannelOwner`]).
fn is_channel(kind: &str) -> bool {
    matches!(kind, "Channel" | "ChannelIndependentBlock")
}

/// ADR-0041: a `ParameterBlock`'s table layout. Corpus (304 distinct
/// programs): `Rows` and `Columns` 4,267 each, always directly under a
/// `ParameterBlock` carrying `@Layout`, holding only `Row`/`Column`, never
/// a reference. Recognized presentation — no diagnostic, no activation.
fn is_layout_container(kind: &str) -> bool {
    matches!(kind, "Rows" | "Columns")
}

/// The element kinds [`Diagnostic::RefBelowSkippedNode`] names.
fn is_reference(kind: &str) -> bool {
    matches!(kind, "ParameterRefRef" | "ComObjectRefRef" | "Module")
}

/// Names references strictly below `skipped`, depth-first in document
/// order, against `skipped` itself (ADR-0041). Nothing is evaluated, so a
/// `choose` contributes all of its branches and nested unrecognized kinds
/// are not separately reported; a `Module`'s children are argument
/// bindings (D19) and are not descended. Iterative, so a hostile nesting
/// depth cannot exhaust the stack. Each report counts against
/// [`MAX_MODULE_ACTIVATIONS`]; once that budget is spent the walk stops
/// here and the budget's own diagnostic says output was truncated.
fn report_refs_below(
    tree: &DynamicTree,
    skipped: i64,
    activation: &mut Activation,
    scope: Option<&Rc<ModuleScope>>,
) {
    if activation.work_budget_exhausted {
        return;
    }
    let mut pending: Vec<i64> = tree
        .children_of(Some(skipped))
        .iter()
        .rev()
        .copied()
        .collect();
    while let Some(id) = pending.pop() {
        if !activation.admit_work(scope, id, 1) {
            return;
        }
        let Some(node) = tree.node(id) else {
            continue;
        };
        // A rename nobody walked still names its target (`resolve_renames`).
        if is_rename(&node.kind) && !note_rename_intent(activation, scope, node) {
            return;
        }
        if is_reference(&node.kind) {
            if activation.activation_budget_spent(scope, id, node.ref_id.as_deref()) {
                return;
            }
            activation.skipped_refs_reported += 1;
            activation.diagnose(
                scope,
                Diagnostic::RefBelowSkippedNode {
                    skipped_node: skipped,
                    ref_node: id,
                    kind: node.kind.clone(),
                    ref_id: node.ref_id.clone(),
                },
            );
            if node.kind == "Module" {
                continue;
            }
        }
        pending.extend(tree.children_of(Some(id)).iter().rev().copied());
    }
}

/// `tree` is the `Dynamic` tree currently being walked — the program's own
/// tree while `scope` is `None`, or the `ModuleDef` tree named by the
/// innermost `Module` in `scope`'s chain once one has been expanded.
/// `trees` is consulted at *every* `Module` node, nesting included (D44
/// supersedes D15's one-level policy), to resolve its `@RefId` against the
/// program's other stored scopes. `expansions_used` is the running count of
/// `Module` expansions performed by this whole `evaluate` call, checked
/// against [`MAX_MODULE_EXPANSIONS`] before each one — see that constant's
/// own doc comment for why the per-chain depth bound alone cannot do this
/// job.
#[allow(clippy::too_many_arguments)]
fn walk(
    trees: &ProgramTrees,
    tree: &DynamicTree,
    node_id: i64,
    values: &ValueMap,
    activation: &mut Activation,
    seen_params: &mut Seen,
    seen_coms: &mut Seen,
    expansions_used: &mut usize,
    scope: Option<&Rc<ModuleScope>>,
    path: PathContext<'_>,
) {
    if !activation.admit_work(scope, node_id, 1) {
        return;
    }
    let Some(node) = tree.node(node_id) else {
        return;
    };
    if is_transparent_container(&node.kind) {
        // nested-block-cell-passive-v1: a block inside another block is a
        // placement candidate for the parent grid; recorded like a Button.
        if node.kind == "ParameterBlock" && path.block.is_some() {
            activation.nested_blocks.push(ActiveButton {
                scope: scope.cloned(),
                channel: path.channel.cloned(),
                node_id,
                block_access: path.block_access.map(|access| access.to_string()),
            });
        }
        let _ = record_label(activation, scope, node);
        if activation.work_budget_exhausted {
            return;
        }
        // ISSUE-08: a channel element becomes the owner of everything
        // activated below it; any other container passes the current one on.
        // One immutable owner allocation per channel visit, not per passive leaf.
        let opened = is_channel(&node.kind).then(|| {
            Rc::new(ChannelOwner {
                scope: scope.cloned(),
                node_id,
                kind: node.kind.clone(),
                element_id: node.element_id.clone(),
                name: node.name.clone(),
                number: node.number.clone(),
            })
        });
        // ADR-0139: a block's `Access` binds everything below it.
        let narrowed = (node.kind == "ParameterBlock")
            .then(|| tighter(path.block_access, tree.access.get(&node_id)))
            .flatten();
        let path = PathContext {
            channel: opened.as_ref().or(path.channel),
            block_access: narrowed.as_ref().or(path.block_access),
            // inline-section-flatten-v1: an `Inline` block renders inside its
            // parent page, so it does not become the group owner below it.
            // WP-05 cross-target: a channel owner is a caption host too, so it
            // is the nearest host when no (non-inline) block sits between.
            block: if (node.kind == "ParameterBlock" && !node.inline) || is_channel(&node.kind) {
                Some(node_id)
            } else {
                path.block
            },
        };
        for &child in tree.children_of(Some(node_id)) {
            if activation.work_budget_exhausted {
                break;
            }
            walk(
                trees,
                tree,
                child,
                values,
                activation,
                seen_params,
                seen_coms,
                expansions_used,
                scope,
                path,
            );
        }
        return;
    }
    // A supported rename is a candidate, not a label: the walk stays in document order
    // and `resolve_renames` settles the target once the pass has seen every branch.
    if is_rename(&node.kind) && collect_rename(tree, node, activation, scope) {
        return;
    }
    match node.kind.as_str() {
        "choose" => evaluate_choose(
            trees,
            tree,
            node,
            values,
            activation,
            seen_params,
            seen_coms,
            expansions_used,
            scope,
            path,
        ),
        "ParameterRefRef" => {
            if let Some(id) = &node.ref_id {
                activation.activate_parameter_ref(seen_params, scope, path, node_id, id.clone());
            }
            report_refs_below(tree, node_id, activation, scope);
        }
        "ComObjectRefRef" => {
            if let Some(id) = &node.ref_id {
                activation.activate_com_object_ref(seen_coms, scope, path, node_id, id.clone());
            }
            report_refs_below(tree, node_id, activation, scope);
        }
        // Recognized and deliberately inert (design D10): presentation
        // (`ParameterSeparator`) and assignment (`Assign`) constructs whose
        // semantics this slice does not model. Neither activates anything
        // nor is expected to have children in the corpus, so there is
        // nothing to descend into.
        // `ParameterSeparator` is still inert as an activation, but it
        // carries `@Text` and therefore a label (design D49). `Assign`
        // does not and stays entirely inert.
        // ADR-0041: none of these is expected to have children (none does
        // in the corpus), and none is descended; should one ever hold a
        // reference, it is named rather than lost.
        // ADR-0139: and it is listed where it was activated, ruler or not.
        "ParameterSeparator" => {
            if record_label(activation, scope, node) {
                activation.separators.push(ActiveSeparator {
                    scope: scope.cloned(),
                    channel: path.channel.cloned(),
                    node_id,
                    block_access: path.block_access.map(|access| access.to_string()),
                    parameter_refs_before: activation.parameter_refs.len(),
                });
            }
            report_refs_below(tree, node_id, activation, scope);
        }
        "Assign" => {
            if let Some(assignment) = tree.assignments.get(&node_id) {
                activation.assignments.push(assign::ActiveAssignment {
                    node_id,
                    scope: scope.cloned(),
                    assignment: assignment.clone(),
                    enclosing: enclosing_controllers(tree, node_id, scope),
                });
            }
            report_refs_below(tree, node_id, activation, scope);
        }
        kind if is_layout_container(kind) => report_refs_below(tree, node_id, activation, scope),
        // Design D19: `Module` is dispatched here like any other node kind,
        // no special container handling. Its own children (`NumericArg`/
        // `TextArg`) are argument bindings, not activations, and are never
        // descended into, in either branch below.
        // Nested-expansion addendum (task 11, superseding D15): a
        // `Module` is handled the same way whether `scope` is `None`
        // (found in the program's own tree) or `Some` (found inside an
        // already-expanded `ModuleDef`'s tree) — the only difference is
        // what `scope` is when a diagnostic or a new nested `ModuleScope`
        // is built.
        "Module" => {
            let hit = node
                .ref_id
                .as_deref()
                .and_then(|rid| trees.module(rid).map(|t| (rid.to_string(), t)));
            match hit {
                Some((module_def_id, module_tree)) => {
                    // Cycle check first, and strictly before the depth
                    // check: a self-referential chain is caught at its
                    // first repeat, with a diagnostic naming the actual
                    // cause, rather than being left to run up against
                    // MAX_MODULE_NESTING_DEPTH and get the less specific
                    // "too deep" diagnostic instead.
                    if scope.is_some_and(|s| s.chain_contains(&module_def_id)) {
                        activation.diagnose(
                            scope,
                            Diagnostic::ModuleCycleDetected {
                                node_id,
                                ref_id: node.ref_id.clone(),
                            },
                        );
                        return;
                    }
                    let depth = scope.map_or(0, |s| s.depth()) + 1;
                    if depth > MAX_MODULE_NESTING_DEPTH {
                        activation.diagnose(
                            scope,
                            Diagnostic::ModuleNestingTooDeep {
                                node_id,
                                ref_id: node.ref_id.clone(),
                                depth,
                            },
                        );
                        return;
                    }
                    // Blocking finding 1 (goal-completion task 11, fix
                    // round 1): the depth bound above refuses one chain
                    // going too deep; it does not refuse many chains each
                    // staying shallow. This is the total-work backstop —
                    // checked last, after the more specific cycle/depth
                    // diagnoses, so a cycle or a too-deep chain still gets
                    // its own precise diagnostic first.
                    if *expansions_used >= MAX_MODULE_EXPANSIONS {
                        activation.diagnose(
                            scope,
                            Diagnostic::ModuleExpansionBudgetExhausted {
                                node_id,
                                ref_id: node.ref_id.clone(),
                                budget: MAX_MODULE_EXPANSIONS,
                            },
                        );
                        return;
                    }
                    // Fix round 3: the other budget stops the walk here
                    // too. Expanding a `ModuleDef` whose every activation
                    // will be refused is pure cost — the subtree still
                    // gets walked, its conditions still get evaluated,
                    // and its refs still reach `activate_*`. Nothing
                    // downstream can record a result, so there is nothing
                    // to gain by descending.
                    if activation.activation_budget_spent(scope, node_id, node.ref_id.as_deref()) {
                        return;
                    }
                    *expansions_used += 1;
                    // Design D37: a nameless instantiation can never be
                    // matched to a project-side `ModuleInstance`, so it
                    // is worth saying out loud even when — as here —
                    // nothing downstream has asked for its value yet.
                    // Emitted once per instantiation, unconditionally,
                    // before descending; `scope` is the enclosing scope
                    // this `Module` element itself was found in, not the
                    // (nameless) scope it would create.
                    if node.element_id.is_none() {
                        activation.diagnose(scope, Diagnostic::ModuleWithoutId { node_id });
                    }
                    let Some(arguments) =
                        bind_arguments(trees, tree, node_id, &module_def_id, activation, scope)
                    else {
                        return;
                    };
                    let new_scope = Rc::new(ModuleScope {
                        module_node: node_id,
                        module_id: node.element_id.clone(),
                        module_def_id,
                        arguments,
                        parent: scope.cloned(),
                    });
                    if let Some(id) = &node.element_id {
                        activation.entered_module_ids.insert(id.clone());
                        activation
                            .entered_modules
                            .insert(id.clone(), new_scope.module_def_id.clone());
                    }
                    for &root in module_tree.roots() {
                        if activation.work_budget_exhausted {
                            break;
                        }
                        walk(
                            trees,
                            module_tree,
                            root,
                            values,
                            activation,
                            seen_params,
                            seen_coms,
                            expansions_used,
                            Some(&new_scope),
                            path,
                        );
                    }
                }
                None => activation.diagnose(
                    scope,
                    Diagnostic::ModuleDefNotFound {
                        node_id,
                        ref_id: node.ref_id.clone(),
                    },
                ),
            }
        }
        other => {
            // button-literal-passive-v1: the reached leaf is recorded for
            // presentation; its action stays unrecognized and undescended.
            if other == "Button" {
                activation.buttons.push(ActiveButton {
                    scope: scope.cloned(),
                    channel: path.channel.cloned(),
                    node_id,
                    block_access: path.block_access.map(|access| access.to_string()),
                });
                // WP-05g: the reached Button also gets a label entry so the
                // requested-language `Text` overlay can key on its node.
                // The label's own text is presentation-bound later from the
                // source; here only the overlay key matters, so keep the raw
                // text as-is and skip argument substitution (a Button's text
                // is not a channel caption).
                if let Some(raw) = node.text.clone() {
                    activation.labels.push(ActiveLabel {
                        scope: scope.cloned(),
                        node_id,
                        kind: node.kind.clone(),
                        raw_text: raw.clone(),
                        text: raw,
                    });
                }
            }
            activation.diagnose(
                scope,
                Diagnostic::UnrecognizedNode {
                    node_id,
                    kind: other.to_string(),
                },
            );
            report_refs_below(tree, node_id, activation, scope);
        }
    }
}

/// Reads one `Module` element's argument bindings into the resolved
/// `(name, value)` pairs its scope will carry (design D48).
///
/// Design D19 said a `Module`'s own children are not descended into, being
/// argument bindings rather than activations. That still holds — this is
/// not a `walk` call and nothing here activates anything. What changes in
/// task 12 is that the bindings are now *read* on the way past instead of
/// being left where they lay.
///
/// Every binding that cannot be resolved produces a diagnostic rather than
/// silence, and the diagnostics carry the *binding element's* `node_id`,
/// which lives in `tree` — the enclosing tree the `Module` was found in —
/// so they are reported against the enclosing `scope`, not the scope about
/// to be created.
fn bind_arguments(
    trees: &ProgramTrees,
    tree: &DynamicTree,
    module_node_id: i64,
    module_def_id: &str,
    activation: &mut Activation,
    scope: Option<&Rc<ModuleScope>>,
) -> Option<Vec<BoundArgument>> {
    if activation.work_budget_exhausted {
        return None;
    }
    let mut bound = Vec::new();
    for &child_id in tree.children_of(Some(module_node_id)) {
        if !activation.admit_work(scope, child_id, 1) {
            return None;
        }
        let Some(child) = tree.node(child_id) else {
            continue;
        };
        match child.kind.as_str() {
            "NumericArg" | "TextArg" => {}
            // Not a binding spelling this build knows. The published
            // `ModuleDefArgType_t` has a third facet with no attested
            // element spelling at all, so anything else found here is
            // reported and left alone rather than guessed at.
            other => {
                activation.diagnose(
                    scope,
                    Diagnostic::UnsupportedModuleArgumentKind {
                        node_id: child_id,
                        kind: other.to_string(),
                    },
                );
                if activation.work_budget_exhausted {
                    return None;
                }
                continue;
            }
        }
        let declaration = child.ref_id.as_deref().and_then(|r| trees.argument(r));
        let resolved = match (declaration, child.value.as_deref()) {
            // A declaration belonging to a different `ModuleDef` than the
            // one being instantiated is not a binding this build claims to
            // understand: nothing in the corpus does it, so it is reported
            // rather than honoured.
            (Some(decl), Some(value)) if decl.module_def_id == module_def_id => {
                match (decl.kind(), decl.name.as_deref()) {
                    (ArgumentKind::Unsupported, _) => {
                        activation.diagnose(
                            scope,
                            Diagnostic::UnsupportedModuleArgumentKind {
                                node_id: child_id,
                                kind: decl.arg_type.clone().unwrap_or_default(),
                            },
                        );
                        None
                    }
                    (_, Some(name)) => {
                        // Admit scalar content before allocating owned bindings.
                        // A large value is not cheap merely because it is one arg.
                        let copied_bytes = name.len().saturating_add(value.len());
                        if !activation.admit_work(scope, child_id, copied_bytes) {
                            return None;
                        }
                        Some(BoundArgument {
                            id: decl.id.clone(),
                            name: name.to_string(),
                            value: value.to_string(),
                        })
                    }
                    // Declared, typed, and nameless: there is no token a
                    // placeholder could spell, so the value can never be
                    // reached.
                    (_, None) => {
                        activation.diagnose(
                            scope,
                            Diagnostic::ModuleArgumentNotBound {
                                node_id: child_id,
                                ref_id: child.ref_id.clone(),
                            },
                        );
                        None
                    }
                }
            }
            _ => {
                activation.diagnose(
                    scope,
                    Diagnostic::ModuleArgumentNotBound {
                        node_id: child_id,
                        ref_id: child.ref_id.clone(),
                    },
                );
                None
            }
        };
        if activation.work_budget_exhausted {
            return None;
        }
        if let Some(binding) = resolved {
            bound.push(binding);
        }
    }
    Some(bound)
}

fn is_rename(kind: &str) -> bool {
    matches!(kind, "ParameterBlockRename" | "Rename")
}

/// Records `node` as a rename candidate when it is the one shape the contract admits:
/// a childless, fully modelled leaf with its own unique `@Id`, a plain `@Text`, and a
/// `@RefId` naming a uniquely declared caption host (`ParameterBlock`, `Channel` or
/// `ChannelIndependentBlock`) of the same tree — the enclosing one or any other one
/// (WP-05 cross-target renames). Any other shape is noted as an intent on its `@RefId`
/// and returns `false`, keeping today's `UnrecognizedNode` report. Scanning and every
/// retained copy are admitted first; `true` without a candidate means the shared work
/// budget refused and the walk stops here.
fn collect_rename(
    tree: &DynamicTree,
    node: &DynamicNode,
    activation: &mut Activation,
    scope: Option<&Rc<ModuleScope>>,
) -> bool {
    let text = node.text.as_deref().unwrap_or_default();
    // The placeholder scan reads the whole text before anything is decided.
    if !activation.admit_work(scope, node.node_id, text.len()) {
        return true;
    }
    // The target is the `@RefId`-addressed caption host *in this tree* (program or module
    // expansion): a leaf names the unique block/channel it addresses, enclosing or not.
    // A `@RefId` that names nothing in this tree — including a host of another tree, e.g.
    // a module-scope leaf naming a program-tree block — stays a cross-scope refusal.
    let target = node
        .ref_id
        .as_deref()
        .and_then(|id| tree.node_id_of_element(id));
    let rename_id = node.element_id.as_deref();
    let ref_names_parameter = node.text_parameter_ref.is_some();
    let admitted = !text.is_empty()
        && (!text.contains(PLACEHOLDER_OPEN) || ref_names_parameter)
        && node.ref_id.is_some()
        // Same-tree addressing: `host_ids` holds only this tree's caption hosts
        // (`ParameterBlock`, `Channel`, `ChannelIndependentBlock`, and since
        // WP-05k `ParameterSeparator`), so an addressed host is enclosing or
        // cross-target within this tree; a `@RefId` naming another tree's host
        // finds no entry and refuses.
        && target.is_some()
        && tree.children_of(Some(node.node_id)).is_empty()
        && !tree.opaque.contains(&node.node_id)
        && rename_id.is_some_and(|id| tree.rename_ids.get(id) == Some(&1))
        && node
            .ref_id
            .as_ref()
            .is_some_and(|id| tree.block_ids.get(id) == Some(&1));
    let (Some(target), Some(rename_id), Some(target_id), true) =
        (target, rename_id, node.ref_id.as_deref(), admitted)
    else {
        return !note_rename_intent(activation, scope, node);
    };
    if activation.activation_budget_spent(scope, node.node_id, None) {
        return false;
    }
    let retained = [rename_id, text, target_id, node.kind.as_str()]
        .iter()
        .fold(0usize, |total, part| total.saturating_add(part.len()));
    if !activation.admit_work(scope, node.node_id, retained) {
        return true;
    }
    activation.rename_candidates.push(ActiveRename {
        node_id: node.node_id,
        kind: node.kind.clone(),
        rename_id: rename_id.to_string(),
        target_node_id: target.node_id,
        target_id: target_id.to_string(),
        text: text.to_string(),
        text_parameter_ref: node.text_parameter_ref.clone(),
        scope: scope.map(|s| (**s).clone().into_chain()),
    });
    true
}

/// Keeps the `@RefId` of a rename leaf that is not a candidate: whatever it means, it names
/// that target, so no other leaf may win it. `false` when the work budget refused.
fn note_rename_intent(
    activation: &mut Activation,
    scope: Option<&Rc<ModuleScope>>,
    node: &DynamicNode,
) -> bool {
    let units = node.ref_id.as_ref().map_or(1, |id| id.len().max(1));
    if !activation.admit_work(scope, node.node_id, units) {
        return false;
    }
    activation
        .rename_intents
        .push((node.ref_id.clone(), scope.map(|s| vec![(**s).clone()])));
    true
}

/// Settles the final pass's rename candidates on that pass's own work budget. A target gets
/// its replacement only when exactly one candidate names it, its block has a base label, and
/// nothing else in the pass could name it too: no other rename leaf the pass reached or
/// skipped past (`rename_intents`), and no rename leaf inside a program-tree subtree a
/// `may_hide_refs` diagnostic left unwalked. A rename intent without `@RefId`, or a pass that
/// ran out of work or activation budget, could name any target and so blocks all of them.
/// Every refused candidate gets the `UnrecognizedNode` the unmodelled leaf always produced.
/// No first or last candidate wins, and nothing is decided on an unwalked path.
fn resolve_renames(program: &DynamicTree, activation: &mut Activation) {
    let candidates = std::mem::take(&mut activation.rename_candidates);
    let intents_scope = std::mem::take(&mut activation.rename_intents);
    if candidates.is_empty() {
        return;
    }
    // Scope-aware blocking: an intent or candidate in a module expansion names targets in
    // that module's own tree (`module_def_id`), not in the program tree. Key = (tree, target).
    let key_of = |scope: &Option<Vec<ModuleScope>>| -> String {
        scope
            .as_ref()
            .and_then(|c| c.last())
            .map_or(String::new(), |s| s.module_def_id.clone())
    };
    let mut blocked: HashSet<(String, &str)> = HashSet::new();
    let mut block_all = activation.work_budget_exhausted || activation.activation_budget_diagnosed;
    for (intent, scope) in &intents_scope {
        match intent {
            Some(target) => {
                blocked.insert((key_of(scope), target.as_str()));
            }
            None => block_all = true,
        }
    }
    // Indexed by position, so a `diagnose` below can grow the list without a second copy.
    let walked = activation.diagnostics.len();
    for index in 0..walked {
        if block_all {
            break;
        }
        let scoped = &activation.diagnostics[index];
        if scoped.scope.is_some() || !scoped.diagnostic.may_hide_refs() {
            continue;
        }
        let unwalked = scoped.diagnostic.node_id();
        if !activation.admit_work(None, unwalked, 1) {
            block_all = true;
            break;
        }
        for &(_, leaf) in program.renames_within(unwalked) {
            if !activation.admit_work(None, leaf, 1) {
                block_all = true;
                break;
            }
            match program.node(leaf).and_then(|n| n.ref_id.as_deref()) {
                Some(target) => {
                    blocked.insert((String::new(), target));
                }
                None => block_all = true,
            }
        }
    }
    let mut per_target: HashMap<(String, i64), usize> = HashMap::new();
    for candidate in &candidates {
        *per_target
            .entry((key_of(&candidate.scope), candidate.target_node_id))
            .or_default() += 1;
    }
    // Labelled caption hosts per tree: a module-scope candidate needs its own
    // module tree's label. Blocks, channel owners and separators all carry labels.
    let mut labelled: HashSet<(String, i64)> = HashSet::new();
    for label in &activation.labels {
        if !matches!(
            label.kind.as_str(),
            "ParameterBlock" | "Channel" | "ChannelIndependentBlock" | "ParameterSeparator"
        ) {
            continue;
        }
        let tree = label
            .scope
            .as_ref()
            .map_or(String::new(), |s| s.module_def_id.clone());
        labelled.insert((tree, label.node_id));
    }
    let mut accepted = Vec::new();
    for candidate in candidates {
        let tree = key_of(&candidate.scope);
        if !block_all
            && per_target[&(tree.clone(), candidate.target_node_id)] == 1
            && labelled.contains(&(tree.clone(), candidate.target_node_id))
            && !blocked.contains(&(tree.clone(), candidate.target_id.as_str()))
        {
            accepted.push(candidate);
        } else {
            let scope = candidate
                .scope
                .as_ref()
                .and_then(|c| c.last())
                .map(|s| std::rc::Rc::new(s.clone()));
            activation.diagnose(
                scope.as_ref(),
                Diagnostic::UnrecognizedNode {
                    node_id: candidate.node_id,
                    kind: candidate.kind,
                },
            );
        }
    }
    // A budget refused while settling leaves the pass incomplete: nothing is decided on it.
    if !activation.work_budget_exhausted {
        activation.renames = accepted;
    }
}

/// Records one activated element's `@Text` as a label, substituted against
/// the enclosing scope's argument bindings (design D49). An element with no
/// `@Text`, or an empty one, produces nothing — an empty label says less
/// than no label and would cost a budget slot to say it. `false` exactly
/// when a label was due but a budget refused it.
fn record_label(
    activation: &mut Activation,
    scope: Option<&Rc<ModuleScope>>,
    node: &DynamicNode,
) -> bool {
    if activation.work_budget_exhausted {
        return false;
    }
    let Some(raw) = node.text.as_deref().filter(|t| !t.is_empty()) else {
        return true;
    };
    if activation.activation_budget_spent(scope, node.node_id, None) {
        return false;
    }
    let Some(text) = substitute_arguments(raw, scope, node.node_id, activation) else {
        return false;
    };
    activation.labels.push(ActiveLabel {
        scope: scope.cloned(),
        node_id: node.node_id,
        kind: node.kind.clone(),
        raw_text: raw.to_string(),
        text,
    });
    true
}

/// The opening and closing delimiters of the placeholder syntax every
/// `@Text` in the researched corpus uses. **[A]**: no published schema in
/// either knowledge base states a substitution rule for application-program
/// text — the inference rests on corpus consistency, all 978 named
/// placeholders resolving to an `Argument/@Name` declared by the enclosing
/// `ModuleDef`, with none left over (**[V]**, task 12).
const PLACEHOLDER_OPEN: &str = "{{";
const PLACEHOLDER_CLOSE: &str = "}}";

/// Replaces every `{{Name}}` in `raw` with the value `scope` bound to the
/// argument called `Name` (design D49).
///
/// Three things deliberately do not happen here:
///
/// * A name with no binding is **left verbatim** and reported as
///   [`Diagnostic::UnresolvedTextPlaceholder`]. Substituting an empty
///   string would erase the only trace that a value was meant to appear.
/// * A purely numeric placeholder (`{{0}}`) is left verbatim and *not*
///   reported: it belongs to the positional family tied to
///   `TextParameterRefId`, which this build does not model and which was
///   never an argument reference to begin with.
/// * The substituted value is not re-scanned. A value that itself contains
///   `{{...}}` is inserted as-is, so no input can make this loop feed
///   itself — the scan advances strictly left to right over `raw` and
///   terminates in one pass.
fn substitute_arguments(
    raw: &str,
    scope: Option<&Rc<ModuleScope>>,
    node_id: i64,
    activation: &mut Activation,
) -> Option<String> {
    substitute_with(raw, scope.map(Rc::as_ref), scope, node_id, Some(activation))
}

/// [`substitute_arguments`]' rule for text that is read *outside* the
/// walk (ISSUE-08): a `ComObject/@FunctionText` or a translated channel
/// `@Text` inside a `ModuleDef` carries the same `{{Name}}` placeholders as
/// the labels the walk records. Same three rules — unbound names and
/// numeric placeholders stay verbatim, nothing is re-scanned — but there is
/// no `Activation` to report into, so an unbound name is only left
/// visible, not diagnosed. `scope: None` returns `raw` unchanged apart
/// from that: the program's own tree binds no arguments.
pub fn substitute_text(raw: &str, scope: Option<&ModuleScope>) -> String {
    substitute_with(raw, scope, None, 0, None).unwrap_or_else(|| raw.to_string())
}

/// ADR-0066: independent content/work ceiling for one outside-walk text overlay.
/// This is application policy, not a KNX length rule or total RSS bound.
pub const MAX_TEXT_PROJECTION_WORK: usize = MAX_EVALUATION_WORK;

/// One sticky admission context shared across a device's text projection.
/// Does not alter an already completed activation or parameter write authority.
#[derive(Debug, Default)]
pub struct TextProjectionBudget {
    units_used: usize,
    exhausted: bool,
}

/// Explicit rendering refusal. No manufacturer text or host identity is exposed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextProjectionError;

impl std::fmt::Display for TextProjectionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("device text projection budget exhausted")
    }
}

impl std::error::Error for TextProjectionError {}

impl TextProjectionBudget {
    fn admit(&mut self, units: usize) -> Result<(), TextProjectionError> {
        if self.exhausted || units > MAX_TEXT_PROJECTION_WORK.saturating_sub(self.units_used) {
            self.exhausted = true;
            return Err(TextProjectionError);
        }
        self.units_used += units;
        Ok(())
    }

    /// Admit a complete rendered text copy before cloning a cached channel.
    /// Metadata fields and allocator overhead are outside this content policy.
    pub fn admit_copy(&mut self, text: &str) -> Result<(), TextProjectionError> {
        self.admit(text.len())
    }

    /// Copy already rendered text only after admission; no partial result.
    pub fn copy_text(&mut self, text: &str) -> Result<String, TextProjectionError> {
        self.admit_copy(text)?;
        Ok(text.to_string())
    }
}

/// Same substitution rules as the legacy helper, with explicit refusal and
/// admission before input reservation, local binding lookup and output copies.
/// Reuse one budget for the whole overlay, never one budget per string.
pub fn substitute_text_checked(
    raw: &str,
    scope: Option<&ModuleScope>,
    budget: &mut TextProjectionBudget,
) -> Result<String, TextProjectionError> {
    substitute_in_context(raw, scope, SubstitutionContext::Projection(budget))
        .ok_or(TextProjectionError)
}

// One scanner serves the walk, checked projections and legacy callers.
// Only the walk records evaluation diagnostics; presentation refusal must not
// turn a completed activation into an incomplete evaluation.
enum SubstitutionContext<'a> {
    Walk {
        activation: &'a mut Activation,
        source_scope: Option<&'a Rc<ModuleScope>>,
        node_id: i64,
    },
    Projection(&'a mut TextProjectionBudget),
    Legacy,
}

impl SubstitutionContext<'_> {
    fn admit(&mut self, units: usize) -> bool {
        match self {
            Self::Walk {
                activation,
                source_scope,
                node_id,
            } => activation.admit_work(*source_scope, *node_id, units),
            Self::Projection(budget) => budget.admit(units).is_ok(),
            Self::Legacy => true,
        }
    }

    fn unresolved(&mut self, name: &str) -> bool {
        if let Self::Walk {
            activation,
            source_scope,
            node_id,
        } = self
        {
            activation.diagnose(
                *source_scope,
                Diagnostic::UnresolvedTextPlaceholder {
                    node_id: *node_id,
                    name: name.to_string(),
                },
            );
            return !activation.work_budget_exhausted;
        }
        true
    }
}

fn substitute_with(
    raw: &str,
    scope: Option<&ModuleScope>,
    source_scope: Option<&Rc<ModuleScope>>,
    node_id: i64,
    activation: Option<&mut Activation>,
) -> Option<String> {
    let context = match activation {
        Some(activation) => SubstitutionContext::Walk {
            activation,
            source_scope,
            node_id,
        },
        None => SubstitutionContext::Legacy,
    };
    substitute_in_context(raw, scope, context)
}

fn substitute_in_context(
    raw: &str,
    scope: Option<&ModuleScope>,
    mut context: SubstitutionContext<'_>,
) -> Option<String> {
    // Input/reservation and retained raw_text allowance precede allocation.
    if !context.admit(raw.len()) {
        return None;
    }
    let mut out = String::with_capacity(raw.len());
    if !raw.contains(PLACEHOLDER_OPEN) {
        return append_substitution(&mut out, raw, &mut context).then_some(out);
    }
    substitute_into(raw, scope, &mut context, &mut out, true).then_some(out)
}

/// The scanner behind [`substitute_in_context`]. A placeholder whose inside
/// holds another `{{…}}` (`{{0:Button {{ChNo}}}}`, ADR-0126) has that inside
/// passed through once more, one level deep (`nested` is then `false`); an
/// outer `{{` that never closes is copied as text and scanning goes on behind
/// it, so it cannot hide an argument.
fn substitute_into(
    raw: &str,
    scope: Option<&ModuleScope>,
    context: &mut SubstitutionContext<'_>,
    out: &mut String,
    nested: bool,
) -> bool {
    let mut rest = raw;
    while let Some(open) = rest.find(PLACEHOLDER_OPEN) {
        let after_open = &rest[open + PLACEHOLDER_OPEN.len()..];
        let Some(close) = after_open.find(PLACEHOLDER_CLOSE) else {
            break;
        };
        let name = &after_open[..close];
        // Pay for the actual scope-local linear lookup before invoking it.
        let units = scope.map_or(1, |s| s.arguments.len().saturating_add(1));
        if !context.admit(units) {
            return false;
        }
        if !append_substitution(out, &rest[..open], context) {
            return false;
        }
        if nested && name.contains(PLACEHOLDER_OPEN) {
            match super::positional::placeholder_len(after_open) {
                Some(len) => {
                    if !append_substitution(out, PLACEHOLDER_OPEN, context)
                        || !substitute_into(&after_open[..len], scope, context, out, false)
                        || !append_substitution(out, PLACEHOLDER_CLOSE, context)
                    {
                        return false;
                    }
                    rest = &after_open[len + PLACEHOLDER_CLOSE.len()..];
                }
                None => {
                    if !append_substitution(out, PLACEHOLDER_OPEN, context) {
                        return false;
                    }
                    rest = after_open;
                }
            }
            continue;
        }
        match (is_argument_name(name), scope.and_then(|s| s.argument(name))) {
            (true, Some(value)) => {
                if !append_substitution(out, value, context) {
                    return false;
                }
            }
            (true, None) => {
                for part in [PLACEHOLDER_OPEN, name, PLACEHOLDER_CLOSE] {
                    if !append_substitution(out, part, context) {
                        return false;
                    }
                }
                if !context.unresolved(name) {
                    return false;
                }
            }
            (false, _) => {
                for part in [PLACEHOLDER_OPEN, name, PLACEHOLDER_CLOSE] {
                    if !append_substitution(out, part, context) {
                        return false;
                    }
                }
            }
        }
        rest = &after_open[close + PLACEHOLDER_CLOSE.len()..];
    }
    append_substitution(out, rest, context)
}

/// Copy an entire UTF-8 slice after admission; never publish a partial label.
fn append_substitution(
    out: &mut String,
    part: &str,
    context: &mut SubstitutionContext<'_>,
) -> bool {
    if !context.admit(part.len()) {
        return false;
    }
    out.push_str(part);
    true
}

/// Whether `name` is shaped like an argument name — `Identifier50_t`'s
/// published pattern, "a letter or underscore followed by letters, digits
/// or underscores" (`Project Schema23 v01.00.00` §1.1.3.9, **[D]**). This
/// is what separates `{{ChNo}}` from `{{0}}`: the second cannot be an
/// argument name under that pattern, so it is not treated as one and not
/// reported as an unresolved one.
fn is_argument_name(name: &str) -> bool {
    let mut chars = name.chars();
    match chars.next() {
        Some(c) if c.is_ascii_alphabetic() || c == '_' => {}
        _ => return false,
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

#[allow(clippy::too_many_arguments)]
fn evaluate_choose(
    trees: &ProgramTrees,
    tree: &DynamicTree,
    node: &DynamicNode,
    values: &ValueMap,
    activation: &mut Activation,
    seen_params: &mut Seen,
    seen_coms: &mut Seen,
    expansions_used: &mut usize,
    scope: Option<&Rc<ModuleScope>>,
    path: PathContext<'_>,
) {
    if let Some(controller) = node.ref_id.as_deref() {
        let key = (scope_key_chain(scope), controller.to_owned());
        if activation.inactive_controllers.contains(&key) {
            return; // An inactive controller selects nothing (`evaluate`).
        }
        activation.consulted_controllers.insert(key);
    }
    let Some(control_kind) = node.control_kind.as_ref() else {
        activation.diagnose(
            scope,
            Diagnostic::UnresolvedParamRef {
                choose_node: node.node_id,
                param_ref: node.ref_id.clone(),
            },
        );
        // ADR-0041: a structural refusal — the product data itself is not
        // understood — so every reference in every branch is named.
        report_refs_below(tree, node.node_id, activation, scope);
        return;
    };

    match control_kind {
        // Design D9: no comparison is attempted at all. The sole shape all
        // 604 corpus occurrences share is exactly one `when default="true"`
        // child; anything else has no defined behaviour, because the
        // Standard says a `TypeNone` parameter cannot control a `choose`
        // in the first place.
        ControlKind::TypeNone => {
            let children = tree.children_of(Some(node.node_id));
            let sole_default = match children {
                [only] => tree
                    .node(*only)
                    .filter(|n| n.kind == "when" && n.is_default)
                    .map(|_| *only),
                _ => None,
            };
            match sole_default {
                Some(child) => walk(
                    trees,
                    tree,
                    child,
                    values,
                    activation,
                    seen_params,
                    seen_coms,
                    expansions_used,
                    scope,
                    path,
                ),
                None => {
                    activation.diagnose(
                        scope,
                        Diagnostic::UnexpectedTypeNoneShape {
                            choose_node: node.node_id,
                        },
                    );
                    // ADR-0041: structural refusal, as for
                    // `UnresolvedParamRef` above.
                    report_refs_below(tree, node.node_id, activation, scope);
                }
            }
        }
        ControlKind::Comparable => evaluate_comparable_choose(
            trees,
            tree,
            node,
            values,
            activation,
            seen_params,
            seen_coms,
            expansions_used,
            scope,
            path,
        ),
        ControlKind::Unsupported(kind) => {
            activation.diagnose(
                scope,
                Diagnostic::UnsupportedControlKind {
                    choose_node: node.node_id,
                    param_ref: node.ref_id.clone(),
                    kind: kind.clone(),
                },
            );
            report_refs_below(tree, node.node_id, activation, scope);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn evaluate_comparable_choose(
    trees: &ProgramTrees,
    tree: &DynamicTree,
    node: &DynamicNode,
    values: &ValueMap,
    activation: &mut Activation,
    seen_params: &mut Seen,
    seen_coms: &mut Seen,
    expansions_used: &mut usize,
    scope: Option<&Rc<ModuleScope>>,
    path: PathContext<'_>,
) {
    let param_ref = node.ref_id.clone();
    let Some(raw_value) = node
        .ref_id
        .as_deref()
        .and_then(|id| values.get(scope.map(|s| s.as_ref()), id))
    else {
        activation.diagnose(
            scope,
            Diagnostic::MissingValue {
                choose_node: node.node_id,
                param_ref,
            },
        );
        return;
    };
    let Ok(observed) = raw_value.trim().parse::<i64>() else {
        activation.diagnose(
            scope,
            Diagnostic::NonNumericValue {
                choose_node: node.node_id,
                param_ref,
                raw: raw_value.to_string(),
            },
        );
        return;
    };

    // Every matching test's branch is active, in document order;
    // `@default="true"` covers a value no test matches. `[V]` ETS 6.4 showed
    // the objects of both sibling `when`s whose tests overlap
    // (docs/research/2026-11-09-overlapping-when-tests.md, ADR-0170).
    let mut selected: Vec<i64> = Vec::new();
    let mut default_child: Option<i64> = None;
    for &child_id in tree.children_of(Some(node.node_id)) {
        if !activation.admit_work(scope, child_id, 1) {
            return;
        }
        let Some(child) = tree.node(child_id) else {
            continue;
        };
        if child.kind != "when" {
            // Never observed in the researched corpus (choose's children
            // are always `when`); reported the same way any other
            // unrecognized-in-this-position element is (design D10).
            activation.diagnose(
                scope,
                Diagnostic::UnrecognizedNode {
                    node_id: child_id,
                    kind: child.kind.clone(),
                },
            );
            report_refs_below(tree, child_id, activation, scope);
            continue;
        }
        if child.is_default {
            // Only the first default is kept, matching the corpus fact
            // that no `choose` in the sample ever has more than one; a
            // second one is not a documented shape and is silently
            // ignored rather than guessed at.
            if default_child.is_none() {
                default_child = Some(child_id);
            }
            continue;
        }
        let Some(raw_test) = child.test.as_deref() else {
            // Neither `@test` nor `@default="true"` — undocumented shape,
            // never observed; treated as never matching, with no
            // diagnostic invented for it.
            continue;
        };
        if !activation.admit_work(scope, child_id, raw_test.len()) {
            return;
        }
        match Test::parse(raw_test) {
            Ok(test) if test.matches(observed) => selected.push(child_id),
            Ok(_) => {}
            Err(UnparsableTest) => activation.diagnose(
                scope,
                Diagnostic::UnparsableTest {
                    when_node: child_id,
                    raw: raw_test.to_string(),
                },
            ),
        }
    }

    if activation.work_budget_exhausted {
        return;
    }
    if selected.is_empty() {
        selected.extend(default_child);
    }
    if selected.is_empty() {
        activation.diagnose(
            scope,
            Diagnostic::NoBranchMatched {
                choose_node: node.node_id,
                param_ref: node.ref_id.clone(),
                observed_value: observed.to_string(),
            },
        );
        return;
    }
    for child in selected {
        walk(
            trees,
            tree,
            child,
            values,
            activation,
            seen_params,
            seen_coms,
            expansions_used,
            scope,
            path,
        );
    }
}
