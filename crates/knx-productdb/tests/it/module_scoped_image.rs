//! Verify module-scoped image writes, instance isolation, fallback, and named refusals.
//!
//! The module-scoped parameter admission path in
//! the image builder (ADR-0189): a module-local `Memory/@BaseOffset`
//! placement resolves per instantiation from the bound argument, and every
//! refusal branch names its cause. Synthetic fixture only — no manufacturer
//! runtime semantics.

use std::collections::BTreeMap;

use knx_core::{DeviceId, IndividualAddress, ModuleInstance, ModuleInstanceId, SourceRef};
use knx_productdb::device_evaluation::{evaluate_device, DeviceEvaluation};
use knx_productdb::image::{build_download_image, ImageError, ImageRequest};

const ID: &str = "M-0002_A-0002-01-0000";

/// One program with one `ModuleDef` (`MD`) carrying a numeric argument
/// `Base` (`ParamOffsBase`-style) and a module-local parameter `MP` whose
/// `Memory` uses `BaseOffset="Base"`, plus one instantiation `MI` binding
/// `Base="4"`. Segment `S` is 32 octets so the written octet is readable
/// back through `DownloadImage::segment`.
const PROGRAM: &str = r#"<KNX xmlns="http://knx.org/xml/project/11"><ManufacturerData><Manufacturer RefId="M-0002">
<ApplicationPrograms><ApplicationProgram Id="M-0002_A-0002-01-0000" Name="Synthetic" ApplicationNumber="1"
ApplicationVersion="1" MaskVersion="MV-0701" LoadProcedureStyle="ProductProcedure"><Static>
<Code><AbsoluteSegment Id="S" Address="17408" Size="32"><Data>AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=</Data></AbsoluteSegment></Code>
<ParameterTypes><ParameterType Id="PT" Name="Mode"><TypeNumber SizeInBit="8" Type="unsignedInt" minInclusive="0" maxInclusive="3" /></ParameterType></ParameterTypes>
<ModuleDefs><ModuleDef Id="MD" Name="module">
<Arguments><Argument Id="MD_A-1" Name="Base" /></Arguments>
<Static>
<Parameters><Parameter Id="MP" Name="Module param" ParameterType="PT" Value="1"><Memory CodeSegment="S" Offset="2" BitOffset="0" BaseOffset="Base" /></Parameter></Parameters>
<ParameterRefs><ParameterRef Id="MP_R" RefId="MP" /></ParameterRefs>
</Static>
<Dynamic><ParameterRefRef RefId="MP_R" /></Dynamic>
</ModuleDef></ModuleDefs>
</Static><Dynamic><ChannelIndependentBlock><Module Id="MI_M-1" RefId="MD"><NumericArg RefId="MD_A-1" Value="4" /></Module></ChannelIndependentBlock></Dynamic>
</ApplicationProgram></ApplicationPrograms></Manufacturer></ManufacturerData></KNX>"#;

fn fixture(xml: &str) -> (tempfile::TempDir, knx_productdb::Connection, ImageRequest) {
    fixture_with_instances(xml, &[])
}

/// The same fixture with the explicit `ModuleInstance` authority the image
/// seam validates module-qualified value keys against (WP-48 F14, ADR-0189).
fn fixture_with_instances(
    xml: &str,
    instances: &[ModuleInstance],
) -> (tempfile::TempDir, knx_productdb::Connection, ImageRequest) {
    let dir = tempfile::tempdir().unwrap();
    let conn = knx_productdb::open_and_migrate(&dir.path().join("products.sqlite")).unwrap();
    knx_productdb::ingest_file(&conn, "synthetic.xml", xml.as_bytes()).unwrap();
    let request = ImageRequest {
        program_id: ID.into(),
        individual_address: IndividualAddress::from_raw(0x1234),
        values: BTreeMap::new(),
        links: Vec::new(),
        flag_overrides: BTreeMap::new(),
        priority_statements: BTreeMap::new(),
        module_instances: instances.to_vec(),
    };
    (dir, conn, request)
}

fn build(
    conn: &knx_productdb::Connection,
    request: &ImageRequest,
) -> Result<knx_productdb::image::DownloadImage, ImageError> {
    build_download_image(conn, request)
}

/// A module-scoped value key (`MI_M-1_MI-1_MP_R`) is decomposed and written
/// to `base + offset` = 4 + 2 = octet 6 of segment `S`; the default (1)
/// lands there without a supplied value, and a supplied 3 overwrites it.
#[test]
fn module_scoped_parameter_resolves_base_offset_per_instantiation() {
    let (_dir, conn, request) = fixture(PROGRAM);
    let image = build(&conn, &request).unwrap();
    let octets = &image.segment("S").unwrap().octets;
    assert_eq!(octets[6], 1, "product default 1 at base 4 + offset 2");

    let (_dir, conn, mut request) = fixture(PROGRAM);
    request.values.insert("MP_R".to_string(), "3".to_string());
    let image = build(&conn, &request).unwrap();
    let octets = &image.segment("S").unwrap().octets;
    assert_eq!(octets[6], 3, "supplied module-scoped value 3 at octet 6");
    // Neighbouring octets untouched: the write is exactly one octet wide.
    assert_eq!(octets[5], 0);
    assert_eq!(octets[7], 0);
}

/// A second instantiation binding a different `Base` writes to its own
/// octet — the base is per instantiation, never shared.
#[test]
fn each_instantiation_uses_its_own_bound_base() {
    let two = PROGRAM.replace(
        "</ChannelIndependentBlock></Dynamic>\n</ApplicationProgram>",
        "<Module Id=\"MI2_M-2\" RefId=\"MD\"><NumericArg RefId=\"MD_A-1\" Value=\"10\" /></Module></ChannelIndependentBlock></Dynamic>\n</ApplicationProgram>",
    );
    assert!(two.contains("MI2_M-2"));
    let (_dir, conn, mut request) = fixture(&two);
    request.values.insert("MP_R".to_string(), "3".to_string());
    let image = build(&conn, &request).unwrap();
    eprintln!("parameter_fields: {:?}", image.parameter_fields);
    let octets = &image.segment("S").unwrap().octets;
    assert_eq!(octets[4 + 2], 3, "first instance: base 4 + offset 2");
    assert_eq!(
        octets[10 + 2],
        3,
        "second instance: base 10 + offset 2 — same value, own base"
    );
}

/// `BaseOffset` naming an argument the `Module` does not bind refuses by
/// name instead of guessing a base.
#[test]
fn unbound_base_offset_argument_is_refused_by_name() {
    let unbound = PROGRAM.replace(
        "<Module Id=\"MI_M-1\" RefId=\"MD\"><NumericArg RefId=\"MD_A-1\" Value=\"4\" /></Module>",
        "<Module Id=\"MI_M-1\" RefId=\"MD\" />",
    );
    assert!(unbound.contains("<Module Id=\"MI_M-1\" RefId=\"MD\" />"));
    let (_dir, conn, request) = fixture(&unbound);
    let result = build(&conn, &request);
    assert!(
        matches!(&result, Err(ImageError::Unsupported { what }) if what.contains("unbound") && what.contains("Base")),
        "{result:?}"
    );
}

/// A non-numeric bound argument refuses by name.
#[test]
fn non_numeric_base_offset_argument_is_refused_by_name() {
    let nonnum = PROGRAM.replace("Value=\"4\"", "Value=\"high\"");
    let (_dir, conn, request) = fixture(&nonnum);
    let result = build(&conn, &request);
    assert!(
        matches!(&result, Err(ImageError::Unsupported { what }) if what.contains("not numeric")),
        "{result:?}"
    );
}

/// A base beyond 32 bits refuses by name instead of truncating.
#[test]
fn base_offset_beyond_32_bits_is_refused_by_name() {
    let huge = PROGRAM.replace("Value=\"4\"", "Value=\"4294967296\""); // 2^32
    let (_dir, conn, request) = fixture(&huge);
    let result = build(&conn, &request);
    assert!(
        matches!(&result, Err(ImageError::Unsupported { what }) if what.contains("exceeds 32-bit")),
        "{result:?}"
    );
}

/// `BaseOffset + Offset` overflowing u32 refuses by name instead of wrapping.
#[test]
fn base_plus_offset_overflow_is_refused_not_wrapped() {
    // u32::MAX base + Offset 2 wraps without checked_add.
    let overflow = PROGRAM.replace("Value=\"4\"", "Value=\"4294967295\"");
    let (_dir, conn, request) = fixture(&overflow);
    let result = build(&conn, &request);
    assert!(
        matches!(&result, Err(ImageError::Unsupported { what }) if what.contains("exceeds 32-bit source placement")),
        "{result:?}"
    );
}

/// A `ModuleDef`-local `Memory/@BaseOffset` placement is only ever activated
/// inside a module scope; the scope-less guard in the builder is defensive.
/// This test pins the admission contract from the other side: a module-scoped
/// `ComObjectRef` still refuses by name (`a module instance`), unchanged by
/// the parameter admission.
#[test]
fn module_scoped_com_object_ref_still_refuses_by_name() {
    let with_obj = PROGRAM.replace(
        "<Dynamic><ParameterRefRef RefId=\"MP_R\" /></Dynamic>\n</ModuleDef></ModuleDefs>",
        "<Dynamic><ParameterRefRef RefId=\"MP_R\" /><ComObjectRefRef RefId=\"MO_R\" /></Dynamic>\n</ModuleDef></ModuleDefs>",
    );
    let with_obj = with_obj.replace(
        "<ParameterRefs><ParameterRef Id=\"MP_R\" RefId=\"MP\" /></ParameterRefs>",
        "<ParameterRefs><ParameterRef Id=\"MP_R\" RefId=\"MP\" /></ParameterRefs>\n<ComObjectTable CodeSegment=\"S\" Offset=\"28\"><ComObject Id=\"MO\" Number=\"1\" ObjectSize=\"1 Byte\" /></ComObjectTable>\n<ComObjectRefs><ComObjectRef Id=\"MO_R\" RefId=\"MO\" /></ComObjectRefs>",
    );
    assert!(with_obj.contains("MO_R"));
    let (_dir, conn, request) = fixture(&with_obj);
    let result = build(&conn, &request);
    assert!(
        matches!(&result, Err(ImageError::Unsupported { what }) if what == "MO_R: a module instance"),
        "{result:?}"
    );
}

// ---------------------------------------------------------------------------
// WP-48 F14 / WP-07: per-instance module-scoped values on the image seam.
//
// Verified policy (ADR-0189, `image.rs` `activate_values`): `build_download_image`
// admits module-qualified keys (`<prefix>_M-<m>_MI-<k>_<suffix>`) when
// `ImageRequest.module_instances` supplies the matching authority for an entered
// `Module` scope (including a reached module whose initial pass activates zero
// `ParameterRef`s), populates the scoped half of `ValueMap`, and re-evaluates
// activation so branch selection reflects the scoped values. Each instantiation
// resolves its own `BaseOffset` and looks up scoped -> unscoped -> default (D36).
// Missing/ambiguous authority, counter mismatches, malformed keys, and unreached
// module scopes refuse by name.
// ---------------------------------------------------------------------------

/// Real-shaped ids: `ModuleDef` `X_MD-1`, local reference `X_MD-1_R-1`, instances
/// `X_MD-1_M-1` (base 4) and `X_MD-1_M-2` (base 10), both using the same local reference.
fn two_instance_program() -> String {
    PROGRAM
        .replace("Id=\"MD\"", "Id=\"X_MD-1\"")
        .replace("RefId=\"MD\"", "RefId=\"X_MD-1\"")
        .replace("Id=\"MP_R\" RefId=\"MP\"", "Id=\"X_MD-1_R-1\" RefId=\"MP\"")
        .replace("RefId=\"MP_R\"", "RefId=\"X_MD-1_R-1\"")
        .replace("Id=\"MI_M-1\"", "Id=\"X_MD-1_M-1\"")
        .replace(
            "</ChannelIndependentBlock></Dynamic>\n</ApplicationProgram>",
            "<Module Id=\"X_MD-1_M-2\" RefId=\"X_MD-1\"><NumericArg RefId=\"MD_A-1\" Value=\"10\" /></Module></ChannelIndependentBlock></Dynamic>\n</ApplicationProgram>",
        )
}

const LOCAL_REF: &str = "X_MD-1_R-1";

fn expected_segment(writes: &[(usize, u8)]) -> Vec<u8> {
    let mut octets = vec![0u8; 32];
    for (index, value) in writes {
        octets[*index] = *value;
    }
    octets
}

/// The fallback policy, pinned: one unscoped value reaches every instantiation at its own
/// base; the product default does the same; every other octet stays as the template.
/// CURRENT POLICY PIN (WP-48 F14 / KL-068): flips when per-instance image values land.
#[test]
fn current_policy_unscoped_value_is_the_only_value_source_and_reaches_every_instance() {
    let program = two_instance_program();
    assert!(program.contains("X_MD-1_M-2") && program.contains("X_MD-1_M-1"));

    let (_dir, conn, request) = fixture(&program);
    let image = build(&conn, &request).unwrap();
    assert_eq!(
        image.segment("S").unwrap().octets,
        expected_segment(&[(6, 1), (12, 1)]),
        "product default at base 4+2 and base 10+2, nothing else"
    );

    let (_dir, conn, mut request) = fixture(&program);
    request.values.insert(LOCAL_REF.into(), "3".into());
    let image = build(&conn, &request).unwrap();
    assert_eq!(
        image.segment("S").unwrap().octets,
        expected_segment(&[(6, 3), (12, 3)]),
        "one unscoped value is shared by both instances"
    );
}

/// Two real module-qualified keys with different values land at their distinct bases:
/// `X_MD-1_M-1_MI-1_R-1=3` writes base 4+2 and `X_MD-1_M-2_MI-1_R-1=2` writes
/// base 10+2, and every neighbour octet stays as the template (WP-48 F14, ADR-0189).
/// Flipped from the former refusal pin when per-instance image values landed.
#[test]
fn module_qualified_keys_write_per_instance_at_distinct_bases() {
    let program = two_instance_program();
    let first = format!("X_MD-1_M-1_MI-1_{}", "R-1");
    let second = format!("X_MD-1_M-2_MI-1_{}", "R-1");
    let instances = [
        module_instance(1, "MD-1_M-1"),
        module_instance(2, "MD-1_M-2"),
    ];
    let (_dir, conn, mut request) = fixture_with_instances(&program, &instances);
    request.values.insert(first, "3".into());
    request.values.insert(second, "2".into());
    let image = build(&conn, &request).unwrap();
    assert_eq!(
        image.segment("S").unwrap().octets,
        expected_segment(&[(6, 3), (12, 2)]),
        "3 at base 4+2, 2 at base 10+2, neighbours untouched"
    );
}

/// Carried MI counters are part of the entered Module IDs and remain exact scope keys.
#[test]
fn carried_mi_module_ids_preserve_two_instance_exact_image_bytes() {
    let program = two_instance_program()
        .replace("Id=\"X_MD-1_M-1\"", "Id=\"X_MD-1_M-1_MI-1\"")
        .replace("Id=\"X_MD-1_M-2\"", "Id=\"X_MD-1_M-2_MI-1\"");
    let instances = [
        module_instance(1, "MD-1_M-1"),
        module_instance(2, "MD-1_M-2"),
    ];
    let (_dir, conn, mut request) = fixture_with_instances(&program, &instances);
    let control = build(&conn, &request).expect("carried-MI default control");
    assert_eq!(
        control.segment("S").unwrap().octets,
        expected_segment(&[(6, 1), (12, 1)]),
        "both defaults and every template neighbor"
    );
    request
        .values
        .insert("X_MD-1_M-1_MI-1_R-1".into(), "3".into());
    request
        .values
        .insert("X_MD-1_M-2_MI-1_R-1".into(), "2".into());
    let result = build(&conn, &request);
    assert!(
        result.is_ok(),
        "owned carried-MI values must be admitted: {result:?}"
    );
    let image = result.unwrap();
    assert_eq!(
        image.segment("S").unwrap().octets,
        expected_segment(&[(6, 3), (12, 2)]),
        "distinct scoped writes and every unchanged neighbor"
    );
    assert_eq!(
        request.values,
        BTreeMap::from([
            ("X_MD-1_M-1_MI-1_R-1".into(), "3".into()),
            ("X_MD-1_M-2_MI-1_R-1".into(), "2".into()),
        ]),
        "stored source IDs remain exact"
    );
}

/// A single scoped key activates only its own instance; the other falls back
/// to the product default (scoped → unscoped → default, D36).
#[test]
fn module_qualified_key_scoped_to_one_instance_leaves_sibling_at_default() {
    let program = two_instance_program();
    let first = format!("X_MD-1_M-1_MI-1_{}", "R-1");
    let instances = [
        module_instance(1, "MD-1_M-1"),
        module_instance(2, "MD-1_M-2"),
    ];
    let (_dir, conn, mut request) = fixture_with_instances(&program, &instances);
    request.values.insert(first, "3".into());
    let image = build(&conn, &request).unwrap();
    assert_eq!(
        image.segment("S").unwrap().octets,
        expected_segment(&[(6, 3), (12, 1)]),
        "scoped 3 at base 4+2, default 1 at base 10+2"
    );
}

/// Scoped beats a supplied unscoped value for its own instance; the unscoped
/// value still reaches the sibling (scoped → unscoped → default, D36).
#[test]
fn module_qualified_key_beats_unscoped_for_its_instance_only() {
    let program = two_instance_program();
    let second = format!("X_MD-1_M-2_MI-1_{}", "R-1");
    let instances = [
        module_instance(1, "MD-1_M-1"),
        module_instance(2, "MD-1_M-2"),
    ];
    let (_dir, conn, mut request) = fixture_with_instances(&program, &instances);
    request.values.insert(LOCAL_REF.into(), "1".into());
    request.values.insert(second, "2".into());
    let image = build(&conn, &request).unwrap();
    assert_eq!(
        image.segment("S").unwrap().octets,
        expected_segment(&[(6, 1), (12, 2)]),
        "unscoped 1 at base 4+2, scoped 2 at base 10+2"
    );
}

/// Without explicit authority the qualified keys still refuse by name and write
/// nothing: the image seam must not silently fall back to the default or drop
/// either value. Preserved refusal pin (WP-48 F14 / KL-068).
#[test]
fn current_policy_module_qualified_keys_without_authority_are_refused_not_silently_dropped() {
    let program = two_instance_program();
    let first = format!("X_MD-1_M-1_MI-1_{}", "R-1");
    let second = format!("X_MD-1_M-2_MI-1_{}", "R-1");
    for values in [
        vec![(first.as_str(), "3"), (second.as_str(), "2")],
        vec![(first.as_str(), "3")],
        // An unscoped value beside a scoped one must not mask the refusal.
        vec![(LOCAL_REF, "1"), (second.as_str(), "2")],
    ] {
        let (_dir, conn, mut request) = fixture(&program);
        for (key, value) in &values {
            request.values.insert((*key).into(), (*value).into());
        }
        let result = build(&conn, &request);
        assert!(
            matches!(&result, Err(ImageError::Value { parameter_ref, cause }) if parameter_ref.contains("_MI-") && cause.contains("no module instance owns")),
            "{values:?}: {result:?}"
        );
    }
}

/// The `object_last_download` consumer (`resolve_effective_object_flags_with_refs`):
/// positive — with the device's module instances as authority, a module-qualified
/// value is admitted and resolves the object flags; refusal — the same qualified
/// key without authority refuses by name, so the last-download comparison cannot
/// silently treat the object as inactive.
#[test]
fn effective_object_flags_consumer_admits_scoped_keys_only_with_authority() {
    use knx_productdb::image::resolve_effective_object_flags_with_refs;
    // Give the program a program-level ComObject so the positive side is
    // observable in the returned flag map, not just in "no error". A
    // module-scoped ComObjectRef still refuses by name (pinned above).
    let program = two_instance_program()
        .replace(
            "</Static><Dynamic><ChannelIndependentBlock>",
            "<ComObjectTable CodeSegment=\"S\" Offset=\"28\"><ComObject Id=\"P_MO\" Number=\"1\" ObjectSize=\"1 Byte\" ReadFlag=\"Enabled\" WriteFlag=\"Disabled\" CommunicationFlag=\"Enabled\" TransmitFlag=\"Enabled\" UpdateFlag=\"Disabled\" ReadOnInitFlag=\"Disabled\" /></ComObjectTable>\n<ComObjectRefs><ComObjectRef Id=\"P_MO-R\" RefId=\"P_MO\" /></ComObjectRefs>\n</Static><Dynamic><ChannelIndependentBlock>",
        );
    // Put the program-level ComObjectRef in the program Dynamic block.
    let program = program.replace(
        "<Dynamic><ChannelIndependentBlock>",
        "<Dynamic><ComObjectRefRef RefId=\"P_MO-R\" /><ChannelIndependentBlock>",
    );
    assert!(program.contains("P_MO-R"));
    let key = format!("X_MD-1_M-1_MI-1_{}", "R-1");
    let instances = [
        module_instance(1, "MD-1_M-1"),
        module_instance(2, "MD-1_M-2"),
    ];
    let (_dir, conn, mut request) = fixture_with_instances(&program, &instances);
    request.values.insert(key.clone(), "3".into());
    // Positive: authority present, the scoped key is validated and consumed.
    let flags = resolve_effective_object_flags_with_refs(
        &conn,
        &request.program_id,
        &request.values,
        &request.flag_overrides,
        &request.module_instances,
    )
    .unwrap();
    assert_eq!(flags.len(), 1, "one active ComObjectRef: {flags:?}");
    assert_eq!(flags[&1].ref_id, "P_MO-R");
    // Refusal: same values, empty authority — the only cause is the missing
    // ownership of the qualified key.
    let (_dir, conn, mut request) = fixture(&program);
    request.values.insert(key, "3".into());
    let result = resolve_effective_object_flags_with_refs(
        &conn,
        &request.program_id,
        &request.values,
        &request.flag_overrides,
        &[],
    );
    assert!(
        matches!(&result, Err(ImageError::Value { parameter_ref, cause }) if parameter_ref.contains("_MI-") && cause.contains("no module instance owns")),
        "{result:?}"
    );
}

/// Each refusal names its cause: counter mismatch, RefId boundary collision,
/// duplicate/missing owner, malformed key, and out-of-range value.
#[test]
fn module_qualified_keys_refuse_counter_refid_duplicate_missing_malformed_range_by_name() {
    let program = two_instance_program();
    let instances = [
        module_instance(1, "MD-1_M-1"),
        module_instance(2, "MD-1_M-2"),
    ];
    // Counter mismatch: the key claims MI-2 but no instance carries that
    // ETS id, so ownership itself fails — one specific cause only.
    let (_dir, conn, mut request) = fixture_with_instances(&program, &instances);
    request
        .values
        .insert("X_MD-1_M-1_MI-2_R-1".into(), "3".into());
    let result = build(&conn, &request);
    assert!(
        matches!(&result, Err(ImageError::Value { parameter_ref, cause }) if parameter_ref == "X_MD-1_M-1_MI-2_R-1" && cause.starts_with("instance counter mismatch for X_MD-1_M-1_MI-2")),
        "counter mismatch: {result:?}"
    );
    // RefId boundary collision: _M-11 must not resolve to _M-1.
    let (_dir, conn, mut request) = fixture_with_instances(&program, &instances);
    request
        .values
        .insert("X_MD-1_M-11_MI-1_R-1".into(), "3".into());
    let result = build(&conn, &request);
    assert!(
        matches!(&result, Err(ImageError::Value { parameter_ref, cause }) if parameter_ref == "X_MD-1_M-11_MI-1_R-1" && cause == "no module instance owns X_MD-1_M-11_MI-1"),
        "refid boundary: {result:?}"
    );
    // Duplicate owner: two instances claiming the same source make the owner
    // ambiguous — never reported as a missing owner.
    let mut dup = module_instance(3, "MD-1_M-1");
    dup.instance_ets_id = "MD-1_M-1_MI-1".into();
    let (_dir, conn, mut request) =
        fixture_with_instances(&program, &[module_instance(1, "MD-1_M-1"), dup]);
    request
        .values
        .insert("X_MD-1_M-1_MI-1_R-1".into(), "3".into());
    let result = build(&conn, &request);
    assert!(
        matches!(&result, Err(ImageError::Value { parameter_ref, cause }) if parameter_ref == "X_MD-1_M-1_MI-1_R-1" && cause.contains("ambiguous module owner for X_MD-1_M-1_MI-1") && !cause.contains("no module instance owns")),
        "duplicate owner: {result:?}"
    );
    // Missing owner: no instance at all for the module named by the key.
    let (_dir, conn, mut request) = fixture_with_instances(&program, &instances);
    request
        .values
        .insert("X_MD-1_M-5_MI-1_R-1".into(), "3".into());
    let result = build(&conn, &request);
    assert!(
        matches!(&result, Err(ImageError::Value { parameter_ref, cause }) if parameter_ref == "X_MD-1_M-5_MI-1_R-1" && cause == "no module instance owns X_MD-1_M-5_MI-1"),
        "missing owner: {result:?}"
    );
    // Unreached: an instance exists for a module the program never enters.
    let (_dir, conn, mut request) =
        fixture_with_instances(&program, &[module_instance(9, "MD-1_M-9")]);
    request
        .values
        .insert("X_MD-1_M-9_MI-1_R-1".into(), "3".into());
    let result = build(&conn, &request);
    assert!(
        matches!(&result, Err(ImageError::Value { parameter_ref, cause }) if parameter_ref == "X_MD-1_M-9_MI-1_R-1" && cause == "X_MD-1_M-9 is not reached by this program's activation"),
        "unreached: {result:?}"
    );
    // Malformed key: `_MI-` with a non-numeric counter.
    let (_dir, conn, mut request) = fixture_with_instances(&program, &instances);
    request
        .values
        .insert("X_MD-1_M-1_MI-x_R-1".into(), "3".into());
    let result = build(&conn, &request);
    assert!(
        matches!(&result, Err(ImageError::Unsupported { what }) if what == "X_MD-1_M-1_MI-x_R-1: malformed module-qualified id"),
        "malformed: {result:?}"
    );
    // Range: PT allows 0..=3, so 9 is refused by the type check, with the
    // exact stored source id on the error (WP-07 defect 4).
    let (_dir, conn, mut request) = fixture_with_instances(&program, &instances);
    request
        .values
        .insert("X_MD-1_M-1_MI-1_R-1".into(), "9".into());
    let result = build(&conn, &request);
    assert!(
        matches!(&result, Err(ImageError::Value { parameter_ref, cause }) if parameter_ref == "X_MD-1_M-1_MI-1_R-1" && cause.contains("outside")),
        "range: {result:?}"
    );
}

fn module_instance(k: u32, source: &str) -> ModuleInstance {
    ModuleInstance {
        id: ModuleInstanceId(k),
        device: DeviceId(1),
        source: SourceRef {
            path: "synthetic".into(),
            ets_id: source.into(),
        },
        instance_ets_id: format!("{source}_MI-1"),
        repeat_index: String::new(),
        arguments: vec![],
    }
}

fn evaluate(stored: &[(&str, &str)], instances: &[ModuleInstance]) -> DeviceEvaluation {
    let (_dir, conn, _request) = fixture(&two_instance_program());
    let stored = stored
        .iter()
        .map(|(key, value)| ((*key).to_string(), (*value).to_string()))
        .collect();
    evaluate_device(&conn, ID, stored, instances).unwrap()
}

fn scoped_value<'a>(evaluation: &'a DeviceEvaluation, module_id: &str) -> Option<&'a str> {
    let scope = evaluation
        .activation
        .parameter_refs
        .iter()
        .find_map(|active| {
            active
                .scope
                .as_ref()
                .filter(|scope| scope.module_id.as_deref() == Some(module_id))
        })
        .unwrap_or_else(|| panic!("{module_id} is not activated"));
    evaluation.values.get(Some(scope), LOCAL_REF)
}

/// Where per-instance values do exist (the evaluator): two real scoped keys with different
/// values, one shared local reference; a third reader never sees another instance's value.
#[test]
fn evaluator_keeps_two_scoped_values_apart_for_one_shared_local_reference() {
    let instances = [
        module_instance(1, "MD-1_M-1"),
        module_instance(2, "MD-1_M-2"),
    ];
    let evaluation = evaluate(
        &[("X_MD-1_M-1_MI-1_R-1", "3"), ("X_MD-1_M-2_MI-1_R-1", "2")],
        &instances,
    );
    assert!(evaluation.stale.is_empty(), "{:?}", evaluation.stale);
    assert_eq!(evaluation.validated_scoped.len(), 2);
    assert_eq!(scoped_value(&evaluation, "X_MD-1_M-1"), Some("3"));
    assert_eq!(scoped_value(&evaluation, "X_MD-1_M-2"), Some("2"));

    // Only the first instance stores a value: the second keeps the program default, never
    // the sibling's 3.
    let evaluation = evaluate(&[("X_MD-1_M-1_MI-1_R-1", "3")], &instances);
    assert_eq!(scoped_value(&evaluation, "X_MD-1_M-1"), Some("3"));
    assert_eq!(scoped_value(&evaluation, "X_MD-1_M-2"), Some("1"));
}

/// An `MI-` counter that disagrees with the owning instance, and a `RefId` collision that
/// makes the owner ambiguous, are stale: no scoped value is validated for either.
#[test]
fn evaluator_refuses_mi_counter_mismatch_and_refid_collision() {
    let instances = [module_instance(1, "MD-1_M-1")];
    let evaluation = evaluate(&[("X_MD-1_M-1_MI-2_R-1", "3")], &instances);
    assert!(evaluation.validated_scoped.is_empty());
    assert_eq!(evaluation.stale.len(), 1);
    assert_eq!(scoped_value(&evaluation, "X_MD-1_M-1"), Some("1"));

    // Two instances claiming the same `RefId` and counter make the owner ambiguous
    // (ADR-0189 amended 2026-11-21 via `knx_core::resolve_module_owner`); an instance of
    // another module (`M-2`) is no owner of an `M-1` key either.
    let collision = [
        module_instance(1, "MD-1_M-1"),
        module_instance(2, "MD-1_M-1"),
        module_instance(3, "MD-1_M-2"),
    ];
    let evaluation = evaluate(&[("X_MD-1_M-1_MI-1_R-1", "3")], &collision);
    assert!(
        evaluation.validated_scoped.is_empty(),
        "an ambiguous owner is never first-matched"
    );
    assert_eq!(evaluation.stale.len(), 1);
    assert_eq!(scoped_value(&evaluation, "X_MD-1_M-1"), Some("1"));
}

/// A reached `<Module>` whose initial pass activates zero `ParameterRef`s is
/// still admitted for scoped input, and the second activation pass opens its
/// branch and writes the exact segment bytes (WP-07 empty-branch regression).
#[test]
fn scoped_choice_activates_initially_empty_supported_module_branch() {
    let program = two_instance_program().replace(
        "<Dynamic><ParameterRefRef RefId=\"X_MD-1_R-1\" /></Dynamic>",
        "<Dynamic><choose ParamRefId=\"X_MD-1_R-1\"><when test=\"3\"><ParameterRefRef RefId=\"X_MD-1_R-1\" /></when><when test=\"1\" /></choose></Dynamic>",
    );
    assert!(program.contains("<when test=\"3\">"));
    let instances = [
        module_instance(1, "MD-1_M-1"),
        module_instance(2, "MD-1_M-2"),
    ];

    // Control: default value 1 takes the empty branch in both instances.
    let (_dir, conn, request) = fixture_with_instances(&program, &instances);
    let control = build(&conn, &request).unwrap();
    assert_eq!(
        control.segment("S").unwrap().octets,
        expected_segment(&[]),
        "initially empty branches must write zero bytes"
    );

    // Scoped input 3 for instance 1 activates X_MD-1_R-1 at base 4 + offset 2 = 6;
    // instance 2 remains on its empty default branch.
    let (_dir, conn, mut request) = fixture_with_instances(&program, &instances);
    request
        .values
        .insert("X_MD-1_M-1_MI-1_R-1".into(), "3".into());
    let image = build(&conn, &request).unwrap();
    assert_eq!(
        image.segment("S").unwrap().octets,
        expected_segment(&[(6, 3)]),
        "scoped choice must open the initially empty module branch at octet 6"
    );

    // Negative control: same scoped key without module_instances authority refuses by name.
    let (_dir, conn, mut request) = fixture(&program);
    request
        .values
        .insert("X_MD-1_M-1_MI-1_R-1".into(), "3".into());
    let result = build(&conn, &request);
    assert!(
        matches!(&result, Err(ImageError::Value { parameter_ref, cause }) if parameter_ref == "X_MD-1_M-1_MI-1_R-1" && cause.contains("no module instance owns")),
        "missing authority: {result:?}"
    );
}

/// Standards S1 branch-sensitive regression: two distinct instances with
/// asymmetric bases (4 vs 10) and asymmetric scoped values ("3" vs "2") where
/// the scoped value changes which `<when>` branch is active. Removing or
/// bypassing the second `evaluate(&trees, &values)` in `activate_values` leaves
/// `X_MD-1_R-2` inactive (octet 7 == 0 instead of 2).
#[test]
fn scoped_choice_re_evaluates_branches_and_changes_exact_image_bytes() {
    let program = two_instance_program()
        .replace(
            "</Parameters>",
            "<Parameter Id=\"MP2\" Name=\"Branch param\" ParameterType=\"PT\" Value=\"2\"><Memory CodeSegment=\"S\" Offset=\"3\" BitOffset=\"0\" BaseOffset=\"Base\" /></Parameter></Parameters>",
        )
        .replace(
            "</ParameterRefs>",
            "<ParameterRef Id=\"X_MD-1_R-2\" RefId=\"MP2\" /></ParameterRefs>",
        )
        .replace(
            "<Dynamic><ParameterRefRef RefId=\"X_MD-1_R-1\" /></Dynamic>",
            "<Dynamic><ParameterRefRef RefId=\"X_MD-1_R-1\" /><choose ParamRefId=\"X_MD-1_R-1\"><when test=\"3\"><ParameterRefRef RefId=\"X_MD-1_R-2\" /></when><when test=\"1\" /><when test=\"2\" /></choose></Dynamic>",
        );
    assert!(program.contains("X_MD-1_R-2"));
    let instances = [
        module_instance(1, "MD-1_M-1"),
        module_instance(2, "MD-1_M-2"),
    ];

    // Control: defaults (1) keep X_MD-1_R-2 inactive in both instances.
    let (_dir, conn, request) = fixture_with_instances(&program, &instances);
    let control = build(&conn, &request).unwrap();
    assert_eq!(
        control.segment("S").unwrap().octets,
        expected_segment(&[(6, 1), (12, 1)]),
        "defaults activate only X_MD-1_R-1 at 6 and 12"
    );

    // Asymmetric scoped values: instance 1 ("3") opens branch activating MP2 at 4+3=7;
    // instance 2 ("2") stays on empty branch so 10+3=13 remains 0.
    let (_dir, conn, mut request) = fixture_with_instances(&program, &instances);
    request
        .values
        .insert("X_MD-1_M-1_MI-1_R-1".into(), "3".into());
    request
        .values
        .insert("X_MD-1_M-2_MI-1_R-1".into(), "2".into());
    let image = build(&conn, &request).unwrap();
    assert_eq!(
        image.segment("S").unwrap().octets,
        expected_segment(&[(6, 3), (7, 2), (12, 2)]),
        "second activation pass must activate MP2 at octet 7 for instance 1 only"
    );

    // Unscoped fallback discrimination: unscoped 2 reaches instance 2, while
    // instance 1's scoped 3 still wins and activates octet 7.
    let (_dir, conn, mut request) = fixture_with_instances(&program, &instances);
    request.values.insert(LOCAL_REF.into(), "2".into());
    request
        .values
        .insert("X_MD-1_M-1_MI-1_R-1".into(), "3".into());
    let image = build(&conn, &request).unwrap();
    assert_eq!(
        image.segment("S").unwrap().octets,
        expected_segment(&[(6, 3), (7, 2), (12, 2)]),
        "scoped 3 must beat unscoped 2 for branch activation in instance 1"
    );
}

/// Negative control: a `<Module>` declared inside an untaken outer `<when>`
/// branch is NOT entered during pass 1, so even with valid `module_instances`
/// authority its scoped key refuses by name (`not reached by this program's activation`).
#[test]
fn genuinely_unreached_module_in_untaken_outer_branch_refuses_by_name() {
    let program = two_instance_program()
        .replace(
            "</Static><Dynamic><ChannelIndependentBlock>",
            "<Parameters><Parameter Id=\"P_CTRL\" Name=\"Enable second\" ParameterType=\"PT\" Value=\"0\"><Memory CodeSegment=\"S\" Offset=\"0\" BitOffset=\"0\" /></Parameter></Parameters><ParameterRefs><ParameterRef Id=\"P_CTRL_R\" RefId=\"P_CTRL\" /></ParameterRefs></Static><Dynamic><ChannelIndependentBlock>",
        )
        .replace(
            "<Module Id=\"X_MD-1_M-2\" RefId=\"X_MD-1\"><NumericArg RefId=\"MD_A-1\" Value=\"10\" /></Module>",
            "<ParameterRefRef RefId=\"P_CTRL_R\" /><choose ParamRefId=\"P_CTRL_R\"><when test=\"1\"><Module Id=\"X_MD-1_M-2\" RefId=\"X_MD-1\"><NumericArg RefId=\"MD_A-1\" Value=\"10\" /></Module></when><when test=\"0\" /></choose>",
        );
    assert!(program.contains("P_CTRL_R"));
    let instances = [
        module_instance(1, "MD-1_M-1"),
        module_instance(2, "MD-1_M-2"),
    ];

    // P_CTRL_R defaults to 0 -> X_MD-1_M-2 is genuinely unreached.
    let (_dir, conn, mut request) = fixture_with_instances(&program, &instances);
    request
        .values
        .insert("X_MD-1_M-2_MI-1_R-1".into(), "3".into());
    let result = build(&conn, &request);
    assert!(
        matches!(&result, Err(ImageError::Value { parameter_ref, cause }) if parameter_ref == "X_MD-1_M-2_MI-1_R-1" && cause.contains("not reached by this program's activation")),
        "unreached outer-branch module must refuse by name: {result:?}"
    );

    // Positive control: enabling P_CTRL_R=1 reaches X_MD-1_M-2 and admits its scoped value.
    let (_dir, conn, mut request) = fixture_with_instances(&program, &instances);
    request.values.insert("P_CTRL_R".into(), "1".into());
    request
        .values
        .insert("X_MD-1_M-2_MI-1_R-1".into(), "3".into());
    let image = build(&conn, &request).unwrap();
    assert_eq!(
        image.segment("S").unwrap().octets,
        expected_segment(&[(0, 1), (6, 1), (12, 3)]),
        "enabling outer branch reaches X_MD-1_M-2 and writes 3 at octet 12"
    );
}

/// WP-07 defect 3 regression: a module-qualified key must name a local
/// `ParameterRef` declared in the *owning* `ModuleDef`'s `DynamicTree`, not
/// merely anywhere in the program. Positive control: the own-module ref
/// `X_MD-1_R-1` is admitted with exact full-segment bytes. Negative controls:
/// a program-level-only ref (`X_MD-1_R-2`) and a ref belonging only to another
/// `ModuleDef` refuse with the exact stored `parameter_ref` and a
/// declaration-specific cause.
#[test]
fn scoped_key_must_name_a_ref_declared_in_the_owning_module_def() {
    // Program-level parameter + ref (P_GLOBAL / X_MD-1_R-2) declared outside
    // any ModuleDef, plus a second ModuleDef (X_MD-2) owning its own ref.
    let program = two_instance_program()
        .replace(
            "</Parameters>",
            "<Parameter Id=\"MPG\" Name=\"Global param\" ParameterType=\"PT\" Value=\"1\"><Memory CodeSegment=\"S\" Offset=\"4\" BitOffset=\"0\" /></Parameter></Parameters>",
        )
        .replace(
            "</ParameterRefs>",
            "<ParameterRef Id=\"X_MD-1_R-2\" RefId=\"MPG\" /></ParameterRefs>",
        )
        .replace(
            "<Dynamic><ParameterRefRef RefId=\"X_MD-1_R-1\" /></Dynamic>",
            "<Dynamic><ParameterRefRef RefId=\"X_MD-1_R-1\" /><ParameterRefRef RefId=\"X_MD-1_R-1\" /></Dynamic>",
        )
        .replace(
            "</ModuleDefs>",
            "<ModuleDef Id=\"X_MD-2\" Name=\"other module\"><Static><Parameters><Parameter Id=\"MP2B\" Name=\"Other\" ParameterType=\"PT\" Value=\"1\"><Memory CodeSegment=\"S\" Offset=\"5\" BitOffset=\"0\" BaseOffset=\"Base\" /></Parameter></Parameters><ParameterRefs><ParameterRef Id=\"X_MD-1_R-3\" RefId=\"MP2B\" /></ParameterRefs></Static><Dynamic><ParameterRefRef RefId=\"X_MD-1_R-3\" /></Dynamic></ModuleDef></ModuleDefs>",
        );
    assert!(program.contains("X_MD-1_R-2") && program.contains("X_MD-1_R-3"));
    let instances = [
        module_instance(1, "MD-1_M-1"),
        module_instance(2, "MD-1_M-2"),
    ];

    // Positive control: own-module ref succeeds with exact full-segment bytes.
    let (_dir, conn, mut request) = fixture_with_instances(&program, &instances);
    request
        .values
        .insert("X_MD-1_M-1_MI-1_R-1".into(), "3".into());
    let image = build(&conn, &request).unwrap();
    assert_eq!(
        image.segment("S").unwrap().octets,
        expected_segment(&[(6, 3), (12, 1)]),
        "own-module scoped 3 at octet 6; sibling default at 12; program-level ref inactive"
    );

    // Negative: program-level-only ref refuses, naming the stored key.
    let (_dir, conn, mut request) = fixture_with_instances(&program, &instances);
    request
        .values
        .insert("X_MD-1_M-1_MI-1_R-2".into(), "3".into());
    let result = build(&conn, &request);
    assert!(
        matches!(&result, Err(ImageError::Value { parameter_ref, cause }) if parameter_ref == "X_MD-1_M-1_MI-1_R-2" && cause == "X_MD-1_R-2 is not declared in module X_MD-1"),
        "program-level-only ref must refuse: {result:?}"
    );

    // Negative: ref owned only by another ModuleDef refuses the same way.
    let (_dir, conn, mut request) = fixture_with_instances(&program, &instances);
    request
        .values
        .insert("X_MD-1_M-1_MI-1_R-1".into(), "3".into());
    request
        .values
        .insert("X_MD-1_M-2_MI-1_R-1".into(), "2".into());
    // X_MD-1_R-3 scoped onto the X_MD-1 instance: not declared in X_MD-1.
    request
        .values
        .insert("X_MD-1_M-1_MI-1_R-3".into(), "3".into());
    let result = build(&conn, &request);
    assert!(
        matches!(&result, Err(ImageError::Value { parameter_ref, cause }) if parameter_ref == "X_MD-1_M-1_MI-1_R-3" && cause == "X_MD-1_R-3 is not declared in module X_MD-1"),
        "other-ModuleDef ref must refuse: {result:?}"
    );
}

/// WP-07 defect 4 regression: a range/type refusal on a module-qualified key
/// must carry the exact stored source id (`X_MD-1_M-1_MI-1_R-1`), not the
/// declared local id (`X_MD-1_R-1`), while preserving the cause verbatim.
#[test]
fn scoped_key_range_and_type_refusals_carry_the_exact_stored_source_id() {
    let program = two_instance_program();
    let instances = [
        module_instance(1, "MD-1_M-1"),
        module_instance(2, "MD-1_M-2"),
    ];

    // Valid control: 3 is within PT 0..=3 and writes octet 6.
    let (_dir, conn, mut request) = fixture_with_instances(&program, &instances);
    request
        .values
        .insert("X_MD-1_M-1_MI-1_R-1".into(), "3".into());
    let image = build(&conn, &request).unwrap();
    assert_eq!(
        image.segment("S").unwrap().octets,
        expected_segment(&[(6, 3), (12, 1)]),
        "valid control writes 3 at octet 6"
    );

    // Out-of-range: 9 > maxInclusive 3 refuses with the stored key, not R-1.
    let (_dir, conn, mut request) = fixture_with_instances(&program, &instances);
    request
        .values
        .insert("X_MD-1_M-1_MI-1_R-1".into(), "9".into());
    let result = build(&conn, &request);
    assert!(
        matches!(&result, Err(ImageError::Value { parameter_ref, cause }) if parameter_ref == "X_MD-1_M-1_MI-1_R-1" && cause.contains("outside")),
        "range refusal must name the stored key: {result:?}"
    );

    // Non-numeric type error: "abc" is not an unsigned number; the stored id
    // is preserved and the cause is the verbatim type message.
    let (_dir, conn, mut request) = fixture_with_instances(&program, &instances);
    request
        .values
        .insert("X_MD-1_M-1_MI-1_R-1".into(), "abc".into());
    let result = build(&conn, &request);
    assert!(
        matches!(&result, Err(ImageError::Value { parameter_ref, cause }) if parameter_ref == "X_MD-1_M-1_MI-1_R-1" && cause.contains("not an unsigned number")),
        "type refusal must name the stored key: {result:?}"
    );
}

/// Standards D36: three distinct value sources — own scoped value > supplied
/// unscoped value > product default — each observable at its own instance,
/// never leaking across sibling instances, asserted as exact full segments.
#[test]
fn d36_three_distinct_value_sources_scoped_beats_unscoped_beats_default() {
    let program = two_instance_program();
    let instances = [
        module_instance(1, "MD-1_M-1"),
        module_instance(2, "MD-1_M-2"),
    ];

    // All three sources at once: instance 1 gets its scoped 3, the unscoped
    // value 2 reaches instance 2 (which has no scoped key), and the product
    // default 1 would land only where neither applies.
    let (_dir, conn, mut request) = fixture_with_instances(&program, &instances);
    request.values.insert(LOCAL_REF.into(), "2".into());
    request
        .values
        .insert("X_MD-1_M-1_MI-1_R-1".into(), "3".into());
    let image = build(&conn, &request).unwrap();
    assert_eq!(
        image.segment("S").unwrap().octets,
        expected_segment(&[(6, 3), (12, 2)]),
        "scoped 3 at octet 6 (own scoped wins), unscoped 2 at octet 12, no default anywhere"
    );

    // Only the unscoped value: both instances take it (2 at 6 and 12), no
    // default, no cross-instance leak of a scoped value that does not exist.
    let (_dir, conn, mut request) = fixture_with_instances(&program, &instances);
    request.values.insert(LOCAL_REF.into(), "2".into());
    let image = build(&conn, &request).unwrap();
    assert_eq!(
        image.segment("S").unwrap().octets,
        expected_segment(&[(6, 2), (12, 2)]),
        "unscoped 2 reaches every instance at its own base"
    );

    // Only the product default: no supplied value at all.
    let (_dir, conn, request) = fixture_with_instances(&program, &instances);
    let image = build(&conn, &request).unwrap();
    assert_eq!(
        image.segment("S").unwrap().octets,
        expected_segment(&[(6, 1), (12, 1)]),
        "product default 1 at both bases"
    );

    // Scoped on instance 2 only: instance 1 must NOT see the sibling's
    // scoped value — it falls back to the unscoped/default, never leaks.
    let (_dir, conn, mut request) = fixture_with_instances(&program, &instances);
    request
        .values
        .insert("X_MD-1_M-2_MI-1_R-1".into(), "2".into());
    let image = build(&conn, &request).unwrap();
    assert_eq!(
        image.segment("S").unwrap().octets,
        expected_segment(&[(6, 1), (12, 2)]),
        "sibling scoped 2 at octet 12 only; octet 6 stays at the default 1"
    );
}

/// Real products name the argument by its `Id` (`Memory/@BaseOffset` is an IDREF).
#[test]
fn base_offset_resolves_by_argument_id() {
    let xml = PROGRAM.replace(r#"BaseOffset="Base""#, r#"BaseOffset="MD_A-1""#);
    let (_dir, conn, request) = fixture(&xml);
    let image = build(&conn, &request).unwrap();
    assert_eq!(image.segment("S").unwrap().octets[6], 1);
}

/// Two static `Module`s of `MD` binding `Base` 10 and 20; the module object
/// has local `Number` 2 and takes its base from `Base` (by argument Id).
fn numbered_program(second_base: &str) -> String {
    PROGRAM
        .replace(
            "</ParameterRefs>\n</Static>",
            r#"</ParameterRefs>
<ComObjects><ComObject Id="MD_O-2" Name="m" Text="m" Number="2" BaseNumber="MD_A-1" FunctionText="" ObjectSize="1 Bit" ReadFlag="Disabled" WriteFlag="Enabled" CommunicationFlag="Enabled" TransmitFlag="Disabled" UpdateFlag="Disabled" ReadOnInitFlag="Disabled" /></ComObjects>
<ComObjectRefs><ComObjectRef Id="MD_O-2_R-1" RefId="MD_O-2" /></ComObjectRefs>
</Static>"#,
        )
        .replace(
            r#"<Dynamic><ParameterRefRef RefId="MP_R" /></Dynamic>"#,
            r#"<Dynamic><ParameterRefRef RefId="MP_R" /><ComObjectRefRef RefId="MD_O-2_R-1" /></Dynamic>"#,
        )
        .replace(
            r#"<Module Id="MI_M-1" RefId="MD"><NumericArg RefId="MD_A-1" Value="4" /></Module>"#,
            &format!(
                r#"<Module Id="MI_M-1" RefId="MD"><NumericArg RefId="MD_A-1" Value="10" /></Module><Module Id="MI_M-2" RefId="MD"><NumericArg RefId="MD_A-1" Value="{second_base}" /></Module>"#
            ),
        )
}

/// Each active module object's number, by `Module/@Id`.
fn module_object_numbers(xml: &str) -> Vec<(String, Result<u16, String>)> {
    let (_dir, conn, _) = fixture(xml);
    let code = knx_productdb::code::load_program_code(&conn, ID)
        .unwrap()
        .unwrap();
    let evaluation = evaluate_device(&conn, ID, Vec::new(), &[]).unwrap();
    let mut numbers: Vec<_> = evaluation
        .activation
        .com_object_refs
        .iter()
        .filter_map(|active| {
            let scope = active.scope.as_ref()?;
            let view = knx_productdb::query::com_object_view(&conn, ID, &active.ref_id, None)
                .unwrap()
                .unwrap();
            let number = knx_productdb::image::module_object_number(
                &conn,
                ID,
                &code,
                &active.ref_id,
                scope,
                &view,
            );
            Some((
                scope.module_id.clone().unwrap_or_default(),
                number.map_err(|e| e.to_string()),
            ))
        })
        .collect();
    numbers.sort();
    numbers
}

#[test]
fn a_module_object_is_numbered_by_its_base_argument_plus_its_local_number() {
    assert_eq!(
        module_object_numbers(&numbered_program("20")),
        [
            ("MI_M-1".to_string(), Ok(12)),
            ("MI_M-2".to_string(), Ok(22))
        ]
    );
}

#[test]
fn an_unusable_module_object_number_is_refused_by_name() {
    for (base, cause) in [
        ("x", "BaseNumber argument"),
        ("65534", "65534 + 2 exceeds 65535"),
        ("4294967295", "4294967295 + 2 exceeds 65535"),
    ] {
        let numbers = module_object_numbers(&numbered_program(base));
        let (_, second) = &numbers[1];
        assert!(
            matches!(second, Err(e) if e.contains(cause)),
            "{base}: {numbers:?}"
        );
    }
}
