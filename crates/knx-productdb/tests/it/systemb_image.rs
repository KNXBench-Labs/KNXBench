//! System-B (07B0h) offline image: relative segment, generated tables, refusals.
//!
//! Synthetic fixture only; expected octets are written out by hand.

use std::collections::BTreeMap;

use knx_core::commissioning::group_tables::TableLink;
use knx_core::{GroupAddress, IndividualAddress};
use knx_productdb::image::{
    build_download_image, build_system_b_image, AssociationFormat, ImageError, ImageRequest,
};

const ID: &str = "M-0002_A-0003-01-0000";

/// RS: 8 octets, Data/Mask cover only 4 (octet 1 masked). P at octet 5
/// (default 7), PV a visible and PI an invisible property parameter.
/// Objects 2 (1 bit, C W) and 4 (2 octets, C R T) are active; 1 and 3 do not exist.
fn program(options: &str, property_access: &str) -> String {
    format!(
        r#"<KNX xmlns="http://knx.org/xml/project/20"><ManufacturerData><Manufacturer RefId="M-0002"><ApplicationPrograms>
<ApplicationProgram Id="{ID}" Name="SystemB" ApplicationNumber="3" ApplicationVersion="1" MaskVersion="MV-07B0" LoadProcedureStyle="MergedProcedure"><Static>
<Code><RelativeSegment Id="RS" Offset="0" Size="8" LoadStateMachine="4"><Data>AQIDBA==</Data><Mask>/wD//w==</Mask></RelativeSegment></Code>
<ParameterTypes><ParameterType Id="PT" Name="n"><TypeNumber SizeInBit="8" Type="unsignedInt" minInclusive="0" maxInclusive="255" /></ParameterType></ParameterTypes>
<Parameters>
<Parameter Id="P" Name="p" ParameterType="PT" Value="7"><Memory CodeSegment="RS" Offset="5" BitOffset="0" /></Parameter>
<Parameter Id="PI" Name="hw" ParameterType="PT" Access="{property_access}" Value="0"><Property ObjectIndex="0" PropertyId="78" Offset="0" BitOffset="0" /></Parameter>
</Parameters>
<ParameterRefs><ParameterRef Id="P_R" RefId="P" /><ParameterRef Id="PI_R" RefId="PI" /></ParameterRefs>
<ComObjectTable>
<ComObject Id="O-2" Name="a" Text="a" Number="2" FunctionText="" ObjectSize="1 Bit" ReadFlag="Disabled" WriteFlag="Enabled" CommunicationFlag="Enabled" TransmitFlag="Disabled" UpdateFlag="Disabled" ReadOnInitFlag="Disabled" />
<ComObject Id="O-4" Name="b" Text="b" Number="4" FunctionText="" ObjectSize="2 Bytes" ReadFlag="Enabled" WriteFlag="Disabled" CommunicationFlag="Enabled" TransmitFlag="Enabled" UpdateFlag="Disabled" ReadOnInitFlag="Enabled" />
</ComObjectTable>
<ComObjectRefs><ComObjectRef Id="O-2_R" RefId="O-2" /><ComObjectRef Id="O-4_R" RefId="O-4" /></ComObjectRefs>
<AddressTable MaxEntries="4" /><AssociationTable MaxEntries="4" />
<Options {options} />
</Static><Dynamic><ChannelIndependentBlock><ParameterBlock Id="PB" Name="b">
<ParameterRefRef RefId="P_R" /><ParameterRefRef RefId="PI_R" /><ComObjectRefRef RefId="O-2_R" /><ComObjectRefRef RefId="O-4_R" />
</ParameterBlock></ChannelIndependentBlock></Dynamic>
</ApplicationProgram></ApplicationPrograms></Manufacturer></ManufacturerData></KNX>"#
    )
}

fn fixture(xml: &str) -> (tempfile::TempDir, knx_productdb::Connection, ImageRequest) {
    let dir = tempfile::tempdir().unwrap();
    let conn = knx_productdb::open_and_migrate(&dir.path().join("products.sqlite")).unwrap();
    knx_productdb::ingest_file(&conn, "synthetic.xml", xml.as_bytes()).unwrap();
    let link = |object, raw, sending| TableLink {
        object,
        group_address: GroupAddress::from_raw(raw),
        sending,
    };
    let request = ImageRequest {
        program_id: ID.into(),
        individual_address: IndividualAddress::from_raw(0x1102),
        values: BTreeMap::new(),
        links: vec![
            link(4, 0x0801, true),
            link(2, 0x0800, true),
            link(4, 0x0800, false),
        ],
        flag_overrides: BTreeMap::new(),
        priority_statements: BTreeMap::new(),
        module_instances: Vec::new(),
    };
    (dir, conn, request)
}

fn default_program() -> String {
    program(r#"DownloadInvisibleParameters="None""#, "None")
}

#[test]
fn builds_relative_segment_and_all_three_tables() {
    let (_dir, conn, request) = fixture(&default_program());
    let built = build_system_b_image(&conn, &request, AssociationFormat::Format1).unwrap();
    let segment = built.image.segment("RS").unwrap();
    // Short Data padded with Fill 0; P's default at octet 5.
    assert_eq!(
        (segment.address, &segment.octets[..]),
        (0, &[1, 2, 3, 4, 0, 7, 0, 0][..])
    );
    assert_eq!(
        segment.mask.as_deref(),
        Some(&[0xFF, 0, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF][..])
    );
    assert_eq!(built.tables.address, [0, 2, 0x08, 0x00, 0x08, 0x01]);
    // Sender first per ASAP: (TSAP 1 → 2), (TSAP 2 → 4), (TSAP 1 → 4).
    assert_eq!(
        built.tables.association,
        [0, 3, 0, 1, 0, 2, 0, 2, 0, 4, 0, 1, 0, 4]
    );
    // ASAP = Number; 1 and 3 disabled. 2: C W low, 1 bit. 4: C R T init low, 2 octets.
    assert_eq!(built.tables.objects, [0, 4, 0, 0, 0x17, 0, 0, 0, 0x6F, 8]);
    let rules: Vec<_> = built.image.inferences.iter().map(|i| i.rule).collect();
    assert_eq!(
        rules,
        [
            "systemb-source-image",
            "systemb-invisible-property-skipped",
            "systemb-object-table-span"
        ]
    );
}

#[test]
fn format0_narrows_the_association_rows() {
    let (_dir, conn, request) = fixture(&default_program());
    let built = build_system_b_image(&conn, &request, AssociationFormat::Format0).unwrap();
    assert_eq!(built.tables.association, [0, 3, 1, 2, 2, 4, 1, 4]);
}

#[test]
fn a_parameter_value_lands_past_the_shipped_data() {
    let (_dir, conn, mut request) = fixture(&default_program());
    request.values.insert("P_R".into(), "200".into());
    let built = build_system_b_image(&conn, &request, AssociationFormat::Format1).unwrap();
    assert_eq!(built.image.segment("RS").unwrap().octets[5], 200);
}

fn refusal(xml: &str) -> String {
    let (_dir, conn, request) = fixture(xml);
    match build_system_b_image(&conn, &request, AssociationFormat::Format1) {
        Err(ImageError::Unsupported { what }) => what,
        other => panic!("expected a refusal, got {other:?}"),
    }
}

#[test]
fn visible_property_parameters_and_other_policies_refuse() {
    assert!(refusal(&program(
        r#"DownloadInvisibleParameters="None""#,
        "ReadWrite"
    ))
    .contains("Property"));
    let background = refusal(&program(
        r#"DownloadInvisibleParameters="Background""#,
        "None",
    ));
    assert!(
        background.contains("DownloadInvisibleParameters"),
        "{background}"
    );
}

#[test]
fn an_object_past_255_is_linked_with_its_full_number() {
    let xml = default_program().replace(r#"Number="4""#, r#"Number="300""#);
    let (_dir, conn, mut request) = fixture(&xml);
    for link in &mut request.links {
        if link.object == 4 {
            link.object = 300;
        }
    }
    let built = build_system_b_image(&conn, &request, AssociationFormat::Format1).unwrap();
    // Sender first per ASAP: (TSAP 1 → 2), (TSAP 2 → 300), (TSAP 1 → 300).
    assert_eq!(
        built.tables.association,
        [0, 3, 0, 1, 0, 2, 0, 2, 0x01, 0x2C, 0, 1, 0x01, 0x2C]
    );
    // 300 descriptors after the count; object 300's is the last.
    assert_eq!(built.tables.objects[..2], [0x01, 0x2C]);
    assert_eq!(built.tables.objects[600..], [0x6F, 8]);
}

#[test]
fn a_float_parameter_is_written_as_big_endian_binary32() {
    let float = r#"<ParameterType Id="PF" Name="f"><TypeFloat Encoding="IEEE-754 Single" minInclusive="0" maxInclusive="25.5" /></ParameterType></ParameterTypes>"#;
    let parameter = r#"<Parameter Id="F" Name="f" ParameterType="PF" Value="2.000000000000000E-001"><Memory CodeSegment="RS" Offset="8" BitOffset="0" /></Parameter></Parameters>"#;
    let xml = default_program()
        .replace(r#"Size="8""#, r#"Size="12""#)
        .replacen("</ParameterTypes>", float, 1)
        .replacen("</Parameters>", parameter, 1)
        .replace(
            r#"<ParameterRef Id="P_R" RefId="P" />"#,
            r#"<ParameterRef Id="P_R" RefId="P" /><ParameterRef Id="F_R" RefId="F" />"#,
        )
        .replace(
            r#"<ParameterRefRef RefId="P_R" />"#,
            r#"<ParameterRefRef RefId="P_R" /><ParameterRefRef RefId="F_R" />"#,
        );
    let (_dir, conn, request) = fixture(&xml);
    let built = build_system_b_image(&conn, &request, AssociationFormat::Format1).unwrap();
    assert_eq!(
        built.image.segment("RS").unwrap().octets[8..12],
        [0x3E, 0x4C, 0xCC, 0xCD]
    );
    assert!(built
        .image
        .inferences
        .iter()
        .any(|i| i.rule == "systemb-float-as-memory"));
}

#[test]
fn a_high_priority_object_is_written_as_normal() {
    let xml = default_program().replace(r#"Number="4""#, r#"Number="4" Priority="High""#);
    let (_dir, conn, request) = fixture(&xml);
    let built = build_system_b_image(&conn, &request, AssociationFormat::Format1).unwrap();
    // Object 4's config octet: priority bits 11b (low) become 01b (normal).
    assert_eq!(built.tables.objects, [0, 4, 0, 0, 0x17, 0, 0, 0, 0x6D, 8]);
    assert!(built
        .image
        .inferences
        .iter()
        .any(|i| i.rule == "systemb-high-is-normal"));
}

#[test]
fn legacy_patch_always_on_an_active_parameter_writes_its_value() {
    let flagged = default_program().replace(
        r#"Id="P" Name="p""#,
        r#"Id="P" Name="p" LegacyPatchAlways="true""#,
    );
    let (_dir, conn, mut request) = fixture(&flagged);
    request.values.insert("P_R".into(), "200".into());
    let built = build_system_b_image(&conn, &request, AssociationFormat::Format1).unwrap();
    assert_eq!(built.image.segment("RS").unwrap().octets[5], 200);
}

#[test]
fn legacy_patch_always_on_an_inactive_parameter_refuses() {
    let hidden = r#"<Parameter Id="Q" Name="q" ParameterType="PT" Value="9" LegacyPatchAlways="true"><Memory CodeSegment="RS" Offset="6" BitOffset="0" /></Parameter></Parameters>"#;
    let xml = default_program().replacen("</Parameters>", hidden, 1);
    assert_eq!(
        refusal(&xml),
        "SystemB LegacyPatchAlways on Q, inactive or in a module, \
         requires a separate source interpretation"
    );
}

#[test]
fn a_link_to_an_inactive_object_refuses() {
    let (_dir, conn, mut request) = fixture(&default_program());
    request.links.push(TableLink {
        object: 3,
        group_address: GroupAddress::from_raw(0x0802),
        sending: true,
    });
    let result = build_system_b_image(&conn, &request, AssociationFormat::Format1);
    assert!(
        matches!(result, Err(ImageError::InactiveObject { object: 3 })),
        "{result:?}"
    );
}

#[test]
fn the_memory_builders_still_refuse_relative_segments() {
    let (_dir, conn, request) = fixture(&default_program());
    let what = match build_download_image(&conn, &request) {
        Err(ImageError::Unsupported { what }) => what,
        other => panic!("expected a refusal, got {other:?}"),
    };
    assert!(what.contains("relative"), "{what}");
}

/// Two static instances of `MD-1`, whose object (local 1) takes its base from
/// argument `A-1`; a module `choose` no value matches and a `Button` decide nothing.
fn module_program(second_base: &str) -> String {
    default_program()
        .replace(
            "<AddressTable",
            &format!(
                r#"<ModuleDefs><ModuleDef Id="{ID}_MD-1" Name="ch"><Arguments><Argument Id="{ID}_MD-1_A-1" Name="B" /></Arguments><Static>
<Parameters><Parameter Id="{ID}_MD-1_P-1" Name="mp" ParameterType="PT" Value="0" /></Parameters>
<ParameterRefs><ParameterRef Id="{ID}_MD-1_P-1_R-1" RefId="{ID}_MD-1_P-1" /></ParameterRefs>
<ComObjects><ComObject Id="{ID}_MD-1_O-2-1" Name="m" Text="m" Number="1" BaseNumber="{ID}_MD-1_A-1" FunctionText="" ObjectSize="1 Bit" ReadFlag="Disabled" WriteFlag="Enabled" CommunicationFlag="Enabled" TransmitFlag="Disabled" UpdateFlag="Disabled" ReadOnInitFlag="Disabled" /></ComObjects>
<ComObjectRefs><ComObjectRef Id="{ID}_MD-1_O-2-1_R-1" RefId="{ID}_MD-1_O-2-1" /></ComObjectRefs>
</Static><Dynamic><ParameterRefRef RefId="{ID}_MD-1_P-1_R-1" /><ComObjectRefRef RefId="{ID}_MD-1_O-2-1_R-1" /><Button Id="BT" Text="x" EventHandler="h" />
<choose ParamRefId="{ID}_MD-1_P-1_R-1"><when test="&gt;0"><ComObjectRefRef RefId="{ID}_MD-1_O-2-1_R-1" /></when></choose></Dynamic></ModuleDef></ModuleDefs>
<AddressTable"#
            ),
        )
        .replace(
            "</ParameterBlock></ChannelIndependentBlock>",
            &format!(
                r#"</ParameterBlock><Module Id="{ID}_MD-1_M-1" RefId="{ID}_MD-1"><NumericArg RefId="{ID}_MD-1_A-1" Value="10" /></Module><Module Id="{ID}_MD-1_M-2" RefId="{ID}_MD-1"><NumericArg RefId="{ID}_MD-1_A-1" Value="{second_base}" /></Module></ChannelIndependentBlock>"#
            ),
        )
}

#[test]
fn legacy_patch_always_on_module_parameters_refuses_with_or_without_activation() {
    let id = format!("{ID}_MD-1_P-2");
    let xml = module_program("20")
        .replace(r#"Size="8" LoadStateMachine"#, r#"Size="32" LoadStateMachine"#)
        .replace(
            r#"Value="0" /></Parameters>"#,
            &format!(r#"Value="0" /><Parameter Id="{id}" Name="patch" ParameterType="PT" Value="9"><Memory CodeSegment="RS" Offset="0" BitOffset="0" BaseOffset="{ID}_MD-1_A-1" /></Parameter></Parameters>"#),
        )
        .replace(
            &format!(r#"RefId="{ID}_MD-1_P-1" /></ParameterRefs>"#),
            &format!(r#"RefId="{ID}_MD-1_P-1" /><ParameterRef Id="{id}_R-1" RefId="{id}" /></ParameterRefs>"#),
        );
    let inactive = &xml;
    let active = xml.replace(
        &format!(r#"<ParameterRefRef RefId="{ID}_MD-1_P-1_R-1" />"#),
        &format!(
            r#"<ParameterRefRef RefId="{ID}_MD-1_P-1_R-1" /><ParameterRefRef RefId="{id}_R-1" />"#
        ),
    );
    for (xml, expected) in [(inactive, 0), (&active, 9)] {
        let (_dir, conn, request) = fixture(xml);
        let built = build_system_b_image(&conn, &request, AssociationFormat::Format1).unwrap();
        let octets = &built.image.segment("RS").unwrap().octets;
        assert_eq!([octets[10], octets[20]], [expected; 2]);

        let flagged = xml.replace(
            r#"Name="patch""#,
            r#"Name="patch" LegacyPatchAlways="true""#,
        );
        assert_eq!(
            refusal(&flagged),
            format!("SystemB LegacyPatchAlways on {id}, inactive or in a module, requires a separate source interpretation")
        );
    }
}

#[test]
fn module_objects_are_numbered_base_plus_local() {
    let (_dir, conn, request) = fixture(&module_program("20"));
    let built = build_system_b_image(&conn, &request, AssociationFormat::Format1).unwrap();
    let numbers: Vec<u16> = built.image.objects.iter().map(|o| o.number).collect();
    assert_eq!(numbers, [2, 4, 11, 21]);
    let objects = &built.tables.objects;
    assert_eq!(u16::from_be_bytes([objects[0], objects[1]]), 21);
    assert_ne!(
        &objects[2 + 2 * 10..2 + 2 * 11],
        &[0, 0],
        "ASAP 11 described"
    );
    assert!(built
        .image
        .inferences
        .iter()
        .any(|i| i.rule == "module-object-number" && i.detail.contains("object 21")));
}

/// The object table spans the highest number the program defines: an MDT
/// device rejected its parameters after a table cut at the last active object.
#[test]
fn the_object_table_spans_inactive_static_and_module_objects() {
    let span = |xml: &str| {
        let (_dir, conn, request) = fixture(xml);
        let built = build_system_b_image(&conn, &request, AssociationFormat::Format1).unwrap();
        let objects = built.tables.objects;
        assert_eq!(objects.len(), 2 + 2 * usize::from(objects[1]));
        assert!(built
            .image
            .inferences
            .iter()
            .any(|i| i.rule == "systemb-object-table-span"));
        (u16::from_be_bytes([objects[0], objects[1]]), objects)
    };
    let unreferenced = r#"<ComObject Id="O-9" Name="z" Text="z" Number="9" FunctionText="" ObjectSize="1 Bit" ReadFlag="Disabled" WriteFlag="Enabled" CommunicationFlag="Enabled" TransmitFlag="Disabled" UpdateFlag="Disabled" ReadOnInitFlag="Disabled" /></ComObjectTable>"#;
    let (count, objects) = span(&default_program().replace("</ComObjectTable>", unreferenced));
    assert_eq!(count, 9);
    assert_eq!(&objects[2 + 2 * 4..], &[0; 10], "objects 5-9 disabled");
    // M-3 (base 40) sits in a branch P's default 7 never takes.
    let unused = format!(
        r#"<choose ParamRefId="P_R"><when test="0"><Module Id="{ID}_MD-1_M-3" RefId="{ID}_MD-1"><NumericArg RefId="{ID}_MD-1_A-1" Value="40" /></Module></when></choose></ChannelIndependentBlock>"#
    );
    let (_dir, conn, request) =
        fixture(&module_program("20").replace("</ChannelIndependentBlock>", &unused));
    let built = build_system_b_image(&conn, &request, AssociationFormat::Format1).unwrap();
    let numbers: Vec<u16> = built.image.objects.iter().map(|o| o.number).collect();
    assert_eq!(numbers, [2, 4, 11, 21], "M-3 is not active");
    assert_eq!(
        span(&module_program("20").replace("</ChannelIndependentBlock>", &unused)).0,
        41
    );
}

/// An inactive instance widens the table, but its object stays disabled.
#[test]
fn an_inactive_module_instance_sets_the_span_but_not_its_objects() {
    // M-3 (base 40) sits in a branch P's default 7 never takes.
    let inactive = format!(
        r#"<choose ParamRefId="P_R"><when test="0"><Module Id="{ID}_MD-1_M-3" RefId="{ID}_MD-1"><NumericArg RefId="{ID}_MD-1_A-1" Value="40" /></Module></when></choose></ChannelIndependentBlock>"#
    );
    let xml = module_program("20").replace("</ChannelIndependentBlock>", &inactive);
    let (_dir, conn, request) = fixture(&xml);
    let built = build_system_b_image(&conn, &request, AssociationFormat::Format1).unwrap();
    let objects = &built.tables.objects;
    let descriptor = |asap: usize| &objects[2 * asap..2 * asap + 2];
    assert_eq!(u16::from_be_bytes([objects[0], objects[1]]), 41);
    assert_ne!(descriptor(21), [0, 0], "M-2 object described");
    assert_eq!(descriptor(41), [0, 0], "M-3 object disabled");
    assert!(!built.image.objects.iter().any(|o| o.number == 41));
}

#[test]
fn a_module_object_without_base_number_refuses_the_span() {
    let xml = module_program("20").replace(&format!(r#" BaseNumber="{ID}_MD-1_A-1""#), "");
    let (_dir, conn, request) = fixture(&xml);
    let result = build_system_b_image(&conn, &request, AssociationFormat::Format1);
    assert!(
        matches!(&result, Err(ImageError::Unsupported { what }) if what.contains("has no BaseNumber")),
        "{result:?}"
    );
}

#[test]
fn unusable_module_object_numbers_refuse() {
    for (base, cause) in [
        ("x", "BaseNumber argument"),
        ("65535", "65535 + 1 exceeds 65535"),
    ] {
        let (_dir, conn, request) = fixture(&module_program(base));
        let result = build_system_b_image(&conn, &request, AssociationFormat::Format1);
        assert!(
            matches!(&result, Err(ImageError::Unsupported { what }) if what.contains(cause)),
            "{base}: {result:?}"
        );
    }
}

/// A linked module object must carry the number its instance computes; an
/// imported local number (here 1) would land on another object and refuses.
#[test]
fn a_linked_module_object_needs_its_computed_number() {
    use knx_core::*;
    use knx_productdb::image_request::{image_request_for_device, DeviceRequestError};
    let (_dir, conn, _) = fixture(&module_program("20"));
    conn.execute(
        "INSERT INTO hardware2program (id, manufacturer_id, hardware_id, application_program_ref, source_sha256) VALUES ('H2P', 'M-0002', 'H', ?1, '')",
        [ID],
    )
    .unwrap();
    let source = |id: &str| SourceRef {
        path: id.into(),
        ets_id: id.into(),
    };
    let project = |number: u16| {
        let mut p = Project::new(Language("en".into()));
        p.installations.push(Installation {
            id: InstallationId(0),
            name: "I".into(),
            default_line: None,
            multicast_address: None,
            completion: CompletionStatus::FinishedDesign,
            topology: Topology {
                areas: vec![],
                lines: vec![],
                unassigned: vec![DeviceId(1)],
            },
            buildings: vec![],
            group_ranges: vec![],
            group_addresses: vec![GroupAddressEntry {
                id: GroupAddressId(1),
                source: source("GA-1"),
                name: "a".into(),
                address: GroupAddress::from_raw(0x0800),
                central: false,
                unfiltered: false,
                range: None,
                declared_dpt: Default::default(),
                description: None,
            }],
            parameters: vec![],
        });
        p.devices.insert(DeviceInstance {
            id: DeviceId(1),
            source: source("D"),
            name: "D".into(),
            description: None,
            address: Some("1.1.2".parse().unwrap()),
            product_ref: String::new(),
            program_ref: "H2P".into(),
            commissioning: Default::default(),
            visibility_calculated: true,
            com_objects: vec![ComObjectInstanceId(1)],
            binary_data: vec![],
        });
        p.devices.insert_module_instance(ModuleInstance {
            id: ModuleInstanceId(1),
            device: DeviceId(1),
            source: source("MD-1_M-1"),
            repeat_index: String::new(),
            instance_ets_id: "MD-1_M-1_MI-1".into(),
            arguments: vec![(source("MD-1_A-1"), "10".into())],
        });
        p.devices.insert_com_object(ComObjectInstance {
            priority_edit: None,
            saved_instance_priority: Default::default(),
            id: ComObjectInstanceId(1),
            source: source("MD-1_M-1_MI-1_O-2-1_R-1"),
            device: DeviceId(1),
            number,
            text: Override::Absent,
            description: Override::Absent,
            dpt: Override::Absent,
            flags: ResolvedFlags::none(),
            size: None,
            is_active: true,
            links: vec![GroupLink {
                ga: GroupAddressId(1),
                direction: Direction::Send,
            }],
            module_instance: Some(ModuleInstanceId(1)),
        });
        p
    };
    let request = image_request_for_device(&conn, &project(11), DeviceId(1)).unwrap();
    assert_eq!(request.links[0].object, 11);
    let built = build_system_b_image(&conn, &request, AssociationFormat::Format1).unwrap();
    assert_eq!(built.tables.association, [0, 1, 0, 1, 0, 11]);
    assert!(matches!(
        image_request_for_device(&conn, &project(1), DeviceId(1)),
        Err(DeviceRequestError::ModuleObjectNumber { number: 1, ref cause, .. }) if cause.contains("numbers it 11")
    ));
}
