//! What a finished or failed bus write means for a device's programming belief (P3, ADR-0129).
//!
//! The server reports how a download or an individual-address programming
//! ended; this module decides which parts become programmed and which become
//! pending, and applies that to the project outside the undo history (a write
//! to a device is not an edit and cannot be undone). Pure apart from the
//! project and stack it is handed.

use chrono::{DateTime, Utc};
use knx_core::commissioning::parameter_baseline::{
    BaselineChange, BaselineEdit, BaselineLink, LinkBaseline, LinkBaselineChange, ObjectFlagValues,
    ParameterBaseline, ParameterValues, ScopedParameterValues,
};
use knx_core::commissioning::partial_memory_download::PartialDownloadParts;
use knx_core::commissioning::pending::{ProgrammingChange, ProgrammingParts};
use knx_core::{CommandStack, DeviceId, IndividualAddress, Project};
use knx_productdb::image::ImageRequest;

/// How a download ended, as far as the device is concerned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DownloadEnd {
    /// Every step ran and every block was read back.
    Completed,
    /// The run stopped after a write may have reached the device.
    Interrupted(ProgrammingParts),
    /// Nothing reached the device.
    NothingWritten,
}

/// How an individual-address programming ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddressEnd {
    /// The device answers at the new address (written now or already held).
    Programmed,
    /// The address may have been written but the device was not confirmed
    /// at it.
    Uncertain,
    /// Nothing was written.
    NothingWritten,
}

/// The belief change one bus write leads to.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Settlement {
    /// Parts the device now holds as the project states them.
    pub programmed: ProgrammingParts,
    /// Parts the device may hold something else for.
    pub pending: ProgrammingParts,
    /// Parts whose device content this write changed or confirmed: no undo
    /// or redo may restore an older \"programmed\" claim about them.
    pub touched: ProgrammingParts,
    /// What becomes of the device's parameter baseline (ADR-0173 §3). It
    /// tells "completed, project edited during the run" (record) from
    /// "changed source" or "interrupted" (remove), which all leave
    /// `programmed.parameters` false.
    pub parameter_baseline: BaselineChange,
    /// Independent Group-addresses evidence, never refreshed by a Parameters-only run.
    pub link_baseline: LinkBaselineChange,
}

/// The written request's parameter values as a completed run's image was
/// built from them: every unscoped `ParameterRef` of `written.program_id`
/// with its default resolved, read in the catalogue lease that proved the
/// source unchanged (ADR-0173 §1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrittenParameters {
    pub values: ParameterValues,
    /// Module-scoped values the written request carried, decomposed into
    /// `(Module/@Id, ParameterRef id)` by the write side's
    /// `instance_counter` authority (ADR-0189); empty when the run wrote
    /// none (WP-37). Recorded verbatim in the baseline, never merged into
    /// `values`.
    pub scoped_values: ScopedParameterValues,
    /// Effective flags resolved in the same source-proving lease; None is unknown.
    pub object_flags: Option<ObjectFlagValues>,
    /// The settlement time the baseline records.
    pub at: DateTime<Utc>,
}

/// The parts a download writes into device memory: a complete download the
/// application with its parameters and tables, a partial one what it names.
pub fn written_parts(partial: Option<PartialDownloadParts>) -> ProgrammingParts {
    match partial {
        None => ProgrammingParts {
            address: false,
            application: true,
            parameters: true,
            group_addresses: true,
        },
        Some(parts) => ProgrammingParts {
            parameters: parts.parameters,
            group_addresses: parts.group_addresses,
            ..ProgrammingParts::NONE
        },
    }
}

/// Parts a run may have changed through its one-based last started step.
/// The failing step counts too: a missing reply does not prove no write.
pub fn attempted_parts(
    plan: &knx_core::commissioning::memory_download::MemoryDownloadPlan,
    partial: Option<PartialDownloadParts>,
    through: Option<usize>,
) -> ProgrammingParts {
    use knx_core::commissioning::load_control_memory::MemoryLoadStateMachine as Machine;
    use knx_core::commissioning::memory_download::MemoryDownloadStep as Step;

    let scheduled = written_parts(partial);
    let Some(through) = through.filter(|step| *step <= plan.steps.len()) else {
        return scheduled;
    };
    let mut active = None;
    let mut attempted = ProgrammingParts::NONE;
    for step in plan.steps.iter().take(through) {
        let changed = match step {
            Step::LoadRecord(record) => {
                let parts = match record.machine() {
                    Machine::AddressTable | Machine::AssociationTable => ProgrammingParts {
                        group_addresses: true,
                        ..ProgrammingParts::NONE
                    },
                    Machine::ApplicationProgram | Machine::PeiProgram => ProgrammingParts {
                        application: partial.is_none(),
                        parameters: true,
                        ..ProgrammingParts::NONE
                    },
                };
                active = Some(parts);
                parts
            }
            Step::WriteMemory { .. } => active.unwrap_or(scheduled),
            // Parameters placed in properties, and a master reset, which
            // erases parameters (erase code 5) or links (6): both may leave
            // the device's parameters and group links in another state.
            Step::WritePropertyParameters { .. } => {
                active = None;
                ProgrammingParts {
                    parameters: true,
                    ..ProgrammingParts::NONE
                }
            }
            Step::MasterResetCommand { .. } => {
                active = None;
                ProgrammingParts {
                    parameters: true,
                    group_addresses: true,
                    ..ProgrammingParts::NONE
                }
            }
            // A product's fixed property write programs no part itself.
            Step::Connect
            | Step::CompareProperty { .. }
            | Step::WriteProperty { .. }
            | Step::Delay { .. }
            | Step::RequireLoaded(_)
            | Step::RequireExemplar(_)
            | Step::Restart
            | Step::Disconnect => {
                active = None;
                ProgrammingParts::NONE
            }
        };
        attempted = attempted.union(changed);
    }
    attempted.intersection(scheduled)
}

/// The parts whose content in `now` equals what `written` sent. A part is
/// only current if everything it is built from is: parameters need the same
/// application, the group address tables also the same parameters (they
/// decide which objects exist) and the same individual address.
pub fn still_current(written: &ImageRequest, now: &ImageRequest) -> ProgrammingParts {
    let address = written.individual_address == now.individual_address;
    let application = written.program_id == now.program_id;
    // The object flags travel with the parameters: the group object table
    // lies in the application program's memory (see `ProgrammingContent`).
    let parameters =
        application && written.values == now.values && written.flag_overrides == now.flag_overrides;
    let group_addresses = parameters && address && written.links == now.links;
    ProgrammingParts {
        address,
        application,
        parameters,
        group_addresses,
    }
}

/// Whether the product source, read when a run ends, still plans exactly the
/// plan that ran. It decides only the memory parts; the address is the
/// project's own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourcePlan {
    /// Planning the written request again yields the plan that ran.
    Unchanged,
    /// The plan differs, or the source is gone, unreadable or refuses.
    ChangedOrUnknown,
}

/// The settlement for a download. `now` is the request the project yields
/// when the run ends (`None` if it yields none any more); only a completed
/// run makes anything programmed, and only what is still current. A
/// complete download also confirms the address it reached the device at.
/// A `source` that is not [`SourcePlan::Unchanged`] leaves the memory parts
/// the run wrote pending: the run's bytes are not what the product data
/// says now.
///
/// The parameter baseline follows ADR-0173 §3: a completed run with
/// Parameters in scope records `resolved` when the source is unchanged, even
/// if the project changed during the run, and removes it otherwise (also
/// when `resolved` could not be read); an interrupted run removes it only if
/// it attempted the parameters; every other end keeps it. Links follow their own
/// Group-addresses scope and attempted set; `at` remains available when parameter
/// resolution fails, so a completed link write is still recorded.
pub fn settle_download(
    partial: Option<PartialDownloadParts>,
    end: DownloadEnd,
    written: &ImageRequest,
    now: Option<&ImageRequest>,
    source: SourcePlan,
    resolved: Option<WrittenParameters>,
    at: DateTime<Utc>,
) -> Settlement {
    let memory = written_parts(partial);
    match end {
        DownloadEnd::NothingWritten => Settlement::default(),
        DownloadEnd::Interrupted(attempted) => Settlement {
            programmed: ProgrammingParts::NONE,
            pending: attempted.intersection(memory),
            touched: attempted.intersection(memory),
            parameter_baseline: if attempted.intersection(memory).parameters {
                BaselineChange::Remove
            } else {
                BaselineChange::Keep
            },
            link_baseline: if attempted.intersection(memory).group_addresses {
                LinkBaselineChange::Remove
            } else {
                LinkBaselineChange::Keep
            },
        },
        DownloadEnd::Completed => {
            // The device answered at `written.individual_address`, the
            // address the run was started for.
            let confirmed = if partial.is_none() {
                ProgrammingParts::ALL
            } else {
                memory
            };
            let current = now.map_or(ProgrammingParts::NONE, |now| still_current(written, now));
            let current = match source {
                SourcePlan::Unchanged => current,
                SourcePlan::ChangedOrUnknown => ProgrammingParts {
                    address: current.address,
                    ..ProgrammingParts::NONE
                },
            };
            let programmed = confirmed.intersection(current);
            let link_baseline = match (memory.group_addresses, source) {
                (false, _) => LinkBaselineChange::Keep,
                (true, SourcePlan::ChangedOrUnknown) => LinkBaselineChange::Remove,
                (true, SourcePlan::Unchanged) => {
                    // The stored baseline holds one-octet numbers; a link
                    // past 255 (System B) leaves the evidence unknown.
                    let links: Option<Vec<BaselineLink>> = written
                        .links
                        .iter()
                        .map(|link| {
                            Some(BaselineLink {
                                object: u8::try_from(link.object).ok()?,
                                group_address: link.group_address,
                                sending: link.sending,
                            })
                        })
                        .collect();
                    links.map_or(LinkBaselineChange::Remove, |links| {
                        LinkBaselineChange::Record(LinkBaseline {
                            program_id: written.program_id.clone(),
                            links,
                            at,
                        })
                    })
                }
            };
            let parameter_baseline = match (memory.parameters, source, resolved) {
                (false, _, _) => BaselineChange::Keep,
                (true, SourcePlan::Unchanged, Some(resolved)) => {
                    BaselineChange::Record(ParameterBaseline {
                        object_flags: resolved.object_flags,
                        program_id: written.program_id.clone(),
                        values: resolved.values,
                        scoped_values: resolved.scoped_values,
                        at: resolved.at,
                    })
                }
                (true, _, _) => BaselineChange::Remove,
            };
            Settlement {
                programmed,
                pending: confirmed.intersection(complement(programmed)),
                touched: confirmed,
                parameter_baseline,
                link_baseline,
            }
        }
    }
}

fn complement(parts: ProgrammingParts) -> ProgrammingParts {
    ProgrammingParts {
        address: !parts.address,
        application: !parts.application,
        parameters: !parts.parameters,
        group_addresses: !parts.group_addresses,
    }
}

/// The settlement for an individual-address programming.
pub fn settle_address(end: AddressEnd) -> Settlement {
    let address = ProgrammingParts {
        address: true,
        ..ProgrammingParts::NONE
    };
    // An address write never touches parameters: the baseline is kept.
    match end {
        AddressEnd::Programmed => Settlement {
            programmed: address,
            pending: ProgrammingParts::NONE,
            touched: address,
            parameter_baseline: BaselineChange::Keep,
            link_baseline: LinkBaselineChange::Keep,
        },
        AddressEnd::Uncertain => Settlement {
            programmed: ProgrammingParts::NONE,
            pending: address,
            touched: address,
            parameter_baseline: BaselineChange::Keep,
            link_baseline: LinkBaselineChange::Keep,
        },
        AddressEnd::NothingWritten => Settlement::default(),
    }
}

/// The one project device at `address`, or `None` when none or several
/// have it (the write does not say which of them it was).
pub fn sole_device_at(project: &Project, address: IndividualAddress) -> Option<DeviceId> {
    let mut at = project
        .devices
        .iter()
        .filter(|device| device.address == Some(address));
    match (at.next(), at.next()) {
        (Some(device), None) => Some(device.id),
        _ => None,
    }
}

/// What [`apply_settlement`] did.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[must_use]
pub struct Applied {
    /// Whether the device's flags or last download time changed.
    pub changed: bool,
    /// The explicit independent section edits the caller must persist with the flags,
    /// in the same write, and then apply to the baselines it holds.
    pub baseline: Option<BaselineEdit>,
}

/// Applies `settlement` to `device`: the single place a settlement's flags
/// and its parameter baseline instruction take effect. The baseline lives
/// outside the project, so it comes back as an edit for the caller to
/// persist with the flags. A missing device changes nothing.
/// `downloaded_at` records the time of a download that made something
/// programmed.
pub fn apply_settlement(
    project: &mut Project,
    stack: &mut CommandStack,
    device: DeviceId,
    settlement: &Settlement,
    downloaded_at: Option<DateTime<Utc>>,
) -> Applied {
    let Some(instance) = project.devices.get_mut(device) else {
        return Applied::default();
    };
    let state = &mut instance.commissioning;
    let before = state.clone();
    ProgrammingChange::mark(settlement.programmed, true).apply_to(state);
    ProgrammingChange::mark(settlement.pending, false).apply_to(state);
    if let Some(at) = downloaded_at.filter(|_| !settlement.programmed.is_empty()) {
        state.last_download = Some(at);
    }
    let changed = *state != before;
    if !settlement.touched.is_empty() {
        stack.forget_programmed_claims(device, settlement.touched);
    }
    Applied {
        changed,
        baseline: (!matches!(settlement.parameter_baseline, BaselineChange::Keep)
            || !matches!(settlement.link_baseline, LinkBaselineChange::Keep))
        .then(|| BaselineEdit {
            device,
            parameter: settlement.parameter_baseline.clone(),
            links: settlement.link_baseline.clone(),
        }),
    }
}

#[cfg(test)]
mod tests;
