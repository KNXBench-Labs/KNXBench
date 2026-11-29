//! WP-51.4 persistence acceptance: native reopen/Undo/Redo and session-only Save As.

use std::sync::Arc;

use axum::http::StatusCode;
use knx_core::function::{FunctionMember, FunctionMemberId};
use knx_core::{
    BuildingPart, BuildingPartId, BuildingPartType, ComObjectInstance, ComObjectInstanceId,
    CompletionStatus, DeviceId, Layer, Override, Project, Resolved, SourceRef, Text,
};
use knx_testsupport::zip_with_entries;
use serde_json::{json, Value};

use super::http_missing_names::{full_q9_project, request, state_with_project};

/// The full Q9 project plus a second building kind and fields the wizard must never touch.
fn project_with_excluded_fields() -> Project {
    let mut project = full_q9_project();
    let src = |id: &str| SourceRef {
        ets_id: id.into(),
        path: format!("/KNX/Project/{id}"),
    };
    project.installations[0].buildings.push(BuildingPart {
        id: BuildingPartId(2),
        source: src("BP-2"),
        name: " \t ".into(),
        kind: BuildingPartType::Floor,
        parent: None,
        number: None,
        default_line: None,
        completion: CompletionStatus::Undefined,
        children: vec![],
        devices: vec![],
    });
    project.installations[0].group_addresses[1].description = Some("keep GA description".into());
    {
        let device = project.devices.get_mut(DeviceId(1)).unwrap();
        device.description = Some("keep device description".into());
        device.product_ref = "M-0001_H-X_P-Y".into();
        device.program_ref = "M-0001_A-1".into();
        device.com_objects.push(ComObjectInstanceId(1));
    }
    project.devices.insert_com_object(ComObjectInstance {
        priority_edit: None,
        saved_instance_priority: Default::default(),
        id: ComObjectInstanceId(1),
        source: src("CO-1"),
        device: DeviceId(1),
        number: 0,
        text: Override::Value(Resolved {
            value: Text::Literal("keep ComObject text".into()),
            layer: Layer::Instance,
        }),
        description: Override::Empty,
        dpt: Override::Absent,
        flags: Default::default(),
        size: None,
        is_active: true,
        links: vec![],
        module_instance: None,
    });
    let function = &mut project.functions[0];
    function.details.description = Some("keep function description".into());
    function.members.push(FunctionMember {
        id: FunctionMemberId(1),
        source: src("GA-2"),
        group_address: knx_core::GroupAddressId(2),
        name: String::new(),
        role: Some("SwitchOnOff".into()),
    });
    project.ids = knx_core::project::IdAllocators::from_counts(1, 1, 1, 1, 1, 2, 2, 0, 0)
        .with_function_counts(1, 1);
    project
}

const APPLIED: [&str; 10] = [
    "Main Project",
    "Main Installation",
    "Living Room",
    "Ground Floor",
    "Area 1",
    "Line 1.1",
    "Switch Actuator",
    "Lighting",
    "Ceiling Light",
    "Room Lighting",
];

/// Sets every Q9 name on `p`; `names` order follows `APPLIED`.
fn set_names(p: &mut Project, names: [&str; 10]) {
    p.info.name = names[0].into();
    let inst = &mut p.installations[0];
    inst.name = names[1].into();
    inst.buildings[0].name = names[2].into();
    inst.buildings[1].name = names[3].into();
    inst.topology.areas[0].name = names[4].into();
    inst.topology.lines[0].name = names[5].into();
    inst.group_ranges[0].name = names[7].into();
    inst.group_addresses[0].name = names[8].into();
    p.functions[0].details.name = names[9].into();
    p.devices.get_mut(DeviceId(1)).unwrap().name = names[6].into();
}

fn originals(p: &Project) -> [String; 10] {
    let i = &p.installations[0];
    [
        p.info.name.clone(),
        i.name.clone(),
        i.buildings[0].name.clone(),
        i.buildings[1].name.clone(),
        i.topology.areas[0].name.clone(),
        i.topology.lines[0].name.clone(),
        p.devices.get(DeviceId(1)).unwrap().name.clone(),
        i.group_ranges[0].name.clone(),
        i.group_addresses[0].name.clone(),
        p.functions[0].details.name.clone(),
    ]
}

fn snapshot(state: &Arc<knx_server::AppState>) -> Project {
    state.project.lock().unwrap().clone().unwrap()
}

async fn reopen(
    dir: &std::path::Path,
    native: &std::path::Path,
) -> (Arc<knx_server::AppState>, axum::Router) {
    let state = Arc::new(knx_server::AppState::new(dir.to_path_buf()));
    let app = knx_server::app(state.clone(), None);
    let (status, opened) =
        request(&app, "POST", "/api/project/open", json!({"path": native})).await;
    assert_eq!(status, StatusCode::OK, "reopen: {opened}");
    (state, app)
}

async fn apply(app: &axum::Router, entries: Value) -> Value {
    let (status, scan) = request(app, "POST", "/api/missing-names/scan", json!({})).await;
    assert_eq!(status, StatusCode::OK, "scan: {scan}");
    let (status, preview) = request(
        app,
        "POST",
        "/api/missing-names/preview",
        json!({
            "serverIncarnation": scan["serverIncarnation"],
            "projectIncarnation": scan["projectIncarnation"],
            "snapshotRevision": scan["snapshotRevision"],
            "entries": entries
        }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "preview: {preview}");
    let (status, applied) = request(
        app,
        "POST",
        "/api/missing-names/apply",
        json!({"token": preview["token"], "confirmed": true}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "apply: {applied}");
    applied
}

#[tokio::test]
async fn native_knxdb_all_q9_names_survive_reopen_before_undo_then_undo_redo_reopen_exactly() {
    let (dir, state, app) = state_with_project(project_with_excluded_fields());
    let native = dir.path().join("q9-persist.knxdb");
    let (status, saved) = request(
        &app,
        "POST",
        "/api/project/save-as",
        json!({"path": native}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "save-as: {saved}");
    let before = snapshot(&state);
    let blank = originals(&before);

    let entries = json!([
        {"target": {"kind": "project"}, "name": APPLIED[0]},
        {"target": {"kind": "installation", "id": 0}, "name": APPLIED[1]},
        {"target": {"kind": "building_part", "id": 1}, "name": APPLIED[2]},
        {"target": {"kind": "building_part", "id": 2}, "name": APPLIED[3]},
        {"target": {"kind": "area", "id": 1}, "name": APPLIED[4]},
        {"target": {"kind": "line", "id": 1}, "name": APPLIED[5]},
        {"target": {"kind": "device", "id": 1}, "name": APPLIED[6]},
        {"target": {"kind": "group_range", "id": 1}, "name": APPLIED[7]},
        {"target": {"kind": "group_address", "id": 1}, "name": APPLIED[8]},
        {"target": {"kind": "function", "id": 1}, "name": APPLIED[9]}]);
    let applied = apply(&app, entries).await;
    assert_eq!(applied["persistence"], "native-working-history");
    assert_eq!(applied["changed"], true);

    // Reopen BEFORE Undo: every exact name persisted, nothing else changed.
    let mut expected = before.clone();
    set_names(&mut expected, APPLIED);
    let (state2, app2) = reopen(dir.path(), &native).await;
    let after = snapshot(&state2);
    assert_eq!(
        originals(&after).to_vec(),
        APPLIED.map(String::from).to_vec()
    );
    assert_eq!(after, expected, "only names may differ after reopen");
    assert_eq!(
        state2.command_stack.lock().unwrap().history_lengths(),
        (1, 0)
    );

    // Undo after reopen, save, reopen again: exact blank/whitespace names return.
    assert_eq!(
        request(&app2, "POST", "/api/undo", Value::Null).await.0,
        StatusCode::OK
    );
    assert_eq!(snapshot(&state2), before);
    let (status, saved) = request(&app2, "POST", "/api/project/save", Value::Null).await;
    assert_eq!(status, StatusCode::OK, "save: {saved}");
    let (state3, app3) = reopen(dir.path(), &native).await;
    let restored = snapshot(&state3);
    assert_eq!(originals(&restored).to_vec(), blank.to_vec());
    assert_eq!(
        restored, before,
        "undo restores exact originals, nothing else"
    );

    // Redo from the reopened working history re-applies the batch exactly.
    assert_eq!(
        request(&app3, "POST", "/api/redo", Value::Null).await.0,
        StatusCode::OK
    );
    assert_eq!(snapshot(&state3), expected);
    let (state4, _app4) = reopen(dir.path(), &native).await;
    assert_eq!(snapshot(&state4), expected, "redo is persisted too");
}

#[tokio::test]
async fn session_only_knxproj_apply_save_as_knxdb_reopen_keeps_names_and_knxproj_bytes() {
    let xml = r#"<KNX xmlns="http://knx.org/xml/project/23"><Project Id="P-0001"><Installations><Installation InstallationId="0"><GroupAddresses><GroupRanges><GroupRange Id="P-0001-0_GR-1" Name="" RangeStart="1" RangeEnd="2047"><GroupAddress Id="P-0001-0_GA-1" Address="1" Name=""/></GroupRange></GroupRanges></GroupAddresses></Installation></Installations></Project></KNX>"#;
    let info = r#"<KNX xmlns="http://knx.org/xml/project/23"><Project Id="P-0001"><ProjectInformation Name=""/></Project></KNX>"#;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("synthetic.knxproj");
    let original_bytes = zip_with_entries(&[
        ("P-0001.signature", b""),
        ("P-0001/0.xml", xml.as_bytes()),
        ("P-0001/Project.xml", info.as_bytes()),
    ]);
    std::fs::write(&path, &original_bytes).unwrap();
    let state = Arc::new(knx_server::AppState::new(dir.path().to_path_buf()));
    let app = knx_server::app(state.clone(), None);
    let (status, imported) = request(
        &app,
        "POST",
        "/api/project/import",
        json!({"path": path, "clientToken": "missing-names-save-as"}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "import: {imported}");
    let ga_id = snapshot(&state).installations[0].group_addresses[0].id.0;
    let range_id = snapshot(&state).installations[0].group_ranges[0].id.0;

    let applied = apply(
        &app,
        json!([
            {"target": {"kind": "project"}, "name": "Session Project"},
            {"target": {"kind": "group_range", "id": range_id}, "name": "Session Range"},
            {"target": {"kind": "group_address", "id": ga_id}, "name": "Session GA"}]),
    )
    .await;
    assert_eq!(applied["persistence"], "session-only");

    let native = dir.path().join("saved-as.knxdb");
    let (status, saved) = request(
        &app,
        "POST",
        "/api/project/save-as",
        json!({"path": native}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "save-as: {saved}");
    let in_session = snapshot(&state);

    let (state2, _app2) = reopen(dir.path(), &native).await;
    let reopened = snapshot(&state2);
    assert_eq!(reopened.info.name, "Session Project");
    assert_eq!(
        reopened.installations[0].group_ranges[0].name,
        "Session Range"
    );
    assert_eq!(
        reopened.installations[0].group_addresses[0].name,
        "Session GA"
    );
    assert_eq!(
        reopened, in_session,
        "Save As persists exactly the session state"
    );
    assert_eq!(std::fs::read(&path).unwrap(), original_bytes);
}

/// Durable fingerprint of a native file: generation, both stacks and the version list.
type Durable = (i64, Vec<Project>, Vec<Project>, Vec<(i64, String)>);

fn durable(native: &std::path::Path) -> Durable {
    let conn = knx_store::project_history::open_editor_store(native, false).unwrap();
    let h = knx_store::project_history::load_editor(&conn)
        .unwrap()
        .unwrap();
    let versions = knx_store::project_history::list_versions(&conn)
        .unwrap()
        .into_iter()
        .map(|v| (v.id, v.image_hash))
        .collect();
    (h.generation, h.undo, h.redo, versions)
}

fn body(scan: &Value, name: &str) -> Value {
    json!({
        "serverIncarnation": scan["serverIncarnation"],
        "projectIncarnation": scan["projectIncarnation"],
        "snapshotRevision": scan["snapshotRevision"],
        "entries": [{"target": {"kind": "project"}, "name": name}]
    })
}

fn area_body(scan: &Value, name: &str) -> Value {
    let mut b = body(scan, name);
    b["entries"] = json!([{"target": {"kind": "area", "id": 1}, "name": name}]);
    b
}

async fn scan_of(app: &axum::Router) -> Value {
    request(app, "POST", "/api/missing-names/scan", json!({}))
        .await
        .1
}

#[tokio::test]
async fn native_invalid_name_and_stale_refusals_leave_durable_history_unchanged() {
    let (dir, state, app) = state_with_project(full_q9_project());
    let native = dir.path().join("refusals.knxdb");
    let save = json!({"path": native});
    assert_eq!(
        request(&app, "POST", "/api/project/save-as", save).await.0,
        StatusCode::OK
    );
    // Old scan, kept to build a stale preview request later.
    let old_scan = scan_of(&app).await;
    apply(
        &app,
        json!([{"target": {"kind": "project"}, "name": "First"}]),
    )
    .await;
    let fingerprint = durable(&native);
    assert_eq!(fingerprint.1.len(), 1);
    let before = snapshot(&state);

    // Invalid name: refused at preview, nothing durable changes.
    let scan = scan_of(&app).await;
    let (status, refused) = request(
        &app,
        "POST",
        "/api/missing-names/preview",
        area_body(&scan, "  "),
    )
    .await;
    assert_eq!(refused["kind"], "missingNameInvalidName", "{refused}");
    assert_ne!(status, StatusCode::OK);
    assert_eq!(durable(&native), fingerprint);

    // Stale snapshot revision: refused at preview, nothing durable changes.
    let (status, stale) = request(
        &app,
        "POST",
        "/api/missing-names/preview",
        area_body(&old_scan, "Stale"),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{stale}");
    assert_eq!(stale["kind"], "missingNameStale", "{stale}");
    assert_eq!(durable(&native), fingerprint);
    assert_eq!(snapshot(&state), before);

    // Stale token at apply: preview, let another apply win, then the old token is refused.
    let scan = scan_of(&app).await;
    let (status, old_preview) = request(
        &app,
        "POST",
        "/api/missing-names/preview",
        area_body(&scan, "Loser"),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{old_preview}");
    apply(
        &app,
        json!([{"target": {"kind": "line", "id": 1}, "name": "Second"}]),
    )
    .await;
    let after_second = durable(&native);
    assert_eq!(after_second.1.len(), 2);
    let project_second = snapshot(&state);
    let (status, refused) = request(
        &app,
        "POST",
        "/api/missing-names/apply",
        json!({"token": old_preview["token"], "confirmed": true}),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    assert_eq!(refused["kind"], "missingNameStale", "{refused}");
    assert_eq!(durable(&native), after_second);
    assert_eq!(snapshot(&state), project_second);

    // A fresh preview and apply succeed and add exactly one durable history entry.
    apply(
        &app,
        json!([{"target": {"kind": "area", "id": 1}, "name": "Fresh"}]),
    )
    .await;
    let after_fresh = durable(&native);
    assert_eq!(after_fresh.1.len(), after_second.1.len() + 1);
    assert!(after_fresh.2.is_empty());
    let (state2, _) = reopen(dir.path(), &native).await;
    assert_eq!(snapshot(&state2), snapshot(&state));
}

#[tokio::test]
async fn native_external_write_between_preview_and_apply_refuses_and_keeps_external_edit() {
    let (dir, state, app) = state_with_project(full_q9_project());
    let native = dir.path().join("external.knxdb");
    let save = json!({"path": native});
    assert_eq!(
        request(&app, "POST", "/api/project/save-as", save).await.0,
        StatusCode::OK
    );
    let scan = scan_of(&app).await;
    let (status, preview) = request(
        &app,
        "POST",
        "/api/missing-names/preview",
        body(&scan, "Mine"),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{preview}");

    // A second server process-equivalent edits the same file durably.
    let (ext_state, ext_app) = reopen(dir.path(), &native).await;
    apply(
        &ext_app,
        json!([{"target": {"kind": "project"}, "name": "External"}]),
    )
    .await;
    let external = snapshot(&ext_state);
    let fingerprint = durable(&native);

    let before = snapshot(&state);
    let (status, conflict) = request(
        &app,
        "POST",
        "/api/missing-names/apply",
        json!({"token": preview["token"], "confirmed": true}),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{conflict}");
    assert_eq!(conflict["kind"], "missingNameStale");
    assert_eq!(snapshot(&state), before);
    assert_eq!(durable(&native), fingerprint);
    let (state3, _) = reopen(dir.path(), &native).await;
    assert_eq!(snapshot(&state3), external);
    assert_eq!(snapshot(&state3).info.name, "External");
}

#[tokio::test]
async fn native_failed_history_write_publishes_nothing_and_a_fresh_preview_recovers() {
    let (dir, state, app) = state_with_project(full_q9_project());
    let native = dir.path().join("failing.knxdb");
    let save = json!({"path": native});
    assert_eq!(
        request(&app, "POST", "/api/project/save-as", save).await.0,
        StatusCode::OK
    );
    apply(
        &app,
        json!([{"target": {"kind": "project"}, "name": "First"}]),
    )
    .await;
    let fingerprint = durable(&native);
    let good_bytes = std::fs::read(&native).unwrap();
    let scan = scan_of(&app).await;
    let (status, preview) = request(
        &app,
        "POST",
        "/api/missing-names/preview",
        area_body(&scan, "Doomed"),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{preview}");

    // The file stays writable but is no longer a usable history store, so the
    // durable write fails after the preview was confirmed.
    std::fs::write(&native, b"not a sqlite database").unwrap();
    let broken_bytes = std::fs::read(&native).unwrap();
    let before = snapshot(&state);
    let lengths = state.command_stack.lock().unwrap().history_lengths();
    let generation = *state.history_generation.lock().unwrap();
    let (status, failed) = request(
        &app,
        "POST",
        "/api/missing-names/apply",
        json!({"token": preview["token"], "confirmed": true}),
    )
    .await;
    assert!(!status.is_success(), "{status} {failed}");
    assert_ne!(
        status,
        StatusCode::CONFLICT,
        "not a stale refusal: {failed}"
    );
    assert_eq!(failed["kind"], "missingNamePersistenceFailed", "{failed}");
    assert_eq!(snapshot(&state), before);
    assert_eq!(
        state.command_stack.lock().unwrap().history_lengths(),
        lengths
    );
    assert_eq!(*state.history_generation.lock().unwrap(), generation);
    assert_eq!(std::fs::read(&native).unwrap(), broken_bytes);
    assert_eq!(
        scan_of(&app).await["snapshotRevision"],
        scan["snapshotRevision"]
    );

    // Once the file is healthy again, a fresh preview and apply add exactly one entry.
    std::fs::write(&native, &good_bytes).unwrap();
    assert_eq!(durable(&native), fingerprint);
    let scan = scan_of(&app).await;
    let (status, fresh) = request(
        &app,
        "POST",
        "/api/missing-names/preview",
        area_body(&scan, "Recovered"),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{fresh}");
    let (status, applied) = request(
        &app,
        "POST",
        "/api/missing-names/apply",
        json!({"token": fresh["token"], "confirmed": true}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{applied}");
    let after = durable(&native);
    assert_eq!(after.1.len(), fingerprint.1.len() + 1);
    let (reopened, _) = reopen(dir.path(), &native).await;
    assert_eq!(snapshot(&reopened), snapshot(&state));
}

/// Every `BuildingPartType`, in declaration order; IDs 1 (Room) and 2 (Floor) come from the base.
const EVERY_KIND: [BuildingPartType; 11] = [
    BuildingPartType::Room,
    BuildingPartType::Floor,
    BuildingPartType::Building,
    BuildingPartType::Corridor,
    BuildingPartType::DistributionBoard,
    BuildingPartType::BuildingPart,
    BuildingPartType::Stairway,
    BuildingPartType::RoomPart,
    BuildingPartType::Area,
    BuildingPartType::Ground,
    BuildingPartType::Segment,
];

/// The exclusion project plus one blank part per remaining kind and a blank-text ComObject.
fn project_with_every_building_kind() -> Project {
    let mut project = project_with_excluded_fields();
    for (index, kind) in EVERY_KIND.iter().enumerate().skip(2) {
        let id = index as u32 + 1;
        project.installations[0].buildings.push(BuildingPart {
            id: BuildingPartId(id),
            source: SourceRef {
                ets_id: format!("BP-{id}"),
                path: format!("/KNX/Project/BP-{id}"),
            },
            name: ["", " ", "\t"][index % 3].into(),
            kind: *kind,
            parent: None,
            number: None,
            default_line: None,
            completion: CompletionStatus::Undefined,
            children: vec![],
            devices: vec![],
        });
    }
    // Q9 excludes communication-object text: even a blank one is never a candidate.
    let mut blank_text = project
        .devices
        .com_object(ComObjectInstanceId(1))
        .unwrap()
        .clone();
    blank_text.id = ComObjectInstanceId(2);
    blank_text.number = 1;
    blank_text.source.ets_id = "CO-2".into();
    blank_text.text = Override::Value(Resolved {
        value: Text::Literal("  ".into()),
        layer: Layer::Instance,
    });
    project.devices.insert_com_object(blank_text);
    project
        .devices
        .get_mut(DeviceId(1))
        .unwrap()
        .com_objects
        .push(ComObjectInstanceId(2));
    project.ids = knx_core::project::IdAllocators::from_counts(1, 1, 1, 2, 1, 2, 11, 0, 0)
        .with_function_counts(1, 1);
    project
}

#[tokio::test]
async fn native_knxdb_every_building_kind_survives_reopen_undo_redo_and_exclusions_stay_exact() {
    let (dir, state, app) = state_with_project(project_with_every_building_kind());
    let native = dir.path().join("every-kind.knxdb");
    let (status, saved) = request(
        &app,
        "POST",
        "/api/project/save-as",
        json!({"path": native}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "save-as: {saved}");
    let before = snapshot(&state);

    // Only Q9 targets are candidates: no ComObject text, product data or member label.
    let scan = scan_of(&app).await;
    let mut targets: Vec<String> = scan["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["candidate"]["target"].to_string())
        .collect();
    targets.sort();
    let mut wanted: Vec<String> = [
        json!({"kind": "project"}),
        json!({"kind": "installation", "id": 0}),
        json!({"kind": "area", "id": 1}),
        json!({"kind": "line", "id": 1}),
        json!({"kind": "device", "id": 1}),
        json!({"kind": "group_range", "id": 1}),
        json!({"kind": "group_address", "id": 1}),
        json!({"kind": "function", "id": 1}),
    ]
    .into_iter()
    .chain((1..=11).map(|id| json!({"kind": "building_part", "id": id})))
    .map(|target| target.to_string())
    .collect();
    wanted.sort();
    assert_eq!(targets, wanted, "scan: {scan}");

    let mut entries = vec![
        json!({"target": {"kind": "project"}, "name": APPLIED[0]}),
        json!({"target": {"kind": "installation", "id": 0}, "name": APPLIED[1]}),
        json!({"target": {"kind": "area", "id": 1}, "name": APPLIED[4]}),
        json!({"target": {"kind": "line", "id": 1}, "name": APPLIED[5]}),
        json!({"target": {"kind": "device", "id": 1}, "name": APPLIED[6]}),
        json!({"target": {"kind": "group_range", "id": 1}, "name": APPLIED[7]}),
        json!({"target": {"kind": "group_address", "id": 1}, "name": APPLIED[8]}),
        json!({"target": {"kind": "function", "id": 1}, "name": APPLIED[9]}),
    ];
    let part_name = |kind: BuildingPartType| format!("Fictional {kind:?}");
    for (index, kind) in EVERY_KIND.iter().enumerate() {
        entries.push(json!({"target": {"kind": "building_part", "id": index + 1},
            "name": part_name(*kind)}));
    }
    let applied = apply(&app, Value::Array(entries)).await;
    assert_eq!(applied["persistence"], "native-working-history");

    let mut expected = before.clone();
    set_names(&mut expected, APPLIED);
    for part in &mut expected.installations[0].buildings {
        part.name = part_name(part.kind);
    }
    let kinds: Vec<_> = expected.installations[0]
        .buildings
        .iter()
        .map(|p| p.kind)
        .collect();
    assert_eq!(kinds, EVERY_KIND.to_vec(), "one part per kind");

    // Reopen before Undo: whole project equals the expectation, exclusions byte-for-byte.
    let (state2, app2) = reopen(dir.path(), &native).await;
    let after = snapshot(&state2);
    assert_eq!(after, expected, "only Q9 names may differ after reopen");
    for id in [1, 2] {
        assert_eq!(
            after
                .devices
                .com_object(ComObjectInstanceId(id))
                .unwrap()
                .text,
            before
                .devices
                .com_object(ComObjectInstanceId(id))
                .unwrap()
                .text
        );
    }
    let device = after.devices.get(DeviceId(1)).unwrap();
    assert_eq!(
        (device.product_ref.as_str(), device.program_ref.as_str()),
        ("M-0001_H-X_P-Y", "M-0001_A-1")
    );
    assert_eq!(after.functions[0].members, before.functions[0].members);

    // Undo after reopen, save, reopen: exact blank/whitespace originals return.
    assert_eq!(
        request(&app2, "POST", "/api/undo", Value::Null).await.0,
        StatusCode::OK
    );
    let (status, saved) = request(&app2, "POST", "/api/project/save", Value::Null).await;
    assert_eq!(status, StatusCode::OK, "save: {saved}");
    let (state3, app3) = reopen(dir.path(), &native).await;
    assert_eq!(
        snapshot(&state3),
        before,
        "undo restores exact originals, nothing else"
    );

    // Redo from the reopened working history, then reopen once more.
    assert_eq!(
        request(&app3, "POST", "/api/redo", Value::Null).await.0,
        StatusCode::OK
    );
    assert_eq!(snapshot(&state3), expected);
    let (state4, _app4) = reopen(dir.path(), &native).await;
    assert_eq!(snapshot(&state4), expected, "redo is persisted too");
}
