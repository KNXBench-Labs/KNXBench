//! Regression: schema-23 root Folder/Channel .knxproj import drives saved-folder placement.
use knx_app::com_object_folders::{
    saved_folders, FolderInput, SavedFolder, TreeNodeKind, TreeNodeRef,
};
use knx_app::saved_folder_currency::{saved_tree_currency, CurrencyInput, SavedTreeCurrency};
use knx_etsproj::opaque::OpaqueKind;
use knx_etsproj::report::Severity;

const PROJECT_23: &str = "http://knx.org/xml/project/23";
const SOURCE_PATH: &str = "P-0001/0.xml";
const DEVICE_ID: &str = "P-0001-0_DI-1";

/// Root Folder PB-1 declared before Channel CH-1; no root @GroupObjectInstances, no Node/@Text.
fn schema23_tree(folder_objects: &str, channel_objects: &str) -> String {
    format!(
        concat!(
            r#"<GroupObjectTree><Nodes>"#,
            r#"<Node Type="Folder" RefId="PB-1" GroupObjectInstances="{folder_objects}"/>"#,
            r#"<Node Type="Channel" RefId="CH-1" GroupObjectInstances="{channel_objects}"/>"#,
            r#"</Nodes></GroupObjectTree>"#
        ),
        folder_objects = folder_objects,
        channel_objects = channel_objects,
    )
}

/// State A represents the override-only reference O-2_R-2 through a bare
/// `ComObjectInstanceRef` (RefId alone): the schema >=21 mapper keeps it
/// out of the domain (tree membership is the object list, ADR-0014) and reports
/// only a warning, while the raw member keeps its bytes.
fn topology_xml(tree: &str, o2_ref: bool) -> String {
    let o2_refs = if o2_ref {
        r#"<ComObjectInstanceRefs><ComObjectInstanceRef RefId="O-2_R-2"/></ComObjectInstanceRefs>"#
    } else {
        ""
    };
    format!(
        r#"<KNX xmlns="{PROJECT_23}"><Project Id="P-0001"><Installations><Installation InstallationId="0"><Topology><Area Id="P-0001-0_A-1" Address="1"><Line Id="P-0001-0_L-1" Address="1"><Segment Id="P-0001-0_S-1" Number="1"><DeviceInstance Id="{DEVICE_ID}" Address="1" ProductRefId="M-0001_P-1" Hardware2ProgramRefId="M-0001_H-1_HP-1">{o2_refs}{tree}</DeviceInstance></Segment></Line></Area></Topology><GroupAddresses><GroupRanges><GroupRange Id="P-0001-0_GR-1" RangeStart="0" RangeEnd="65535"><GroupAddress Id="P-0001-0_GA-1" Address="1"/></GroupRange></GroupRanges></GroupAddresses></Installation></Installations></Project></KNX>"#
    )
}

fn knxproj(tree: &str, o2_ref: bool) -> Vec<u8> {
    let info = format!(
        r#"<KNX xmlns="{PROJECT_23}"><Project Id="P-0001"><ProjectInformation Name="Fictional schema-23 folders"/></Project></KNX>"#
    );
    knx_testsupport::zip_with_entries(&[
        ("P-0001.signature", b""),
        (SOURCE_PATH, topology_xml(tree, o2_ref).as_bytes()),
        ("P-0001/project.xml", info.as_bytes()),
    ])
}

fn folder_pb1() -> SavedFolder {
    SavedFolder::Folder {
        path: vec![TreeNodeRef {
            kind: TreeNodeKind::Folder,
            ref_id: "PB-1".into(),
            text: None,
        }],
    }
}

/// Part (1): knx-etsproj import diagnostics, explicit active-id set, verbatim retention.
fn assert_import(tree: &str, o2_ref: bool, expected_active: &[(&str, bool)]) {
    let outcome =
        knx_etsproj::import_knxproj_bytes(knxproj(tree, o2_ref), "synthetic.knxproj").unwrap();
    let unknown_tree: Vec<_> = outcome
        .report
        .unknown
        .iter()
        .filter(|u| {
            matches!(u.name.as_str(), "GroupObjectTree" | "Nodes" | "Node")
                || u.xpath.contains("GroupObjectTree")
        })
        .collect();
    assert!(
        unknown_tree.is_empty(),
        "unknown tree diagnostics: {unknown_tree:?}"
    );
    assert_eq!(
        outcome.report.error_count(),
        0,
        "import errors: {:?}",
        outcome.report.errors
    );
    assert!(
        outcome
            .report
            .unsupported
            .iter()
            .all(|s| !s.what.contains("GroupObjectTree")),
        "unsupported tree diagnostics: {:?}",
        outcome.report.unsupported
    );
    // Explicit active-id set over every domain object, order-insensitive.
    let mut active: Vec<(&str, bool)> = outcome
        .project
        .devices
        .com_objects()
        .map(|o| (o.source.ets_id.as_str(), o.is_active))
        .collect();
    active.sort_unstable();
    let mut expected: Vec<(&str, bool)> = expected_active.to_vec();
    expected.sort_unstable();
    assert_eq!(active, expected, "explicit active-id set");
    // Preserved raw XML: exact source member bytes plus verbatim retained tree.
    let member = outcome
        .opaque
        .iter()
        .find(|e| {
            e.kind == OpaqueKind::ContainerEntry
                && e.source_path == SOURCE_PATH
                && e.xpath.is_empty()
        })
        .expect("retained source member");
    assert_eq!(member.bytes, topology_xml(tree, o2_ref).as_bytes());
    let tree_entry = outcome
        .opaque
        .iter()
        .find(|e| e.kind == OpaqueKind::RetainedElement && e.name == "GroupObjectTree")
        .expect("retained GroupObjectTree");
    assert_eq!(tree_entry.source_path, SOURCE_PATH);
    assert!(
        tree_entry.xpath.ends_with(&format!(
            "/DeviceInstance[@Id='{DEVICE_ID}']/GroupObjectTree"
        )),
        "tree xpath: {}",
        tree_entry.xpath
    );
    assert_eq!(
        tree_entry.bytes,
        tree.as_bytes(),
        "tree not retained verbatim"
    );
    if o2_ref {
        let warnings: Vec<_> = outcome
            .report
            .errors
            .iter()
            .filter(|e| e.detail.contains("UnmappedObjectOverride"))
            .collect();
        assert_eq!(warnings.len(), 1, "the bare O-2_R-2 override: {warnings:?}");
        assert_eq!(warnings[0].severity, Severity::Warning);
        assert!(warnings[0].detail.contains("O-2_R-2"));
    }
}

/// Part (2): real .knxproj import into a temporary store, save/reopen, placement, currency.
fn assert_placement(tree: &str, o2_ref: bool, expected: &[(&str, SavedFolder)]) {
    let dir = tempfile::tempdir().unwrap();
    let native = dir.path().join("schema23.knxdb");
    let conn = knx_store::open_and_migrate(&native).unwrap();
    let imported = knx_app::import_ets_project_bytes(
        knxproj(tree, o2_ref),
        "synthetic.knxproj",
        &conn,
        Default::default(),
    )
    .unwrap();
    let opaque_before = knx_store::load_opaque(&conn).unwrap();
    knx_store::save_project(&conn, &imported.project).unwrap();
    drop(conn);
    let conn = knx_store::open_existing_and_migrate(&native).unwrap();
    let project = knx_store::load_project(&conn).unwrap();
    assert_eq!(project, imported.project, "model survives save/reopen");
    let opaque = knx_store::load_opaque(&conn).unwrap();
    assert_eq!(opaque, opaque_before, "opaque bytes survive save/reopen");
    let device = project.devices.iter().next().unwrap().id;
    let input = FolderInput::collect(&project, device).unwrap();
    let placed = saved_folders(&input, &opaque);
    // Resolution by source identity, robust to object ordering.
    let by_source = |ets_id: &str| {
        placed
            .iter()
            .find(|(id, _)| project.devices.com_object(**id).unwrap().source.ets_id == ets_id)
            .map(|(_, folder)| folder.clone())
    };
    for (ets_id, want) in expected {
        assert_eq!(by_source(ets_id), Some(want.clone()), "{ets_id} placement");
    }
    assert_eq!(placed.len(), expected.len(), "no extra placed objects");
    let currency_input = CurrencyInput::collect(&project, device).unwrap();
    assert_eq!(
        saved_tree_currency(currency_input, &opaque),
        SavedTreeCurrency::Unchanged
    );
}

#[test]
fn state_a_override_only_reference_absent_from_the_root_folder() {
    // State A is an independent static fixture (ID set disjoint from state B,
    // not a transition): O-1_R-1 unconditionally in the Folder, O-3_R-3 in
    // the Channel. O-2_R-2 is absent from the saved tree and exists only as a
    // bare ComObjectInstanceRef, so it produces a warning and no domain object
    // and is not in the active set.
    let tree = schema23_tree("O-1_R-1", "O-3_R-3");
    assert_import(&tree, true, &[("O-1_R-1", true), ("O-3_R-3", true)]);
    assert_placement(
        &tree,
        true,
        &[
            ("O-1_R-1", folder_pb1()),
            ("O-3_R-3", SavedFolder::NoFolder),
        ],
    );
}

#[test]
fn state_b_active_objects_listed_in_the_root_folder() {
    // State B is an independent static fixture with a different ID set, not a
    // transition from state A: O-4_R-4 and O-5_R-5 both listed in the Folder,
    // O-6_R-6 in the Channel.
    let tree = schema23_tree("O-4_R-4 O-5_R-5", "O-6_R-6");
    assert_import(
        &tree,
        false,
        &[("O-4_R-4", true), ("O-5_R-5", true), ("O-6_R-6", true)],
    );
    assert_placement(
        &tree,
        false,
        &[
            ("O-4_R-4", folder_pb1()),
            ("O-5_R-5", folder_pb1()),
            ("O-6_R-6", SavedFolder::NoFolder),
        ],
    );
}
