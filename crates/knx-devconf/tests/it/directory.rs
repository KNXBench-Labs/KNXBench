//! Object directories (ADR-0195): strict loading, keyed bindings, finding classes, format v1 intact.

use crate::fixture;
use knx_devconf::{Directory, ExportError, FindingKind, Module, MAX_MODULE_BYTES};
use serde_json::{json, Value};

fn dir_json() -> Value {
    serde_json::from_slice(&fixture("demo-objects.directory.json")).unwrap()
}

fn bytes(v: &Value) -> Vec<u8> {
    serde_json::to_vec(v).unwrap()
}

fn dir() -> Directory {
    Directory::load(&fixture("demo-objects.directory.json")).expect("directory loads")
}

fn keyed() -> Module {
    Module::load(&fixture("demo-keyed.devconf.json")).expect("keyed module loads")
}

fn directory_error(edit: impl FnOnce(&mut Value)) -> String {
    let mut v = dir_json();
    edit(&mut v);
    Directory::load(&bytes(&v)).unwrap_err().0
}

fn keyed_doc(edit: impl FnOnce(&mut Value)) -> Vec<u8> {
    let mut v: Value = serde_json::from_slice(&fixture("demo-keyed.keyed.json")).unwrap();
    edit(&mut v);
    bytes(&v)
}

fn rules_hit(module: &Module, doc: &[u8], d: Option<&Directory>) -> Vec<(String, String)> {
    module
        .validate_with(doc, d)
        .unwrap()
        .findings
        .iter()
        .map(|f| {
            (
                f.kind.class().to_owned(),
                f.rule.clone().unwrap_or_default(),
            )
        })
        .collect()
}

#[test]
fn a_valid_directory_loads_with_derived_directions_and_a_dpt_warning() {
    let d = dir();
    assert_eq!((d.id(), d.version()), ("example.demo-objects", "1.2.0"));
    assert_eq!(d.sha256().len(), 64);
    assert_eq!(d.entries().len(), 6);
    let dir_of = |k: &str| d.entry(k).unwrap().direction.as_str();
    assert_eq!(dir_of("demo.switch.cmd"), "write_only");
    assert_eq!(dir_of("demo.switch.state"), "read_only");
    assert_eq!(dir_of("demo.level"), "read_write");
    assert_eq!(dir_of("demo.raw"), "read_write");
    assert_eq!(d.warnings().len(), 1);
    assert!(
        d.warnings()[0].starts_with("/entries/4/dpt"),
        "{:?}",
        d.warnings()
    );
    assert!(d.entry("nope").is_none());
}

type Edit = Box<dyn FnOnce(&mut Value)>;

#[test]
fn directory_problems_refuse_the_whole_directory() {
    let cases: Vec<(&str, Edit)> = vec![
        (
            "already used by entry 0",
            Box::new(|v| v["entries"][1]["key"] = json!("demo.switch.cmd")),
        ),
        (
            "index 60 is already used",
            Box::new(|v| v["entries"][1]["index"] = json!(60)),
        ),
        (
            "not a KNX object size class",
            Box::new(|v| v["entries"][0]["size_bits"] = json!(9)),
        ),
        (
            "not a KNX object size class",
            Box::new(|v| v["entries"][0]["size_bits"] = json!(0)),
        ),
        (
            "flags are",
            Box::new(|v| v["entries"][0]["flags"] = json!("CC")),
        ),
        (
            "flags are",
            Box::new(|v| v["entries"][0]["flags"] = json!("X")),
        ),
        (
            "flags are",
            Box::new(|v| v["entries"][0]["flags"] = json!("")),
        ),
        (
            "missing member \"dpt\"",
            Box::new(|v| {
                v["entries"][0].as_object_mut().unwrap().remove("dpt");
            }),
        ),
        (
            "not main[.sub] digits",
            Box::new(|v| v["entries"][0]["dpt"] = json!("1.")),
        ),
        (
            "not a valid key",
            Box::new(|v| v["entries"][0]["key"] = json!("Bad")),
        ),
        (
            "no entry with key",
            Box::new(|v| v["entries"][0]["deprecated_by"] = json!("ghost")),
        ),
        (
            "deprecated in a cycle",
            Box::new(|v| v["entries"][0]["deprecated_by"] = json!("demo.switch.cmd")),
        ),
        (
            "deprecated in a cycle",
            Box::new(|v| v["entries"][0]["deprecated_by"] = json!("demo.switch.old")),
        ),
        (
            "unknown member \"direction\"",
            Box::new(|v| v["entries"][0]["direction"] = json!("read_only")),
        ),
        (
            "unsupported version 2",
            Box::new(|v| v["format_version"] = json!(2)),
        ),
        (
            "not an object directory",
            Box::new(|v| v["format"] = json!("x")),
        ),
        (
            "MAJOR.MINOR.PATCH",
            Box::new(|v| v["version"] = json!("1.2")),
        ),
        ("1..4096 entries", Box::new(|v| v["entries"] = json!([]))),
    ];
    for (needle, edit) in cases {
        let error = directory_error(edit);
        assert!(error.contains(needle), "{needle}: {error}");
    }
}

#[test]
fn directory_packages_are_admitted_strictly() {
    let text = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/demo-objects.directory.json"),
    )
    .unwrap();
    let dup = text.replacen("\"id\":", "\"id\": \"x\", \"id\":", 1);
    assert!(Directory::load(dup.as_bytes())
        .unwrap_err()
        .0
        .contains("duplicate"));
    let neg = text.replacen("\"index\": 60", "\"index\": -0", 1);
    assert!(Directory::load(neg.as_bytes()).is_err());
    let mut v = dir_json();
    v["title"] = json!("x".repeat(MAX_MODULE_BYTES));
    assert!(Directory::load(&bytes(&v))
        .unwrap_err()
        .0
        .contains("limit is 262144"));
}

#[test]
fn keyed_and_raw_bindings_export_identical_bytes() {
    let (m, d) = (keyed(), dir());
    let raw: Vec<u8> = std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/demo-keyed.raw.json"),
    )
    .unwrap();
    let keyed_doc = keyed_doc(|_| {});
    let v = m.validate_with(&keyed_doc, Some(&d)).unwrap();
    assert!(v.is_valid(), "{v:?}");
    let s = v.summary();
    assert_eq!(
        (s.invalid, s.unresolved, s.warnings, s.resolved),
        (0, 0, 0, 4)
    );
    let a = m.export_with(&keyed_doc, "table", Some(&d)).unwrap();
    let b = m.export(&raw, "table").unwrap();
    assert_eq!(a, b);
    assert_eq!(a, [4, 1, 0, 60, 0, 2, 1, 61, 0, 3, 0, 62, 0, 4, 1, 64, 0]);
    assert!(m.validate(&raw).unwrap().is_valid());
}

#[test]
fn compatibility_rules_report_each_mismatch() {
    let (m, d) = (keyed(), dir());
    let one = |edit: Box<dyn FnOnce(&mut Value)>| rules_hit(&m, &keyed_doc(edit), Some(&d));
    let rule = |r: &str| vec![("invalid".to_owned(), r.to_owned())];
    assert_eq!(
        one(Box::new(|v| v["bindings"][1]["kind"] = json!("command"))),
        rule("not-read-only-command")
    );
    assert_eq!(
        one(Box::new(|v| v["bindings"][0]["kind"] = json!("feedback"))),
        rule("not-write-only-feedback")
    );
    assert_eq!(
        one(Box::new(|v| v["bindings"][0]["bits"] = json!(8))),
        rule("size-matches")
    );
    assert_eq!(
        one(Box::new(|v| v["bindings"][0]["dpt"] = json!("5.001"))),
        rule("dpt-matches")
    );
    assert_eq!(
        one(Box::new(|v| v["bindings"][0]["object"] = json!(60))),
        rule("one-binding")
    );
    assert_eq!(
        one(Box::new(|v| v["bindings"][0]["object_key"] = json!(""))),
        rule("one-binding")
    );
}

#[test]
fn unresolved_keys_are_classified_and_block_export_but_not_validity() {
    let (m, d) = (keyed(), dir());
    let doc = keyed_doc(|v| v["bindings"][0]["object_key"] = json!("demo.ghost"));
    let v = m.validate_with(&doc, Some(&d)).unwrap();
    assert!(v.is_valid(), "unresolved alone does not invalidate");
    let s = v.summary();
    assert_eq!((s.invalid, s.unresolved, s.resolved), (0, 1, 3));
    assert_eq!(v.findings[0].kind, FindingKind::Unresolved);
    assert_eq!(v.findings[0].path, "/bindings/0/object_key");
    assert!(matches!(
        m.export_with(&doc, "table", Some(&d)),
        Err(ExportError::Unresolved(_))
    ));
    // Missing directory: every reference is unresolved, nothing is invalid.
    let ok = keyed_doc(|_| {});
    let v = m.validate(&ok).unwrap();
    assert!(v.is_valid());
    assert_eq!(v.summary().unresolved, 4);
    assert!(
        v.findings[0].message.contains("no directory given"),
        "{}",
        v.findings[0].message
    );
    assert!(matches!(
        m.export(&ok, "table"),
        Err(ExportError::Unresolved(_))
    ));
}

#[test]
fn a_directory_outside_the_range_or_identity_resolves_nothing() {
    let m = keyed();
    for (edit, needle) in [
        (json!({ "version": "2.0.0" }), "outside the required range"),
        (json!({ "version": "0.9.9" }), "outside the required range"),
        (json!({ "id": "example.other" }), "is not the required"),
    ] {
        let mut v = dir_json();
        for (k, x) in edit.as_object().unwrap() {
            v[k] = x.clone();
        }
        let d = Directory::load(&bytes(&v)).unwrap();
        let validation = m.validate_with(&keyed_doc(|_| {}), Some(&d)).unwrap();
        assert_eq!(validation.summary().unresolved, 4);
        assert_eq!(validation.summary().resolved, 0);
        assert!(
            validation.findings[0].message.contains(needle),
            "{}",
            validation.findings[0].message
        );
    }
    assert!(!m.directory_identity_matches(&{
        let mut v = dir_json();
        v["id"] = json!("example.other");
        Directory::load(&bytes(&v)).unwrap()
    }));
    assert!(m.directory_identity_matches(&dir()));
}

#[test]
fn a_deprecated_key_warns_with_the_replacement() {
    let (m, d) = (keyed(), dir());
    let doc = keyed_doc(|v| v["bindings"][0]["object_key"] = json!("demo.switch.old"));
    let v = m.validate_with(&doc, Some(&d)).unwrap();
    assert!(v.is_valid());
    assert_eq!(v.findings.len(), 1);
    assert_eq!(v.findings[0].kind, FindingKind::Warning);
    assert!(v.findings[0].message.contains("use \"demo.switch.cmd\""));
    assert_eq!(v.summary().warnings, 1);
    assert!(m.export_with(&doc, "table", Some(&d)).is_ok());
}

fn v2_package(edit: impl FnOnce(&mut Value)) -> Result<Module, String> {
    let mut p: Value = serde_json::from_slice(&fixture("demo-keyed.devconf.json")).unwrap();
    edit(&mut p);
    Module::load(&bytes(&p)).map_err(|e| e.0)
}

#[test]
fn module_v2_requirements_and_v1_boundaries() {
    // v1 refuses everything v2 adds.
    let e = v2_package(|p| p["format_version"] = json!(1)).unwrap_err();
    assert!(
        e.contains("requires_directory: needs format_version 2"),
        "{e}"
    );
    let e = v2_package(|p| {
        p["format_version"] = json!(1);
        p.as_object_mut().unwrap().remove("requires_directory");
    })
    .unwrap_err();
    assert!(e.contains("type \"object_key\" is not allowed here"), "{e}");
    // v2 without a requirement may not use object_key or entry.
    let e = v2_package(|p| {
        p.as_object_mut().unwrap().remove("requires_directory");
    })
    .unwrap_err();
    assert!(
        e.contains("object_key") || e.contains("requires_directory"),
        "{e}"
    );
    // Bad ranges and unknown members.
    for range in ["^1.2", ">=1.2.0", ">=2.0.0 <1.0.0", ">=1.2 <2.0.0", ""] {
        let e =
            v2_package(|p| p["requires_directory"]["version_range"] = json!(range)).unwrap_err();
        assert!(e.contains("version_range"), "{range}: {e}");
    }
    let e = v2_package(|p| p["requires_directory"]["extra"] = json!(1)).unwrap_err();
    assert!(e.contains("unknown member"), "{e}");
    let e = v2_package(|p| p["requires_directory"]["id"] = json!("Bad")).unwrap_err();
    assert!(e.contains("not a valid directory id"), "{e}");
    // A plain v2 module without directory is fine.
    let mut p: Value = serde_json::from_slice(&fixture("demo-panel.devconf.json")).unwrap();
    p["format_version"] = json!(2);
    assert!(Module::load(&bytes(&p)).is_ok());
}

#[test]
fn format_one_validates_and_exports_exactly_as_before() {
    let m = crate::demo();
    assert!(m.requires_directory().is_none());
    let doc = crate::demo_doc(|_| {});
    let v = m.validate(&doc).unwrap();
    assert!(v.is_valid() && v.findings.is_empty());
    assert_eq!(
        m.export(&doc, "image").unwrap(),
        m.export_with(&doc, "image", Some(&dir())).unwrap()
    );
    let bad = crate::demo_doc(|d| d["buttons"][2]["partner"] = json!(9));
    let v = m.validate(&bad).unwrap();
    assert!(!v.is_valid());
    assert_eq!(v.findings[0].kind, FindingKind::Rule);
    assert!(matches!(
        m.export(&bad, "image"),
        Err(ExportError::Invalid(_))
    ));
}
