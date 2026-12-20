//! Loads device configuration modules, validates their documents and produces their exports.
//!
//! A module is declarative data (ADR-0175, `docs/contracts/device-configuration-modules.md`):
//! a document type, rules as JSON expression trees and binary layouts. This crate is pure:
//! no I/O, no project types, deterministic results and explicit limits.

pub mod directory;
mod export;
mod expr;
mod json;
mod rules;
mod schema;

pub use directory::{Direction, Directory, Entry};
pub use export::crc16_ccitt_false;
pub use expr::EvalError;
/// Strict JSON admission shared with project-side document checks (see `Json`).
pub use json::parse as parse_strict_json;
pub use json::Json;

use sha2::{Digest, Sha256};
use std::fmt;

/// Largest module package accepted.
pub const MAX_MODULE_BYTES: usize = 262_144;
/// Largest `max_document_bytes` a module may declare.
pub const MAX_DOCUMENT_BYTES: usize = 1_048_576;
/// Evaluation steps one validation or one export may use.
pub const STEP_LIMIT: u64 = 50_000_000;
/// Findings reported before the rest are only counted.
pub const MAX_FINDINGS: usize = 1000;
/// The module format this engine reads.
pub const FORMAT: &str = "knxbench-device-configuration-module";
/// The module format version this engine reads.
pub const FORMAT_VERSION: i64 = 2;
/// The oldest module format version this engine still reads.
pub const MIN_FORMAT_VERSION: i64 = 1;

/// Whether a finding comes from the document's structure or from a module rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FindingKind {
    /// The document does not fit the declared types; the document is invalid.
    Structure,
    /// A module rule is violated; the document is invalid.
    Rule,
    /// An object key cannot be resolved (no usable directory or key not in it); reported,
    /// does not make the document invalid, but export refuses.
    Unresolved,
    /// A resolved key is deprecated; reported only.
    Warning,
}

impl FindingKind {
    /// Stable machine name of the finding class.
    pub fn class(self) -> &'static str {
        match self {
            FindingKind::Structure | FindingKind::Rule => "invalid",
            FindingKind::Unresolved => "unresolved",
            FindingKind::Warning => "warning",
        }
    }
}

/// One problem in a document, located by JSON pointer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub kind: FindingKind,
    /// JSON pointer into the document; empty for the document as a whole.
    pub path: String,
    /// The violated rule's id; `None` for structural findings.
    pub rule: Option<String>,
    pub message: String,
}

/// A successful directory lookup, separate from the validation diagnostics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedReference {
    /// JSON pointer into the document.
    pub path: String,
    pub key: String,
    /// The directory entry's object number, the join point to a device's communication objects.
    pub index: i64,
}

impl Finding {
    pub(crate) fn structure(path: &str, message: String) -> Self {
        Finding {
            kind: FindingKind::Structure,
            path: path.to_owned(),
            rule: None,
            message,
        }
    }

    pub(crate) fn note(kind: FindingKind, path: &str, message: String) -> Self {
        Finding {
            kind,
            path: path.to_owned(),
            rule: None,
            message,
        }
    }

    pub(crate) fn rule(path: &str, rule: &str, message: &str) -> Self {
        Finding {
            kind: FindingKind::Rule,
            path: path.to_owned(),
            rule: Some(rule.to_owned()),
            message: message.to_owned(),
        }
    }
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let path = if self.path.is_empty() {
            "(document)"
        } else {
            &self.path
        };
        match &self.rule {
            Some(rule) => write!(f, "{path}: {} [{rule}]", self.message),
            None => write!(f, "{path}: {}", self.message),
        }
    }
}

/// The result of validating one document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Validation {
    /// Reported findings, at most [`MAX_FINDINGS`].
    pub findings: Vec<Finding>,
    /// Findings beyond [`MAX_FINDINGS`] that were counted but not kept.
    pub omitted: usize,
    /// Unresolved findings beyond the cap, counted only.
    pub omitted_unresolved: usize,
    /// Warnings beyond the cap, counted only.
    pub omitted_warnings: usize,
    /// Object key references that resolved to a directory entry.
    pub resolved: usize,
}

/// Countable outcome of a validation: invalid, unresolved, warnings and resolved references.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Summary {
    pub invalid: usize,
    pub unresolved: usize,
    pub warnings: usize,
    pub resolved: usize,
}

impl Validation {
    /// True when no structure or rule finding exists; unresolved keys and warnings do not count.
    pub fn is_valid(&self) -> bool {
        self.omitted == 0
            && !self
                .findings
                .iter()
                .any(|f| matches!(f.kind, FindingKind::Structure | FindingKind::Rule))
    }

    /// Counts of every finding class, including findings beyond the cap.
    pub fn summary(&self) -> Summary {
        let count = |kinds: &[FindingKind]| {
            self.findings
                .iter()
                .filter(|f| kinds.contains(&f.kind))
                .count()
        };
        Summary {
            invalid: count(&[FindingKind::Structure, FindingKind::Rule]) + self.omitted,
            unresolved: count(&[FindingKind::Unresolved]) + self.omitted_unresolved,
            warnings: count(&[FindingKind::Warning]) + self.omitted_warnings,
            resolved: self.resolved,
        }
    }

    pub(crate) fn empty() -> Self {
        Validation {
            findings: Vec::new(),
            omitted: 0,
            omitted_unresolved: 0,
            omitted_warnings: 0,
            resolved: 0,
        }
    }

    /// Like [`Validation::push`] for the reported classes; overflow is counted per class.
    pub(crate) fn push_note(&mut self, finding: Finding) {
        if self.findings.len() < MAX_FINDINGS {
            self.findings.push(finding);
            return;
        }
        match finding.kind {
            FindingKind::Structure | FindingKind::Rule => self.omitted += 1,
            FindingKind::Unresolved => self.omitted_unresolved += 1,
            FindingKind::Warning => self.omitted_warnings += 1,
        }
    }

    /// Keeps the finding while fewer than [`MAX_FINDINGS`] are kept; otherwise only counts it.
    /// The finding is built only when kept, so memory stays bounded however many rows fail.
    pub(crate) fn push(&mut self, finding: impl FnOnce() -> Finding) {
        if self.findings.len() < MAX_FINDINGS {
            self.findings.push(finding());
        } else {
            self.omitted += 1;
        }
    }
}

/// A module package that cannot be used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadError(pub String);

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for LoadError {}

/// Validation or export stopped without a result for reasons other than the document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EngineError {
    /// The evaluation step budget was exhausted.
    Budget,
    /// The module asked for something its declared types do not allow.
    Module(String),
}

impl From<EvalError> for EngineError {
    fn from(e: EvalError) -> Self {
        match e {
            EvalError::Budget => EngineError::Budget,
            EvalError::Module(m) => EngineError::Module(m),
        }
    }
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            EngineError::Budget => write!(f, "evaluation exceeded {STEP_LIMIT} steps"),
            EngineError::Module(m) => write!(f, "module error: {m}"),
        }
    }
}

impl std::error::Error for EngineError {}

/// Why an export produced no bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExportError {
    /// The module declares no export with this id.
    UnknownExport(String),
    /// The document is not valid; nothing is exported.
    Invalid(Validation),
    /// Object keys are unresolved; nothing is exported.
    Unresolved(Validation),
    /// A value of a valid document does not fit the layout.
    Refused {
        path: String,
        message: String,
    },
    Engine(EngineError),
}

impl fmt::Display for ExportError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ExportError::UnknownExport(id) => write!(f, "the module has no export \"{id}\""),
            ExportError::Invalid(v) => {
                write!(
                    f,
                    "the document is invalid ({} findings)",
                    v.findings.len() + v.omitted
                )
            }
            ExportError::Unresolved(v) => write!(
                f,
                "{} object key reference(s) are unresolved; nothing is exported",
                v.summary().unresolved
            ),
            ExportError::Refused { path, message } => {
                let path = if path.is_empty() { "(document)" } else { path };
                write!(f, "export refused at {path}: {message}")
            }
            ExportError::Engine(e) => e.fmt(f),
        }
    }
}

impl std::error::Error for ExportError {}

/// Summary of one declared export.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportInfo {
    pub id: String,
    pub title: String,
    pub extension: String,
    pub max_bytes: usize,
}

/// One declared member, for module authors and editors.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemberInfo {
    pub name: String,
    /// `int`, `enum`, `text`, `const`, `array`, `ref`, `object_key` or `table`.
    pub kind: &'static str,
    pub title: Option<String>,
    pub description: Option<String>,
}

/// One declared table, for module authors and editors.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableInfo {
    pub name: String,
    pub min_rows: usize,
    pub max_rows: usize,
    pub key: Option<String>,
    pub columns: Vec<MemberInfo>,
    pub title: Option<String>,
    pub description: Option<String>,
}

/// The declared shape of a module's document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outline {
    pub members: Vec<MemberInfo>,
    pub tables: Vec<TableInfo>,
    pub rules: usize,
}

fn member_info(m: &schema::Member) -> MemberInfo {
    let kind = match m.ty {
        schema::Ty::Int { .. } => "int",
        schema::Ty::Enum { .. } => "enum",
        schema::Ty::Text { .. } => "text",
        schema::Ty::Const(_) => "const",
        schema::Ty::Array { .. } => "array",
        schema::Ty::Ref { .. } => "ref",
        schema::Ty::ObjectKey => "object_key",
        schema::Ty::Table(_) => "table",
    };
    MemberInfo {
        name: m.name.clone(),
        kind,
        title: m.title.clone(),
        description: m.description.clone(),
    }
}

/// A loaded, checked module package.
#[derive(Debug)]
pub struct Module {
    id: String,
    version: String,
    title: String,
    sha256: String,
    max_document_bytes: usize,
    requires: Option<Requires>,
    schema: schema::Schema,
    rules: Vec<rules::Rule>,
    exports: Vec<export::Export>,
}

/// The directory identity and version range a v2 module needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Requires {
    pub id: String,
    pub version_range: String,
    range: directory::VersionRange,
}

pub(crate) fn valid_module_id(id: &str) -> bool {
    let bytes = id.as_bytes();
    (1..=64).contains(&bytes.len())
        && (bytes[0].is_ascii_lowercase() || bytes[0].is_ascii_digit())
        && bytes
            .iter()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'.' || *b == b'-')
}

pub(crate) fn valid_version(version: &str) -> bool {
    let parts: Vec<&str> = version.split('.').collect();
    parts.len() == 3
        && parts.iter().all(|p| {
            !p.is_empty()
                && p.bytes().all(|b| b.is_ascii_digit())
                && (p.len() == 1 || !p.starts_with('0'))
                && p.parse::<u32>().is_ok_and(|n| n <= 65535)
        })
}

impl Module {
    /// Loads and checks a module package; any problem refuses the whole module.
    pub fn load(bytes: &[u8]) -> Result<Module, LoadError> {
        let json =
            json::parse(bytes, MAX_MODULE_BYTES).map_err(|e| LoadError(format!("module: {e}")))?;
        Self::from_json(&json, bytes).map_err(LoadError)
    }

    fn from_json(json: &Json, bytes: &[u8]) -> Result<Module, String> {
        let f = json::fields(
            json,
            "",
            &[
                "format",
                "format_version",
                "id",
                "version",
                "title",
                "max_document_bytes",
                "document",
                "rules",
                "exports",
            ],
            &["requires_directory"],
        )?;
        if f.str("format")? != FORMAT {
            return Err(format!(
                "/format: not a device configuration module (expected \"{FORMAT}\")"
            ));
        }
        let format_version = f.int("format_version", i64::MIN, i64::MAX)?;
        if !(MIN_FORMAT_VERSION..=FORMAT_VERSION).contains(&format_version) {
            return Err(format!(
                "/format_version: unsupported version {format_version}; this KNXBench reads versions {MIN_FORMAT_VERSION} to {FORMAT_VERSION}"
            ));
        }
        let v2 = format_version >= 2;
        let requires = match f.opt("requires_directory") {
            None => None,
            Some(_) if !v2 => {
                return Err("/requires_directory: needs format_version 2".into());
            }
            Some(json) => {
                let r = json::fields(json, "/requires_directory", &["id", "version_range"], &[])?;
                let rid = r.str("id")?;
                if !valid_module_id(rid) {
                    return Err(format!(
                        "{}: \"{rid}\" is not a valid directory id",
                        r.at("id")
                    ));
                }
                let text = r.str("version_range")?;
                let range = directory::VersionRange::parse(text)
                    .map_err(|e| format!("{}: {e}", r.at("version_range")))?;
                Some(Requires {
                    id: rid.to_owned(),
                    version_range: text.to_owned(),
                    range,
                })
            }
        };
        let id = f.str("id")?;
        if !valid_module_id(id) {
            return Err(format!("/id: \"{id}\" is not a valid module id"));
        }
        let version = f.str("version")?;
        if !valid_version(version) {
            return Err(format!("/version: \"{version}\" is not MAJOR.MINOR.PATCH"));
        }
        let title = f.str("title")?;
        if !schema::printable(title, 80) {
            return Err("/title: must be 1..80 printable characters".into());
        }
        let max_document_bytes =
            usize::try_from(f.int("max_document_bytes", 1, MAX_DOCUMENT_BYTES as i64)?)
                .expect("bounded");
        let mut schema = schema::load(f.req("document"), "/document", v2)?;
        schema.directory = requires.is_some();
        if requires.is_none() && schema.uses_object_key() {
            return Err("/document: object_key members need requires_directory".into());
        }
        let rules = rules::load(f.req("rules"), &schema, "/rules")?;
        let exports = export::load(f.req("exports"), &schema, "/exports")?;
        Ok(Module {
            id: id.to_owned(),
            version: version.to_owned(),
            title: title.to_owned(),
            sha256: format!("{:x}", Sha256::digest(bytes)),
            max_document_bytes,
            requires,
            schema,
            rules,
            exports,
        })
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn version(&self) -> &str {
        &self.version
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    /// SHA-256 of the exact package bytes, lowercase hex.
    pub fn sha256(&self) -> &str {
        &self.sha256
    }

    pub fn max_document_bytes(&self) -> usize {
        self.max_document_bytes
    }

    pub fn exports(&self) -> Vec<ExportInfo> {
        self.exports
            .iter()
            .map(|e| ExportInfo {
                id: e.id.clone(),
                title: e.title.clone(),
                extension: e.extension.clone(),
                max_bytes: e.max_bytes,
            })
            .collect()
    }

    /// The declared document shape: root members, tables and the number of rules.
    pub fn outline(&self) -> Outline {
        let tables = self
            .schema
            .tables
            .iter()
            .map(|t| TableInfo {
                name: t.name.clone(),
                min_rows: t.min_rows,
                max_rows: t.max_rows,
                key: t.key.map(|k| t.columns[k].name.clone()),
                columns: t.columns.iter().map(member_info).collect(),
                title: t.title.clone(),
                description: t.description.clone(),
            })
            .collect();
        Outline {
            members: self.schema.root.iter().map(member_info).collect(),
            tables,
            rules: self.rules.len(),
        }
    }

    /// The directory this module requires, if it declares one.
    pub fn requires_directory(&self) -> Option<&Requires> {
        self.requires.as_ref()
    }

    /// Whether `dir` has the identity this module requires (id only; the version range is
    /// enforced per reference by validation).
    pub fn directory_identity_matches(&self, dir: &Directory) -> bool {
        self.requires.as_ref().is_some_and(|r| r.id == dir.id())
    }

    fn check_full(
        &self,
        document: &[u8],
        limit: u64,
        dir: Option<&Directory>,
        resolved: Option<&mut Vec<ResolvedReference>>,
    ) -> Result<Checked, EngineError> {
        let json = match json::parse(document, self.max_document_bytes) {
            Ok(json) => json,
            Err(e) => {
                let mut validation = Validation::empty();
                validation.push(|| Finding::structure("", e));
                return Ok(Checked {
                    doc: None,
                    validation,
                });
            }
        };
        let doc = match schema::check(&self.schema, &json) {
            Ok(doc) => doc,
            Err(validation) => {
                return Ok(Checked {
                    doc: None,
                    validation,
                })
            }
        };
        let (usable, reason) = self.usable_directory(dir);
        let mut validation = rules::run(&self.rules, &self.schema, &doc, limit, usable)?;
        self.resolve_references(&doc, usable, &reason, &mut validation, resolved);
        Ok(Checked {
            doc: validation.is_valid().then_some(doc),
            validation,
        })
    }

    /// The directory when it fits the module's requirement, else why references stay unresolved.
    fn usable_directory<'d>(&self, dir: Option<&'d Directory>) -> (Option<&'d Directory>, String) {
        match (&self.requires, dir) {
            (None, _) => (None, "the module declares no directory".into()),
            (Some(r), None) => (
                None,
                format!(
                    "no directory given; the module needs \"{}\" {}",
                    r.id, r.version_range
                ),
            ),
            (Some(r), Some(d)) if d.id() != r.id => (
                None,
                format!("directory \"{}\" is not the required \"{}\"", d.id(), r.id),
            ),
            (Some(r), Some(d)) if !r.range.contains(d.version()) => (
                None,
                format!(
                    "directory \"{}\" version {} is outside the required range {}",
                    d.id(),
                    d.version(),
                    r.version_range
                ),
            ),
            (Some(_), Some(d)) => (Some(d), String::new()),
        }
    }

    fn resolve_references(
        &self,
        doc: &schema::Doc,
        usable: Option<&Directory>,
        reason: &str,
        validation: &mut Validation,
        mut resolved: Option<&mut Vec<ResolvedReference>>,
    ) {
        let mut visit = |path: String, val: &schema::Val, raw: Option<(String, &schema::Val)>| {
            let schema::Val::Str(key) = val else { return };
            if let (true, Some(dir), Some((raw_path, schema::Val::Int(n)))) =
                (key.is_empty(), usable, raw)
            {
                if let Some(entry) = dir.entry_by_index(*n) {
                    validation.push_note(Finding::note(
                        FindingKind::Warning,
                        &raw_path,
                        format!(
                            "rawNumberHasKey: object number {n} is key \"{}\" in directory \"{}\"; consider object_key",
                            entry.key,
                            dir.id()
                        ),
                    ));
                }
            }
            if key.is_empty() {
                return;
            }
            let Some(dir) = usable else {
                validation.push_note(Finding::note(FindingKind::Unresolved, &path, reason.into()));
                return;
            };
            match dir.entry(key) {
                None => validation.push_note(Finding::note(
                    FindingKind::Unresolved,
                    &path,
                    format!(
                        "key \"{key}\" is not in directory \"{}\" {}",
                        dir.id(),
                        dir.version()
                    ),
                )),
                Some(entry) => {
                    validation.resolved += 1;
                    if let Some(rows) = resolved.as_deref_mut() {
                        if rows.len() < MAX_FINDINGS {
                            rows.push(ResolvedReference {
                                path: path.clone(),
                                key: key.to_owned(),
                                index: entry.index,
                            });
                        }
                    }
                    if entry.dpt == "none" {
                        validation.push_note(Finding::note(
                            FindingKind::Warning,
                            &path,
                            format!(
                                "key \"{key}\" has no DPT; the binding needs an explicit encoding"
                            ),
                        ));
                    }
                    if let Some(by) = &entry.deprecated_by {
                        validation.push_note(Finding::note(
                            FindingKind::Warning,
                            &path,
                            format!("key \"{key}\" is deprecated; use \"{by}\""),
                        ));
                    }
                }
            }
        };
        for (i, m) in self.schema.root.iter().enumerate() {
            if matches!(m.ty, schema::Ty::ObjectKey) {
                let raw = raw_partner(&self.schema.root, i)
                    .map(|r| (format!("/{}", self.schema.root[r].name), &doc.root[r]));
                visit(format!("/{}", m.name), &doc.root[i], raw);
            }
        }
        for (t, table) in self.schema.tables.iter().enumerate() {
            for (c, col) in table.columns.iter().enumerate() {
                if !matches!(col.ty, schema::Ty::ObjectKey) {
                    continue;
                }
                let partner = raw_partner(&table.columns, c);
                for (r, row) in doc.tables[t].rows.iter().enumerate() {
                    let raw = partner.map(|p| {
                        (
                            format!("/{}/{r}/{}", table.name, table.columns[p].name),
                            &row[p],
                        )
                    });
                    visit(format!("/{}/{r}/{}", table.name, col.name), &row[c], raw);
                }
            }
        }
    }

    /// Validates a document without a directory: structure first, then every rule.
    pub fn validate(&self, document: &[u8]) -> Result<Validation, EngineError> {
        self.validate_with(document, None)
    }

    /// Validates a document; object keys resolve against `dir` when it fits `requires_directory`.
    pub fn validate_with(
        &self,
        document: &[u8],
        dir: Option<&Directory>,
    ) -> Result<Validation, EngineError> {
        Ok(self.check_full(document, STEP_LIMIT, dir, None)?.validation)
    }

    /// Validate and collect up to `MAX_FINDINGS` resolved references in schema/document order.
    pub fn validate_with_resolved(
        &self,
        document: &[u8],
        dir: Option<&Directory>,
    ) -> Result<(Validation, Vec<ResolvedReference>), EngineError> {
        let mut rows = Vec::new();
        let checked = self.check_full(document, STEP_LIMIT, dir, Some(&mut rows))?;
        Ok((checked.validation, rows))
    }

    /// Produces the bytes of export `export_id` for a valid document without a directory.
    pub fn export(&self, document: &[u8], export_id: &str) -> Result<Vec<u8>, ExportError> {
        self.export_with(document, export_id, None)
    }

    /// Produces the bytes of export `export_id`; refuses invalid documents and unresolved keys.
    pub fn export_with(
        &self,
        document: &[u8],
        export_id: &str,
        dir: Option<&Directory>,
    ) -> Result<Vec<u8>, ExportError> {
        let export = self
            .exports
            .iter()
            .find(|e| e.id == export_id)
            .ok_or_else(|| ExportError::UnknownExport(export_id.to_owned()))?;
        let checked = self
            .check_full(document, STEP_LIMIT, dir, None)
            .map_err(ExportError::Engine)?;
        let Some(doc) = checked.doc else {
            return Err(ExportError::Invalid(checked.validation));
        };
        if checked.validation.summary().unresolved > 0 {
            return Err(ExportError::Unresolved(checked.validation));
        }
        let (usable, _) = self.usable_directory(dir);
        export::run(export, &self.schema, &doc, STEP_LIMIT, usable).map_err(|r| match r {
            export::Refusal::Value { path, message } => ExportError::Refused { path, message },
            export::Refusal::Eval(e) => ExportError::Engine(e.into()),
        })
    }
}

/// The integer member that is the raw-number twin of the `object_key` member at `at`:
/// `NAME_key` pairs with an `int` member `NAME` of the same row or root (ADR-0195 (b)).
fn raw_partner(members: &[schema::Member], at: usize) -> Option<usize> {
    let raw = members[at].name.strip_suffix("_key")?;
    members
        .iter()
        .position(|m| m.name == raw && matches!(m.ty, schema::Ty::Int { .. }))
}

/// The outcome of checking one document: the typed document when valid, and all findings.
#[derive(Debug)]
struct Checked {
    doc: Option<schema::Doc>,
    validation: Validation,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluation_stops_at_the_step_budget() {
        let package = serde_json::json!({
            "format": FORMAT, "format_version": 1, "id": "budget", "version": "1.0.0", "title": "Budget",
            "max_document_bytes": 65536,
            "document": { "type": "object", "members": { "t": { "type": "table", "min_rows": 0, "max_rows": 100,
                "row": { "type": "object", "members": { "v": { "type": "int", "min": 0, "max": 9 } } } } } },
            "rules": [{ "id": "r", "message": "m", "require": { "all": { "table": "t", "as": "a", "where":
                { "all": { "table": "t", "as": "b", "where": { "all": { "table": "t", "as": "c", "where": true } } } } } } }],
            "exports": []
        });
        let module = Module::load(&serde_json::to_vec(&package).unwrap()).unwrap();
        let rows: Vec<_> = (0..100).map(|_| serde_json::json!({ "v": 0 })).collect();
        let doc = serde_json::to_vec(&serde_json::json!({ "t": rows })).unwrap();
        assert_eq!(
            module.check_full(&doc, 10_000, None, None).err(),
            Some(EngineError::Budget)
        );
        assert!(
            module
                .check_full(&doc, 10_000_000, None, None)
                .unwrap()
                .doc
                .is_some(),
            "same work fits a larger budget"
        );
    }

    #[test]
    fn ids_and_versions_follow_the_contract() {
        for ok in ["a", "example.demo-panel", "0x"] {
            assert!(valid_module_id(ok), "{ok}");
        }
        for bad in ["", "A", ".a", "a_b", &"a".repeat(65)] {
            assert!(!valid_module_id(bad), "{bad}");
        }
        for ok in ["0.0.0", "1.2.3", "65535.0.10"] {
            assert!(valid_version(ok), "{ok}");
        }
        for bad in ["1.2", "1.2.3.4", "01.2.3", "1.2.65536", "1.-2.3", "1.2.x"] {
            assert!(!valid_version(bad), "{bad}");
        }
    }
}
