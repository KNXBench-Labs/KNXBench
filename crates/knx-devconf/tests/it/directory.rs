//! Object directories (ADR-0195): strict loading, keyed bindings, finding classes, format 1 intact.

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
        .filter(|f| f.kind != FindingKind::Warning)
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
        (0, 0, 1, 4)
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
    // Both set (a raw number and a key) is an error of the module's own rule.
    assert_eq!(
        one(Box::new(|v| v["bindings"][0]["object"] = json!(61))),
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
    let old: Vec<_> = v
        .findings
        .iter()
        .filter(|f| f.path == "/bindings/0/object_key")
        .collect();
    assert_eq!(old.len(), 1);
    assert_eq!(old[0].kind, FindingKind::Warning);
    assert!(old[0].message.contains("use \"demo.switch.cmd\""));
    // plus the dpt-none warning of demo.raw in binding 3
    assert_eq!(v.summary().warnings, 2);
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
        e.contains("/document: object_key members need requires_directory"),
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

fn dir_text() -> String {
    String::from_utf8(fixture("demo-objects.directory.json")).unwrap()
}

fn module_text() -> String {
    String::from_utf8(fixture("demo-keyed.devconf.json")).unwrap()
}

/// A compact entry with a unique 3-letter key and index, so that 4097 of them fit 256 KiB.
fn tiny_entry(i: usize) -> Value {
    let letter = |n: usize| (b'a' + (n % 26) as u8) as char;
    let key: String = [letter(i / 676), letter(i / 26), letter(i)]
        .iter()
        .collect();
    json!({"key": key, "index": i, "size_bits": 1, "dpt": "1", "title": "t"})
}

/// A directory of `n` compact entries, serialized without whitespace.
fn big_directory(n: usize) -> Vec<u8> {
    let mut big = dir_json();
    big["entries"] = (0..n).map(tiny_entry).collect();
    bytes(&big)
}

#[test]
fn adr_negative_cases_for_directories() {
    // The entry count is the limit that bites: 4097 compact entries stay below the byte limit.
    let over = big_directory(4097);
    assert!(over.len() < knx_devconf::MAX_MODULE_BYTES, "{}", over.len());
    let e = Directory::load(&over).unwrap_err().0;
    assert!(e.contains("1..4096 entries"), "{e}");
    // Exactly 4096 still load.
    let at = big_directory(4096);
    assert!(at.len() < knx_devconf::MAX_MODULE_BYTES);
    assert_eq!(
        Directory::load(&at).expect("4096 load").entries().len(),
        4096
    );
    // Zero entries are refused too.
    let e = directory_error(|v| v["entries"] = json!([]));
    assert!(e.contains("1..4096 entries"), "{e}");
    // Index outside 0..65535.
    for index in [-1, 65536] {
        let e = directory_error(|v| v["entries"][0]["index"] = json!(index));
        assert!(e.starts_with("/entries/0/index:"), "{index}: {e}");
    }
    // Titles: empty, control character, overlong; the same for the directory title.
    for title in [String::new(), "a\u{1}b".to_owned(), "x".repeat(81)] {
        let e = directory_error(|v| v["entries"][0]["title"] = json!(title));
        assert!(
            e.contains("/entries/0/title: title must be 1..80 printable"),
            "{e}"
        );
        let e = directory_error(|v| v["title"] = json!(title));
        assert!(e.contains("/title: must be 1..80 printable"), "{e}");
    }
    // deprecated_by must itself be a valid key.
    for bad in ["Bad", "", "-x"] {
        let e = directory_error(|v| v["entries"][0]["deprecated_by"] = json!(bad));
        assert!(
            e.contains("/entries/0/deprecated_by: not a valid key"),
            "{bad}: {e}"
        );
    }
    // `-0` where integers are expected.
    for (from, to) in [
        ("\"size_bits\": 1,", "\"size_bits\": -0,"),
        ("\"format_version\": 1", "\"format_version\": -0"),
    ] {
        let e = Directory::load(dir_text().replacen(from, to, 1).as_bytes())
            .unwrap_err()
            .0;
        assert!(e.contains("numbers must be integers"), "{from}: {e}");
    }
}

#[test]
fn adr_negative_cases_for_module_format() {
    for version in [0, 3] {
        let e = v2_package(|p| p["format_version"] = json!(version)).unwrap_err();
        assert!(e.contains("format_version"), "{version}: {e}");
    }
    let e = Module::load(
        module_text()
            .replacen("\"format_version\": 2", "\"format_version\": -0", 1)
            .as_bytes(),
    )
    .unwrap_err()
    .0;
    assert!(e.contains("numbers must be integers"), "{e}");
    let dup = module_text().replacen(
        "\"version_range\":",
        "\"version_range\": \">=1.0.0 <2.0.0\", \"version_range\":",
        1,
    );
    let e = Module::load(dup.as_bytes()).unwrap_err().0;
    assert!(e.contains("duplicate"), "{e}");
}

/// A module with a second pair `feedback_object` / `feedback_object_key` per binding.
fn feedback_module() -> Module {
    let mut p: Value = serde_json::from_slice(&fixture("demo-keyed.devconf.json")).unwrap();
    let cols = &mut p["document"]["members"]["bindings"]["row"]["members"];
    cols["feedback_object"] = json!({ "type": "int", "min": -1, "max": 65535 });
    cols["feedback_object_key"] = json!({ "type": "object_key" });
    Module::load(&bytes(&p)).expect("feedback module loads")
}

fn feedback_doc(edit: impl FnOnce(&mut Value)) -> Vec<u8> {
    keyed_doc(|v| {
        for b in v["bindings"].as_array_mut().unwrap() {
            b["feedback_object"] = json!(-1);
            b["feedback_object_key"] = json!("");
        }
        edit(v);
    })
}

#[test]
fn feedback_object_key_resolves_misses_and_hints() {
    let (m, d) = (feedback_module(), dir());
    let ok = feedback_doc(|v| v["bindings"][0]["feedback_object_key"] = json!("demo.switch.state"));
    let v = m.validate_with(&ok, Some(&d)).unwrap();
    assert!(v.is_valid(), "{v:?}");
    assert_eq!(v.summary().resolved, 5);
    let miss = feedback_doc(|v| v["bindings"][1]["feedback_object_key"] = json!("demo.ghost"));
    let v = m.validate_with(&miss, Some(&d)).unwrap();
    let hit: Vec<_> = v
        .findings
        .iter()
        .filter(|f| f.kind == FindingKind::Unresolved)
        .collect();
    assert_eq!(hit.len(), 1);
    assert_eq!(hit[0].path, "/bindings/1/feedback_object_key");
    // Without a directory the key is unresolved, with the reason.
    let v = m.validate(&ok).unwrap();
    assert!(v
        .findings
        .iter()
        .any(|f| f.path == "/bindings/0/feedback_object_key"
            && f.message.contains("no directory given")));
    // A raw feedback number that is a directory index gets the hint on feedback_object.
    let raw = feedback_doc(|v| v["bindings"][0]["feedback_object"] = json!(61));
    let v = m.validate_with(&raw, Some(&d)).unwrap();
    let hint: Vec<_> = v
        .findings
        .iter()
        .filter(|f| f.message.starts_with("rawNumberHasKey"))
        .collect();
    assert_eq!(hint.len(), 1);
    assert_eq!(hint[0].path, "/bindings/0/feedback_object");
    assert!(hint[0].message.contains("\"demo.switch.state\""));
}

#[test]
fn a_raw_number_with_a_key_is_a_warning_and_never_rewritten() {
    let (m, d) = (keyed(), dir());
    let doc = keyed_doc(|v| {
        v["bindings"][0]["object"] = json!(60);
        v["bindings"][0]["object_key"] = json!("");
    });
    let v = m.validate_with(&doc, Some(&d)).unwrap();
    assert!(v.is_valid(), "{v:?}");
    let hint: Vec<_> = v
        .findings
        .iter()
        .filter(|f| f.message.starts_with("rawNumberHasKey"))
        .collect();
    assert_eq!(hint.len(), 1);
    assert_eq!(hint[0].kind, FindingKind::Warning);
    assert_eq!(hint[0].path, "/bindings/0/object");
    assert!(hint[0].message.contains("\"demo.switch.cmd\""));
    // A number without a directory entry, and no directory at all: no hint.
    let none = keyed_doc(|v| {
        v["bindings"][0]["object"] = json!(200);
        v["bindings"][0]["object_key"] = json!("");
    });
    let v = m.validate_with(&none, Some(&d)).unwrap();
    assert!(!v
        .findings
        .iter()
        .any(|f| f.message.starts_with("rawNumberHasKey")));
    let v = m.validate(&doc).unwrap();
    assert!(!v
        .findings
        .iter()
        .any(|f| f.message.starts_with("rawNumberHasKey")));
    // The export still uses the raw number, bytes unchanged by validation.
    assert!(m.export_with(&doc, "table", Some(&d)).is_ok());
}

#[test]
fn the_findings_cap_is_shared_and_counts_every_class() {
    let mut p: Value = serde_json::from_slice(&fixture("demo-keyed.devconf.json")).unwrap();
    p["max_document_bytes"] = json!(262144);
    p["document"]["members"]["bindings"]["max_rows"] = json!(2000);
    p["document"]["members"]["bindings"]["row"]["members"]["id"]["max"] = json!(65535);
    let m = Module::load(&bytes(&p)).expect("big module loads");
    let d = dir();
    let rows: Vec<Value> = (0..1400)
        .map(|i| {
            let key = if i % 2 == 0 { "demo.ghost" } else { "demo.switch.old" };
            json!({"id": i, "kind": "command", "bits": 1, "dpt": "1.001", "object": -1, "object_key": key})
        })
        .collect();
    let doc = bytes(&json!({ "bindings": rows }));
    let v = m.validate_with(&doc, Some(&d)).unwrap();
    assert!(v.is_valid());
    assert_eq!(v.findings.len(), knx_devconf::MAX_FINDINGS);
    let s = v.summary();
    assert_eq!(
        (s.invalid, s.unresolved, s.warnings, s.resolved),
        (0, 700, 700, 700)
    );
}

#[test]
fn raw_number_hint_at_the_document_root_and_never_beside_a_key() {
    let mut p: Value = serde_json::from_slice(&fixture("demo-keyed.devconf.json")).unwrap();
    let root = &mut p["document"]["members"];
    root["fb"] = json!({ "type": "int", "min": -1, "max": 65535 });
    root["fb_key"] = json!({ "type": "object_key" });
    let m = Module::load(&bytes(&p)).expect("root module loads");
    let d = dir();
    let doc = |name: i64, key: &str| {
        keyed_doc(|v| {
            v["fb"] = json!(name);
            v["fb_key"] = json!(key);
        })
    };
    let hints = |bytes: &[u8]| {
        m.validate_with(bytes, Some(&d))
            .unwrap()
            .findings
            .into_iter()
            .filter(|f| f.message.starts_with("rawNumberHasKey"))
            .collect::<Vec<_>>()
    };
    let hit = hints(&doc(60, ""));
    assert_eq!(hit.len(), 1);
    assert_eq!(hit[0].path, "/fb");
    // A set key beside a raw number gives no hint.
    assert!(hints(&doc(60, "demo.switch.cmd")).is_empty());
    // The keyed row with both set (one-binding fails) also gives no hint.
    let both = keyed_doc(|v| v["bindings"][0]["object"] = json!(61));
    let v = m.validate_with(&both, Some(&d)).unwrap();
    assert!(!v
        .findings
        .iter()
        .any(|f| f.message.starts_with("rawNumberHasKey")));
}

#[test]
fn the_findings_cap_holds_for_invalid_findings_alone() {
    let mut p: Value = serde_json::from_slice(&fixture("demo-keyed.devconf.json")).unwrap();
    p["max_document_bytes"] = json!(262144);
    p["document"]["members"]["bindings"]["max_rows"] = json!(2000);
    p["document"]["members"]["bindings"]["row"]["members"]["id"]["max"] = json!(65535);
    let m = Module::load(&bytes(&p)).expect("big module loads");
    let rows: Vec<Value> = (0..1400)
        .map(|i| json!({"id": i, "kind": "command", "bits": 1, "dpt": "1.001", "object": -1, "object_key": ""}))
        .collect();
    let v = m
        .validate_with(&bytes(&json!({ "bindings": rows })), Some(&dir()))
        .unwrap();
    assert!(!v.is_valid());
    assert_eq!(v.findings.len(), knx_devconf::MAX_FINDINGS);
    assert_eq!(v.omitted, 400);
    let s = v.summary();
    assert_eq!((s.invalid, s.unresolved, s.warnings), (1400, 0, 0));
}
