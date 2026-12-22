//! Compares independent written links and flags without whole-image admission or row guessing.

use crate::AppState;
use chrono::SecondsFormat;
use knx_core::commissioning::parameter_baseline::{
    LinkBaseline, ParameterBaseline, WrittenObjectFlags,
};
use knx_core::{DeviceId, Project};
use knx_productdb::enrich::com_object_lookup_id;
use knx_projection::{
    DownloadComparisonState as State, DownloadFlagDifference, DownloadLinkDifference,
    DownloadObjectDifference, DownloadObjectFlags, DownloadSection, ObjectLastDownload,
};
use std::collections::{BTreeMap, BTreeSet};

/// Detached under the project lock together with the detail and baseline records.
pub(crate) struct ComparisonInput {
    project: Project,
    device: DeviceId,
    parameter: Option<ParameterBaseline>,
    links: Option<LinkBaseline>,
}
impl ComparisonInput {
    pub(crate) fn collect(state: &AppState, project: &Project, device: DeviceId) -> Self {
        let baselines = state
            .parameter_baselines
            .lock()
            .expect("state mutex poisoned");
        Self {
            project: project.clone(),
            device,
            parameter: baselines.get(device).cloned(),
            links: baselines.get_links(device).cloned(),
        }
    }
}
fn section(state: State) -> DownloadSection {
    DownloadSection { state, at: None }
}
fn flags(value: WrittenObjectFlags) -> DownloadObjectFlags {
    DownloadObjectFlags {
        read: value.read,
        write: value.write,
        transmit: value.transmit,
        update: value.update,
        communication: value.communication,
        read_on_init: value.read_on_init,
    }
}

pub(crate) fn last_download(state: &AppState, input: &ComparisonInput) -> ObjectLastDownload {
    let unavailable = || compare(None, input);
    let Some(owner) = &state.product_db else {
        return unavailable();
    };
    owner
        .with_read(|conn| Ok::<_, std::convert::Infallible>(compare(Some(conn), input)))
        .ok()
        .and_then(Result::ok)
        .unwrap_or_else(unavailable)
}

fn compare(
    conn: Option<&knx_productdb::Connection>,
    input: &ComparisonInput,
) -> ObjectLastDownload {
    let mut result = ObjectLastDownload {
        links: section(State::Absent),
        flags: section(State::Absent),
        differing: Vec::new(),
        instances: BTreeMap::new(),
        differing_objects: 0,
        no_selected_row: 0,
    };
    let Some(instance) = input.project.devices.get(input.device) else {
        return result;
    };
    let stored_flags = input
        .parameter
        .as_ref()
        .and_then(|baseline| baseline.object_flags.as_ref());
    if input.links.is_none() && stored_flags.is_none() {
        return result;
    }
    let program = conn.and_then(|conn| {
        knx_productdb::query::resolve_program(conn, &instance.program_ref)
            .ok()
            .flatten()
    });
    let usable = |stored_program: &str| match program.as_deref() {
        None => State::ProductUnavailable,
        Some(program) if program != stored_program => State::OtherProgram,
        Some(_) if instance.address.is_none() => State::CurrentUnreadable,
        Some(_) => State::Usable,
    };
    if let Some(baseline) = &input.links {
        result.links = section(usable(&baseline.program_id));
    }
    if stored_flags.is_some() {
        result.flags = section(usable(
            &input
                .parameter
                .as_ref()
                .expect("flags have a header")
                .program_id,
        ));
    }
    let mut differing: BTreeMap<u16, DownloadObjectDifference> = BTreeMap::new();
    let entry = |number| DownloadObjectDifference {
        number,
        instance_id: None,
        links: Vec::new(),
        flags: None,
    };
    if result.links.state == State::Usable {
        // Use only the writer's table mapping, not priority/size or flag admission.
        let current = knx_productdb::image_request::links(&input.project, input.device);
        let module_link = instance
            .com_objects
            .iter()
            .filter_map(|id| input.project.devices.com_object(*id))
            .any(|object| object.module_instance.is_some() && !object.links.is_empty());
        if let (Ok(current), false) = (current, module_link) {
            let baseline = input.links.as_ref().expect("usable links have a header");
            result.links.at = Some(baseline.at.to_rfc3339_opts(SecondsFormat::AutoSi, true));
            let was: BTreeMap<_, _> = baseline
                .links
                .iter()
                .map(|link| {
                    (
                        (u16::from(link.object), link.group_address.raw()),
                        link.sending,
                    )
                })
                .collect();
            let now: BTreeMap<_, _> = current
                .iter()
                .map(|link| ((link.object, link.group_address.raw()), link.sending))
                .collect();
            let keys: BTreeSet<_> = was.keys().chain(now.keys()).copied().collect();
            for (number, address) in keys {
                if was.get(&(number, address)) != now.get(&(number, address)) {
                    differing
                        .entry(number)
                        .or_insert_with(|| entry(number))
                        .links
                        .push(DownloadLinkDifference {
                            group_address: address,
                            downloaded: was.get(&(number, address)).copied(),
                            current: now.get(&(number, address)).copied(),
                        });
                }
            }
        } else {
            result.links = section(State::CurrentUnreadable);
        }
    }
    // Resolve exact active reference provenance once, even if flags are unknown: link row
    // attribution may use it, but an error never suppresses an independently usable link verdict.
    let active = conn
        .zip(program.as_deref())
        .ok_or(State::ProductUnavailable)
        .and_then(|(conn, program)| {
            let mut lookup = BTreeSet::new();
            for id in &instance.com_objects {
                let object = input
                    .project
                    .devices
                    .com_object(*id)
                    .ok_or(State::CurrentUnreadable)?;
                if object.module_instance.is_none()
                    && !lookup.insert(com_object_lookup_id(program, &object.source.ets_id, false))
                {
                    return Err(State::CurrentUnreadable);
                }
            }
            let values =
                knx_productdb::image_request::chosen_parameter_values(&input.project, input.device)
                    .map_err(|_| State::CurrentUnreadable)?;
            let overrides =
                knx_productdb::image_request::flag_overrides(&input.project, input.device, program)
                    .map_err(|_| State::CurrentUnreadable)?;
            knx_productdb::image::resolve_effective_object_flags_with_refs(
                conn,
                program,
                &values,
                &overrides,
                &input
                    .project
                    .devices
                    .module_instances()
                    .filter(|m| m.device == input.device)
                    .cloned()
                    .collect::<Vec<_>>(),
            )
            .map_err(|error| match error {
                knx_productdb::image::ImageError::Database(_)
                | knx_productdb::image::ImageError::UnknownProgram(_)
                | knx_productdb::image::ImageError::Code(
                    knx_productdb::code::CodeError::Database(_)
                    | knx_productdb::code::CodeError::MissingSource { .. },
                ) => State::ProductUnavailable,
                _ => State::CurrentUnreadable,
            })
        });
    if result.flags.state == State::Usable {
        if let Ok(active) = &active {
            let baseline = input
                .parameter
                .as_ref()
                .expect("usable flags have a header");
            result.flags.at = Some(baseline.at.to_rfc3339_opts(SecondsFormat::AutoSi, true));
            let was: BTreeMap<u16, WrittenObjectFlags> = stored_flags
                .expect("usable flags are known")
                .iter()
                .map(|(number, flags)| (u16::from(*number), *flags))
                .collect();
            let now: BTreeMap<u16, WrittenObjectFlags> = active
                .iter()
                .map(|(number, active)| (*number, active.flags.into()))
                .collect();
            let numbers: BTreeSet<_> = was.keys().chain(now.keys()).copied().collect();
            for number in numbers {
                if was.get(&number) != now.get(&number) {
                    differing
                        .entry(number)
                        .or_insert_with(|| entry(number))
                        .flags = Some(DownloadFlagDifference {
                        downloaded: was.get(&number).copied().map(flags),
                        current: now.get(&number).copied().map(flags),
                    });
                }
            }
        } else {
            result.flags = section(*active.as_ref().expect_err("no current flags"));
        }
    }
    for (number, difference) in &mut differing {
        let rows: Vec<_> = instance
            .com_objects
            .iter()
            .filter_map(|id| input.project.devices.com_object(*id))
            .filter(|object| object.module_instance.is_none() && object.number == *number)
            .collect();
        let linked: Vec<_> = rows
            .iter()
            .filter(|object| !object.links.is_empty())
            .collect();
        let selected = match linked.as_slice() {
            [object] => Some(object.id.0),
            [] => active
                .as_ref()
                .ok()
                .and_then(|active| active.get(number))
                .and_then(|active| {
                    let program = program.as_deref()?;
                    let matching: Vec<_> = rows
                        .iter()
                        .filter(|object| {
                            com_object_lookup_id(program, &object.source.ets_id, false)
                                == active.ref_id
                        })
                        .collect();
                    match matching.as_slice() {
                        [object] => Some(object.id.0),
                        _ => None,
                    }
                }),
            _ => None,
        };
        difference.instance_id = selected;
        if let Some(id) = selected {
            result.instances.insert(id, difference.clone());
        } else {
            result.no_selected_row += 1;
        }
    }
    result.differing = differing.into_values().collect();
    result.differing_objects = result.differing.len();
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use knx_core::{
        CompletionStatus, DeviceInstance, IndividualAddress, Installation, InstallationId,
        Language, ModuleInstance, ModuleInstanceId, ParameterInstance, ParameterInstanceId,
        SourceRef, Topology,
    };

    const PROGRAM_ID: &str = "M-0002_A-0002-01-0000";
    const HARDWARE_TO_PROGRAM: &str = "M-0002_H-1-1_HP-0002-01-0000";
    const SCOPED_PARAM_KEY: &str = "X_MD-1_M-1_MI-1_R-1";

    /// Synthetic product program with a module-scoped parameter (`X_MD-1_R-1`
    /// instantiated as `X_MD-1_M-1` and `X_MD-1_M-2`) and one program-level
    /// `ComObjectRef` (`P_MO-R`, object 1) so effective flag resolution is
    /// directly observable through `compare`.
    const PROGRAM_XML: &str = r#"<KNX xmlns="http://knx.org/xml/project/11"><ManufacturerData><Manufacturer RefId="M-0002">
<ApplicationPrograms><ApplicationProgram Id="M-0002_A-0002-01-0000" Name="Synthetic" ApplicationNumber="1"
ApplicationVersion="1" MaskVersion="MV-0701" LoadProcedureStyle="ProductProcedure"><Static>
<Code><AbsoluteSegment Id="S" Address="17408" Size="32"><Data>AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=</Data></AbsoluteSegment></Code>
<ParameterTypes><ParameterType Id="PT" Name="Mode"><TypeNumber SizeInBit="8" Type="unsignedInt" minInclusive="0" maxInclusive="3" /></ParameterType></ParameterTypes>
<ModuleDefs><ModuleDef Id="X_MD-1" Name="module">
<Arguments><Argument Id="MD_A-1" Name="Base" /></Arguments>
<Static>
<Parameters><Parameter Id="MP" Name="Module param" ParameterType="PT" Value="1"><Memory CodeSegment="S" Offset="2" BitOffset="0" BaseOffset="Base" /></Parameter></Parameters>
<ParameterRefs><ParameterRef Id="X_MD-1_R-1" RefId="MP" /></ParameterRefs>
</Static>
<Dynamic><ParameterRefRef RefId="X_MD-1_R-1" /></Dynamic>
</ModuleDef></ModuleDefs>
<ComObjectTable CodeSegment="S" Offset="28"><ComObject Id="P_MO" Number="1" ObjectSize="1 Byte" ReadFlag="Enabled" WriteFlag="Disabled" CommunicationFlag="Enabled" TransmitFlag="Enabled" UpdateFlag="Disabled" ReadOnInitFlag="Disabled" /></ComObjectTable>
<ComObjectRefs><ComObjectRef Id="P_MO-R" RefId="P_MO" /></ComObjectRefs>
</Static><Dynamic><ComObjectRefRef RefId="P_MO-R" /><ChannelIndependentBlock><Module Id="X_MD-1_M-1" RefId="X_MD-1"><NumericArg RefId="MD_A-1" Value="4" /></Module><Module Id="X_MD-1_M-2" RefId="X_MD-1"><NumericArg RefId="MD_A-1" Value="10" /></Module></ChannelIndependentBlock></Dynamic>
</ApplicationProgram></ApplicationPrograms></Manufacturer></ManufacturerData></KNX>"#;

    fn product_db() -> (tempfile::TempDir, knx_productdb::Connection) {
        let dir = tempfile::tempdir().expect("tempdir");
        let conn =
            knx_productdb::open_and_migrate(&dir.path().join("products.sqlite")).expect("db");
        knx_productdb::ingest_file(&conn, "M-0002/synthetic.xml", PROGRAM_XML.as_bytes())
            .expect("ingest");
        conn.execute_batch(&format!(
            "PRAGMA foreign_keys = OFF;
             INSERT INTO hardware2program (id, manufacturer_id, hardware_id, application_program_ref, source_sha256)
             VALUES ('{HARDWARE_TO_PROGRAM}', 'M-0002', 'M-0002_H-1', '{PROGRAM_ID}', 'fixture');"
        ))
        .expect("hardware2program row");
        (dir, conn)
    }

    fn module_instance(id: u32, device: DeviceId, source: &str) -> ModuleInstance {
        ModuleInstance {
            id: ModuleInstanceId(id),
            device,
            source: SourceRef {
                path: "synthetic".into(),
                ets_id: source.into(),
            },
            instance_ets_id: format!("{source}_MI-1"),
            repeat_index: String::new(),
            arguments: vec![],
        }
    }

    fn baseline(flags: WrittenObjectFlags) -> ParameterBaseline {
        ParameterBaseline {
            program_id: PROGRAM_ID.into(),
            values: BTreeMap::new(),
            scoped_values: BTreeMap::new(),
            object_flags: Some(BTreeMap::from([(1u8, flags)])),
            at: Utc::now(),
        }
    }

    fn comparison_input(
        instances: &[ModuleInstance],
        stored_flags: WrittenObjectFlags,
    ) -> ComparisonInput {
        let mut project = Project::new(Language("en".into()));
        project.devices.insert(DeviceInstance {
            id: DeviceId(1),
            source: SourceRef {
                path: "synthetic".into(),
                ets_id: "DEV-1".into(),
            },
            name: "Synthetic".into(),
            description: None,
            address: Some("1.1.1".parse::<IndividualAddress>().unwrap()),
            product_ref: String::new(),
            program_ref: HARDWARE_TO_PROGRAM.into(),
            commissioning: Default::default(),
            visibility_calculated: true,
            com_objects: vec![],
            binary_data: vec![],
        });
        for instance in instances {
            project.devices.insert_module_instance(instance.clone());
        }
        project.installations.push(Installation {
            id: InstallationId(0),
            name: "Main".into(),
            default_line: None,
            multicast_address: None,
            completion: CompletionStatus::FinishedDesign,
            topology: Topology {
                areas: vec![],
                lines: vec![],
                unassigned: vec![],
            },
            buildings: vec![],
            group_ranges: vec![],
            group_addresses: vec![],
            parameters: vec![ParameterInstance {
                id: ParameterInstanceId(1),
                device: DeviceId(1),
                source: SourceRef {
                    path: "synthetic".into(),
                    ets_id: SCOPED_PARAM_KEY.into(),
                },
                raw: "3".into(),
            }],
        });
        ComparisonInput {
            project,
            device: DeviceId(1),
            parameter: Some(baseline(stored_flags)),
            links: None,
        }
    }

    const CURRENT_FLAGS: WrittenObjectFlags = WrittenObjectFlags {
        read: true,
        write: false,
        transmit: true,
        update: false,
        communication: true,
        read_on_init: None,
    };

    #[test]
    fn scoped_parameter_with_owning_device_module_instance_is_usable_and_compares_flags() {
        let (_dir, conn) = product_db();
        let owned = [module_instance(1, DeviceId(1), "MD-1_M-1")];

        // Differing baseline (write=true vs current write=false) is usable and reports the diff.
        let differing_baseline = WrittenObjectFlags {
            write: true,
            ..CURRENT_FLAGS
        };
        let input = comparison_input(&owned, differing_baseline);
        let result = compare(Some(&conn), &input);
        assert_eq!(
            result.flags.state,
            State::Usable,
            "owning device module instance must admit scoped parameter value"
        );
        assert!(result.flags.at.is_some());
        assert_eq!(result.differing_objects, 1);
        assert_eq!(result.differing.len(), 1);
        assert_eq!(result.differing[0].number, 1);
        let flag_diff = result.differing[0]
            .flags
            .as_ref()
            .expect("expected flag diff for object 1");
        assert_eq!(flag_diff.downloaded, Some(flags(differing_baseline)));
        assert_eq!(flag_diff.current, Some(flags(CURRENT_FLAGS)));

        // Matching baseline is usable with zero differing objects.
        let matching_input = comparison_input(&owned, CURRENT_FLAGS);
        let matching = compare(Some(&conn), &matching_input);
        assert_eq!(matching.flags.state, State::Usable);
        assert!(matching.flags.at.is_some());
        assert_eq!(matching.differing_objects, 0);
        assert!(matching.differing.is_empty());
    }

    #[test]
    fn scoped_parameter_without_module_instance_authority_is_current_unreadable() {
        let (_dir, conn) = product_db();
        let input = comparison_input(&[], CURRENT_FLAGS);
        let result = compare(Some(&conn), &input);
        assert_eq!(
            result.flags.state,
            State::CurrentUnreadable,
            "missing module instance authority must refuse scoped parameter value"
        );
        assert!(result.flags.at.is_none());
        assert_eq!(result.differing_objects, 0);
        assert!(result.differing.is_empty());
    }

    #[test]
    fn scoped_parameter_with_other_device_module_instance_is_current_unreadable() {
        let (_dir, conn) = product_db();
        let other_device = [module_instance(1, DeviceId(2), "MD-1_M-1")];
        let input = comparison_input(&other_device, CURRENT_FLAGS);
        let result = compare(Some(&conn), &input);
        assert_eq!(
            result.flags.state,
            State::CurrentUnreadable,
            "module instance owned by another device must not authorize input.device"
        );
        assert!(result.flags.at.is_none());
        assert_eq!(result.differing_objects, 0);
        assert!(result.differing.is_empty());
    }
}
