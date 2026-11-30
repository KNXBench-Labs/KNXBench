//! Pure argument parsing, output formatting and project comparison for `knx bus scan`.
//!
//! Everything in this module is deterministic and socket-free: turning
//! `--line`/`--range`/`--exclude` strings into a `knx_core::scan::ScanPlan`,
//! turning a `ProbeOutcome` into a printable line, turning a batch of
//! results into a summary, and comparing a scan against a stored project.
//! `main.rs` owns the only two things that need a runtime: opening the
//! tunnel and loading the project file from disk. Parser and formatting unit
//! tests stay socket-free; CLI integration tests exercise loopback transports.

use std::collections::HashSet;
use std::time::Duration;

use knx_core::scan::{ScanPlan, ScanPlanBuilder};
use knx_core::IndividualAddress;
pub use knx_net::{compare_with_project, ProjectComparison, ScannedRange};
use knx_net::{ProbeOutcome, ProbePolicy};

use crate::bus_transport::{BusEndpoint, EndpointArgs};

/// Raw `knx bus scan` arguments, one field per flag, unvalidated. Kept
/// separate from the validated forms below (`ScannedRange`, `ScanPlan`,
/// `ProbePolicy`) the same way `BusWriteArgs` in `main.rs` separates
/// "what the user typed" from "what it means".
#[derive(Debug)]
pub struct ScanArgs {
    /// `--gateway` (with optional `--tunnel-transport`) or `--serial` with `--source`:
    /// exactly one, validated before `--dry-run` so a typo never reaches a port.
    pub endpoint: BusEndpoint,
    /// `--line <area.line>`: which line to scan. Exactly one of `line` and
    /// `device` is set — `parse_scan_args` enforces it, so a later
    /// consumer can match on them without a third "neither" case.
    pub line: Option<String>,
    /// `--device <area.line.device>`: probe exactly this one device instead
    /// of a line. Mutually exclusive with `line` (and therefore `range`).
    pub device: Option<String>,
    pub range: Option<String>,
    /// One entry per `--exclude` occurrence, each itself possibly a
    /// comma-separated list. Deliberately not "last one wins" like every
    /// other flag in this file — see the comment on the `--exclude` match
    /// arm below.
    pub exclude: Vec<String>,
    pub timeout_ms: Option<String>,
    pub pause_ms: Option<String>,
    pub project: Option<String>,
    pub dry_run: bool,
}

/// Parses `knx bus scan`'s flags. Unknown flags, neither or both of `--gateway`/`--serial`,
/// and giving neither or both of `--line`/`--device` are errors; everything
/// else is deferred to [`build_scan_plan`]/[`build_single_device_plan`]/
/// [`build_probe_policy`], which do the actual validation.
pub fn parse_scan_args(args: &[String]) -> Result<ScanArgs, String> {
    let mut endpoint = EndpointArgs::default();
    let mut line = None;
    let mut device = None;
    let mut range = None;
    let mut exclude = Vec::new();
    let mut timeout_ms = None;
    let mut pause_ms = None;
    let mut project = None;
    let mut dry_run = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--gateway" | "--tunnel-transport" | "--serial" | "--source" => {
                endpoint.take(args, i)?;
                i += 2;
            }
            "--line" => {
                line = Some(crate::take_value(args, i + 1, "--line")?);
                i += 2;
            }
            "--device" => {
                device = Some(crate::take_value(args, i + 1, "--device")?);
                i += 2;
            }
            "--range" => {
                range = Some(crate::take_value(args, i + 1, "--range")?);
                i += 2;
            }
            "--exclude" => {
                // Every other flag here is last-wins: repeating it is a
                // harmless way to overwrite a mistake. `--exclude` cannot
                // work that way, because "overwrite" and "silently narrow
                // the set of addresses this scan refuses to probe" are the
                // same operation for this one flag. A second `--exclude`
                // must add to the set, never replace it — the whole point
                // of the flag is that a protected address named once
                // given never quietly falls out of it.
                exclude.push(crate::take_value(args, i + 1, "--exclude")?);
                i += 2;
            }
            "--timeout-ms" => {
                timeout_ms = Some(crate::take_value(args, i + 1, "--timeout-ms")?);
                i += 2;
            }
            "--pause-ms" => {
                pause_ms = Some(crate::take_value(args, i + 1, "--pause-ms")?);
                i += 2;
            }
            "--project" => {
                project = Some(crate::take_value(args, i + 1, "--project")?);
                i += 2;
            }
            "--dry-run" => {
                dry_run = true;
                i += 1;
            }
            other => return Err(format!("unrecognized argument: {other}")),
        }
    }
    // Exactly one of `--line` / `--device` names the scan's target, and
    // `--range` only narrows a `--line` (it names two endpoints *on that
    // line*). Enforcing this here, before any plan is built, keeps a
    // `--device` from silently turning into a line sweep or vice versa.
    match (&line, &device) {
        (Some(_), Some(_)) => {
            return Err("--line and --device are alternatives: give exactly one".to_string())
        }
        (None, None) => {
            return Err("give either --line <area.line> or --device <area.line.device>".to_string())
        }
        _ => {}
    }
    if device.is_some() && range.is_some() {
        return Err(
            "--range selects a span on --line and cannot be combined with --device".to_string(),
        );
    }
    Ok(ScanArgs {
        endpoint: endpoint.finish()?,
        line,
        device,
        range,
        exclude,
        timeout_ms,
        pause_ms,
        project,
        dry_run,
    })
}

/// Parses `--line <area.line>`, for example `1.1`.
fn parse_line(spec: &str) -> Result<(u8, u8), String> {
    let parts: Vec<&str> = spec.split('.').collect();
    let [area, line] = parts[..] else {
        return Err(format!("--line must be area.line, e.g. 1.1 (got {spec:?})"));
    };
    let area: u8 = area
        .trim()
        .parse()
        .map_err(|_| format!("--line area is not a number: {spec:?}"))?;
    let line: u8 = line
        .trim()
        .parse()
        .map_err(|_| format!("--line line is not a number: {spec:?}"))?;
    Ok((area, line))
}

/// Parses `--device <area.line.device>`, for example `1.1.5`. Device 0 is
/// the line coupler's own address, not a device to probe, so it is refused
/// here — the same rule `parse_range` applies to a span's first address.
fn parse_device(spec: &str) -> Result<IndividualAddress, String> {
    let address: IndividualAddress = spec.trim().parse().map_err(|e| {
        format!("--device must be area.line.device, e.g. 1.1.5 (got {spec:?}): {e}")
    })?;
    if address.device() == 0 {
        return Err(format!(
            "--device {spec} is device 0, the line coupler's own address, not a device to probe"
        ));
    }
    Ok(address)
}

/// Parses every `--exclude <addr>[,<addr>...]` occurrence into one union
/// exclusion set for Task 1. Refuses the whole argument on the first
/// malformed token rather than dropping it — see the module doc on
/// `--exclude` in the task brief: a typo an exclusion list silently drops
/// is exactly the failure protected exclusions exist to prevent. Every
/// occurrence contributes to the same set; none of them replace an
/// earlier one (see `parse_scan_args`'s `--exclude` arm).
fn parse_exclusions(specs: &[String]) -> Result<HashSet<IndividualAddress>, String> {
    let mut excluded = HashSet::new();
    for spec in specs {
        for token in spec.split(',') {
            let address = token
                .trim()
                .parse::<IndividualAddress>()
                .map_err(|e| format!("invalid address in --exclude: {token:?}: {e}"))?;
            excluded.insert(address);
        }
    }
    Ok(excluded)
}

/// Parses `--range <first>-<last>`, where `first`/`last` are full
/// `area.line.device` addresses (not bare device numbers) — only a full
/// address can "imply a different line" than `--line`, which is the
/// exact case this function must reject rather than clamp.
fn parse_range(
    spec: &str,
    area: u8,
    line: u8,
) -> Result<(IndividualAddress, IndividualAddress), String> {
    let (first_s, last_s) = spec.split_once('-').ok_or_else(|| {
        format!("--range must be <first>-<last>, e.g. 1.1.10-1.1.50 (got {spec:?})")
    })?;
    let first: IndividualAddress = first_s
        .trim()
        .parse()
        .map_err(|e| format!("invalid --range start address {first_s:?}: {e}"))?;
    let last: IndividualAddress = last_s
        .trim()
        .parse()
        .map_err(|e| format!("invalid --range end address {last_s:?}: {e}"))?;
    if first.area() != area || first.line() != line || last.area() != area || last.line() != line {
        return Err(format!(
            "--range {spec} is not within line {area}.{line} given by --line"
        ));
    }
    if first.device() > last.device() {
        return Err(format!(
            "--range {spec} has a start address after its end address"
        ));
    }
    if first.device() == 0 {
        return Err(format!(
            "--range {spec} starts at device 0, which is the line coupler's own address, \
             not a device to probe"
        ));
    }
    Ok((first, last))
}

/// Turns `--line`/`--range`/`--exclude` into a verified [`ScanPlan`], the
/// [`ScannedRange`] it was built from, and the exclusion set that went
/// into it. All string-to-value conversion; touches no socket. A
/// malformed `--exclude` or a `--range` spanning two lines aborts here,
/// before a `ScanPlan` — let alone a connection — ever exists.
///
/// With no `--range`, this defers to [`ScanPlan::line`] rather than
/// hand-rolling a device 1..=255 span through [`ScanPlan::range`]: `line`
/// is the one that carries the `[D]`-cited device-0-is-the-coupler
/// exclusion (`ScanPlanBuilder::line`'s doc comment), and duplicating its
/// bounds here would strand that citation on a second, unreviewed copy.
pub fn build_scan_plan(
    line_spec: &str,
    range_spec: Option<&str>,
    exclude_specs: &[String],
) -> Result<(ScanPlan, ScannedRange, HashSet<IndividualAddress>), String> {
    let (area, line) = parse_line(line_spec)?;
    let excluded = parse_exclusions(exclude_specs)?;
    let (plan, first_device, last_device) = match range_spec {
        Some(spec) => {
            let (first, last) = parse_range(spec, area, line)?;
            let plan = ScanPlanBuilder::new()
                .exclude_all(excluded.iter().copied())
                .range(first, last)
                .map_err(|e| format!("could not build scan plan: {e}"))?;
            (plan, first.device(), last.device())
        }
        None => {
            let plan = ScanPlanBuilder::new()
                .exclude_all(excluded.iter().copied())
                .line(area, line)
                .map_err(|e| format!("could not build scan plan: {e}"))?;
            (plan, 1, 255)
        }
    };
    let range = ScannedRange {
        area,
        line,
        first_device,
        last_device,
    };
    // The reported exclusion set is the plan's own, not just what the
    // operator typed: `--dry-run` and the summary must show the project
    // exclusions of `EXCLUDED_INDIVIDUAL_ADDRESSES` as well, or a scan of
    // line 1.1 silently comes back one address short (spec §2.1).
    let excluded = plan.excluded().clone();
    Ok((plan, range, excluded))
}

/// Turns `--device <area.line.device>` into a single-address [`ScanPlan`],
/// mirroring [`build_scan_plan`] for the one-device case. The named
/// address must not be device 0 (the line coupler's own address). A
/// configured `--exclude` that names exactly this address — or a
/// project-excluded address, which the plan builder seeds — empties the
/// plan and is refused with the same `EmptyRange` a fully-excluded span
/// gets: the only self-consistent answer when the operator names an
/// address that must not be probed.
pub fn build_single_device_plan(
    device_spec: &str,
    exclude_specs: &[String],
) -> Result<(ScanPlan, ScannedRange, HashSet<IndividualAddress>), String> {
    let address = parse_device(device_spec)?;
    let excluded = parse_exclusions(exclude_specs)?;
    let plan = ScanPlanBuilder::new()
        .exclude_all(excluded.iter().copied())
        .range(address, address)
        .map_err(|e| format!("could not build scan plan: {e}"))?;
    let range = ScannedRange {
        area: address.area(),
        line: address.line(),
        first_device: address.device(),
        last_device: address.device(),
    };
    let excluded = plan.excluded().clone();
    Ok((plan, range, excluded))
}

/// Turns `--timeout-ms`/`--pause-ms` into a [`ProbePolicy`], defaulting to
/// [`ProbePolicy::default`] for whichever one is not given.
/// `vacant_confirmations` has no CLI flag (not named in the T17 Task 4
/// brief) and always keeps the default's value.
pub fn build_probe_policy(
    timeout_ms: Option<&str>,
    pause_ms: Option<&str>,
) -> Result<ProbePolicy, String> {
    let default = ProbePolicy::default();
    let timeout = match timeout_ms {
        Some(s) => Duration::from_millis(
            s.trim()
                .parse::<u64>()
                .map_err(|_| format!("--timeout-ms is not a number: {s:?}"))?,
        ),
        None => default.response_timeout(),
    };
    let pause = match pause_ms {
        Some(s) => Duration::from_millis(
            s.trim()
                .parse::<u64>()
                .map_err(|_| format!("--pause-ms is not a number: {s:?}"))?,
        ),
        None => default.inter_probe_pause(),
    };
    // `ProbePolicy::new` only rejects `vacant_confirmations == 0` — a zero
    // `response_timeout` passes it happily, and then reports every
    // present device as `Vacant`, because no reply can ever arrive within
    // a window of zero. That failure mode is silent and looks exactly
    // like an empty line, so it is caught here instead.
    if timeout.is_zero() {
        return Err(
            "--timeout-ms must be greater than zero (0 would time out before any \
             reply could ever arrive, misreporting every present device as vacant)"
                .to_string(),
        );
    }
    ProbePolicy::new(timeout, default.vacant_confirmations(), pause).map_err(|e| e.to_string())
}

/// Renders `knx bus scan --dry-run`'s preview: how many candidates the
/// plan holds, its first and last candidate address, and the full
/// excluded list — everything needed to sanity-check a scan's *shape*
/// without a socket ever being opened, modelled on `knx bus write
/// --dry-run`. The excluded list is sorted by raw address so the output
/// is deterministic; `HashSet` iteration order is not.
pub fn format_dry_run(plan: &ScanPlan, excluded: &HashSet<IndividualAddress>) -> String {
    let addresses = plan.addresses();
    let mut out = format!("dry run: {} candidate address(es)", addresses.len());
    if let (Some(first), Some(last)) = (addresses.first(), addresses.last()) {
        out.push_str(&format!(", first {first}, last {last}"));
    }
    let mut excluded_sorted: Vec<IndividualAddress> = excluded.iter().copied().collect();
    excluded_sorted.sort_by_key(|a| a.raw());
    out.push_str(&format!("\n  excluded ({}):", excluded_sorted.len()));
    for addr in &excluded_sorted {
        out.push_str(&format!("\n    {addr}"));
    }
    // Which of those the plan actually had to remove from this span. The
    // set above is the rule; this is the effect, and it is reported rather
    // than left implicit so a shortened scan never looks like a full one.
    let omitted = plan.omitted();
    out.push_str(&format!("\n  omitted from this span ({}):", omitted.len()));
    for addr in omitted {
        out.push_str(&format!("\n    {addr}"));
    }
    out
}

/// Renders one probed address's line, printed as its outcome becomes
/// known. Every `ProbeOutcome` variant gets its own label — `Occupied`
/// and `OccupiedSilent` are never merged (a merged label would misreport
/// whether a descriptor was actually read), and `Indeterminate` is
/// reported as itself, never folded into `Vacant` (Global Constraint 3).
pub fn format_probe_line(
    addr: IndividualAddress,
    outcome: ProbeOutcome,
    round_trip: Duration,
) -> String {
    let label = match outcome {
        ProbeOutcome::Occupied {
            mask_version: Some(mask_version),
        } => format!("occupied (mask {mask_version:#06x})"),
        ProbeOutcome::Occupied { mask_version: None } => "occupied (mask unknown)".to_string(),
        ProbeOutcome::OccupiedSilent => "occupied-silent".to_string(),
        ProbeOutcome::OccupiedBusy => "busy".to_string(),
        ProbeOutcome::Vacant => "vacant".to_string(),
        ProbeOutcome::Indeterminate => "indeterminate".to_string(),
        ProbeOutcome::SelfAddress => "self".to_string(),
    };
    format!("{addr}  {label}  {}ms", round_trip.as_millis())
}

/// Derives one probed address's round trip from the wall-clock gap
/// between two successive `scan_line` progress callbacks.
///
/// `scan_line` sleeps `policy.inter_probe_pause()` after every probed
/// address except when that address's outcome was `SelfAddress`
/// (`crates/knx-net/src/scan.rs`, the loop driving each `probe_address`
/// call) — so subtracting `pause` from `elapsed` undoes exactly that
/// sleep, unless the *previous* outcome was `SelfAddress`, in which case
/// `scan_line` never slept and `elapsed` already is the round trip.
/// `prev == None` (the very first address) is treated the same as
/// `SelfAddress`: nothing has slept yet.
///
/// This is only exact when `policy.vacant_confirmations() == 1`. With a
/// higher confirmation count, `probe_address` sleeps `inter_probe_pause`
/// *between its own confirmation passes* as well
/// (`crates/knx-net/src/scan.rs`), and this function has no way to know
/// how many of those internal sleeps the previous address needed — with
/// confirmations > 1 the result overstates the true round trip by
/// `(vacant_confirmations - 1) * inter_probe_pause` whenever the previous
/// address needed more than one pass. `build_probe_policy` never lets
/// `vacant_confirmations` differ from the default of 1 today (T17 Task 4
/// names no flag for it), so the precondition currently always holds —
/// but this function cannot enforce it itself, only assume it.
pub fn round_trip(elapsed: Duration, pause: Duration, prev: Option<ProbeOutcome>) -> Duration {
    match prev {
        Some(outcome) if outcome != ProbeOutcome::SelfAddress => elapsed.saturating_sub(pause),
        _ => elapsed,
    }
}

/// Per-outcome counts for one scan, plus how many candidates in scope
/// never got probed at all because `--exclude` named them. Every
/// `ProbeOutcome` variant has its own field — see [`summarize`] — so a
/// count can never silently swallow one kind into another.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ScanSummary {
    pub occupied: usize,
    pub occupied_silent: usize,
    pub busy: usize,
    pub vacant: usize,
    pub indeterminate: usize,
    pub self_address: usize,
    pub excluded: usize,
}

impl ScanSummary {
    /// Every address a probe was actually attempted against — excludes
    /// `excluded`, which by definition was never sent a frame.
    pub fn total_probed(&self) -> usize {
        self.occupied
            + self.occupied_silent
            + self.busy
            + self.vacant
            + self.indeterminate
            + self.self_address
    }
}

/// Warning printed when a serial scan found every probed address vacant.
pub const SERIAL_ALL_VACANT_WARNING: &str = "warning: all addresses vacant; on a serial link this cannot distinguish an empty line from an unpowered or faulty bus";

/// True when at least one address was probed and every one was `Vacant`.
pub fn all_vacant(results: &[(IndividualAddress, ProbeOutcome)]) -> bool {
    !results.is_empty() && results.iter().all(|(_, o)| *o == ProbeOutcome::Vacant)
}

/// Tallies a batch of `scan_line` results into a [`ScanSummary`].
/// `excluded` is the count of addresses that were in scope for this scan
/// but never probed — computed by the caller from the pre-exclusion
/// [`ScannedRange`] and the exclusion set, since a `ScanPlan` does not
/// expose either back out.
pub fn summarize(results: &[(IndividualAddress, ProbeOutcome)], excluded: usize) -> ScanSummary {
    let mut summary = ScanSummary {
        excluded,
        ..Default::default()
    };
    for (_, outcome) in results {
        match outcome {
            ProbeOutcome::Occupied { .. } => summary.occupied += 1,
            ProbeOutcome::OccupiedSilent => summary.occupied_silent += 1,
            ProbeOutcome::OccupiedBusy => summary.busy += 1,
            ProbeOutcome::Vacant => summary.vacant += 1,
            ProbeOutcome::Indeterminate => summary.indeterminate += 1,
            ProbeOutcome::SelfAddress => summary.self_address += 1,
        }
    }
    summary
}

/// Renders a [`ScanSummary`] together with the elapsed wall time and the
/// [`ProbePolicy`] that was actually used — per the task brief, "a scan
/// result without its timeout policy is not interpretable".
pub fn format_summary(summary: &ScanSummary, elapsed: Duration, policy: &ProbePolicy) -> String {
    format!(
        "{} probed: {} occupied, {} occupied-silent, {} busy, {} vacant, {} indeterminate, \
         {} self, {} excluded; elapsed {}ms; policy: timeout={}ms confirmations={} pause={}ms",
        summary.total_probed(),
        summary.occupied,
        summary.occupied_silent,
        summary.busy,
        summary.vacant,
        summary.indeterminate,
        summary.self_address,
        summary.excluded,
        elapsed.as_millis(),
        policy.response_timeout().as_millis(),
        policy.vacant_confirmations(),
        policy.inter_probe_pause().as_millis(),
    )
}

/// Renders a [`ProjectComparison`] as counts plus a per-bucket address
/// listing, printed only — never written back into the project.
pub fn format_project_comparison(cmp: &ProjectComparison) -> String {
    let mut out = format!(
        "project comparison: {} answered but not in project, {} in project but did not answer, \
         {} in project but excluded from this scan",
        cmp.unexpected.len(),
        cmp.missing.len(),
        cmp.excluded_in_project.len(),
    );
    let mut section = |title: &str, addrs: &[IndividualAddress]| {
        if !addrs.is_empty() {
            out.push_str(&format!("\n  {title}:"));
            for addr in addrs {
                out.push_str(&format!("\n    {addr}"));
            }
        }
    };
    section("answered, not in project", &cmp.unexpected);
    section("in project, did not answer", &cmp.missing);
    section("in project, excluded from scan", &cmp.excluded_in_project);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use knx_core::EXCLUDED_INDIVIDUAL_ADDRESSES;
    use knx_net::TunnelTransport;

    fn addr(area: u8, line: u8, device: u8) -> IndividualAddress {
        IndividualAddress::new(area, line, device).unwrap()
    }

    fn args(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    // --- parse_scan_args ---

    #[test]
    fn parses_every_flag() {
        let parsed = parse_scan_args(&args(&[
            "--gateway",
            "192.0.2.1:3671",
            "--line",
            "1.1",
            "--range",
            "1.1.2-1.1.9",
            "--exclude",
            "2.3.40",
            "--timeout-ms",
            "500",
            "--pause-ms",
            "50",
            "--project",
            "proj.knxdb",
            "--dry-run",
        ]))
        .unwrap();
        assert!(matches!(
            parsed.endpoint,
            BusEndpoint::Gateway { gateway, transport: TunnelTransport::Udp }
                if gateway.to_string() == "192.0.2.1:3671"
        ));
        assert_eq!(parsed.line.as_deref(), Some("1.1"));
        assert_eq!(parsed.device, None);
        assert_eq!(parsed.range.as_deref(), Some("1.1.2-1.1.9"));
        assert_eq!(parsed.exclude, vec!["2.3.40".to_string()]);
        assert_eq!(parsed.timeout_ms.as_deref(), Some("500"));
        assert_eq!(parsed.pause_ms.as_deref(), Some("50"));
        assert_eq!(parsed.project.as_deref(), Some("proj.knxdb"));
        assert!(parsed.dry_run);
    }

    #[test]
    fn scan_transport_defaults_to_udp_and_accepts_explicit_selection() {
        for (flags, expected) in [
            (vec![], TunnelTransport::Udp),
            (vec!["--tunnel-transport", "udp"], TunnelTransport::Udp),
            (vec!["--tunnel-transport", "tcp"], TunnelTransport::Tcp),
        ] {
            for target in [
                vec!["--device", "1.1.5"],
                vec!["--line", "1.1", "--range", "1.1.5-1.1.7"],
            ] {
                let mut input = vec!["--gateway", "192.0.2.1:3671"];
                input.extend(target);
                input.extend(flags.iter().copied());
                let BusEndpoint::Gateway { transport, .. } =
                    parse_scan_args(&args(&input)).unwrap().endpoint
                else {
                    panic!("--gateway selects the IP endpoint");
                };
                assert_eq!(transport, expected);
            }
        }
    }

    #[test]
    fn parses_device_as_an_alternative_to_line() {
        let parsed = parse_scan_args(&args(&[
            "--gateway",
            "192.0.2.1:3671",
            "--device",
            "1.1.5",
            "--dry-run",
        ]))
        .unwrap();
        assert_eq!(parsed.device.as_deref(), Some("1.1.5"));
        assert_eq!(parsed.line, None);
        assert!(parsed.dry_run);
    }

    #[test]
    fn line_and_device_are_mutually_exclusive() {
        let err = parse_scan_args(&args(&[
            "--gateway",
            "192.0.2.1:3671",
            "--line",
            "1.1",
            "--device",
            "1.1.5",
        ]))
        .unwrap_err();
        assert!(err.contains("alternatives"), "{err}");
    }

    #[test]
    fn neither_line_nor_device_is_an_error() {
        let err = parse_scan_args(&args(&["--gateway", "192.0.2.1:3671"])).unwrap_err();
        assert!(err.contains("--device"), "{err}");
    }

    #[test]
    fn range_cannot_combine_with_device() {
        let err = parse_scan_args(&args(&[
            "--gateway",
            "192.0.2.1:3671",
            "--device",
            "1.1.5",
            "--range",
            "1.1.2-1.1.9",
        ]))
        .unwrap_err();
        assert!(err.contains("--range"), "{err}");
    }

    #[test]
    fn missing_gateway_is_an_error() {
        let err = parse_scan_args(&args(&["--line", "1.1"])).unwrap_err();
        assert!(err.contains("--gateway"));
    }

    #[test]
    fn serial_with_source_selects_the_serial_endpoint() {
        let parsed = parse_scan_args(&args(&[
            "--serial",
            "/dev/ttyTEST0",
            "--source",
            "1.1.250",
            "--line",
            "1.1",
            "--dry-run",
        ]))
        .unwrap();
        assert!(parsed.dry_run);
        let BusEndpoint::Serial { path, source } = parsed.endpoint else {
            panic!("--serial selects the TP-UART endpoint");
        };
        assert_eq!(path, "/dev/ttyTEST0");
        assert_eq!(source, addr(1, 1, 250));
    }

    #[test]
    fn serial_endpoint_rules_are_enforced_before_any_io() {
        let target = ["--line", "1.1"];
        for (flags, needle) in [
            (
                vec![
                    "--serial",
                    "/dev/ttyTEST0",
                    "--source",
                    "1.1.250",
                    "--gateway",
                    "192.0.2.1:3671",
                ],
                "mutually exclusive",
            ),
            (
                vec![
                    "--serial",
                    "/dev/ttyTEST0",
                    "--source",
                    "1.1.250",
                    "--tunnel-transport",
                    "udp",
                ],
                "--tunnel-transport",
            ),
            (vec!["--serial", "/dev/ttyTEST0"], "--source"),
            (
                vec!["--gateway", "192.0.2.1:3671", "--source", "1.1.250"],
                "--source",
            ),
            (
                vec!["--serial", "/dev/ttyTEST0", "--source", "1.1"],
                "--source",
            ),
            (vec!["--serial", "--source", "1.1.250"], "--serial"),
            (vec![], "--serial"),
        ] {
            let mut input = flags.clone();
            input.extend(target);
            let err = parse_scan_args(&args(&input)).unwrap_err();
            assert!(err.contains(needle), "{flags:?}: {err}");
        }
    }

    #[test]
    fn missing_line_is_an_error() {
        let err = parse_scan_args(&args(&["--gateway", "192.0.2.1:3671"])).unwrap_err();
        assert!(err.contains("--line"));
    }

    #[test]
    fn unrecognized_flag_is_rejected() {
        let err = parse_scan_args(&args(&[
            "--gateway",
            "192.0.2.1:3671",
            "--line",
            "1.1",
            "--bogus",
        ]))
        .unwrap_err();
        assert!(err.contains("--bogus"));
    }

    #[test]
    fn repeated_exclude_flags_accumulate_instead_of_last_one_winning() {
        let parsed = parse_scan_args(&args(&[
            "--gateway",
            "192.0.2.1:3671",
            "--line",
            "1.1",
            "--exclude",
            "2.3.40",
            "--exclude",
            "2.3.41",
        ]))
        .unwrap();
        assert_eq!(
            parsed.exclude,
            vec!["2.3.40".to_string(), "2.3.41".to_string()]
        );
        let (plan, _, excluded) = build_scan_plan("2.3", None, &parsed.exclude).unwrap();
        assert!(!plan.addresses().contains(&addr(2, 3, 40)));
        assert!(!plan.addresses().contains(&addr(2, 3, 41)));
        assert!(excluded.contains(&addr(2, 3, 40)));
        assert!(excluded.contains(&addr(2, 3, 41)));
    }

    // --- build_scan_plan ---

    #[test]
    fn full_line_omits_the_project_excluded_address() {
        let project_excluded = EXCLUDED_INDIVIDUAL_ADDRESSES[0];
        let (plan, range, excluded) = build_scan_plan("1.1", None, &[]).unwrap();
        assert_eq!(plan.addresses().len(), 255 - 1);
        assert!(!plan.addresses().contains(&project_excluded));
        assert_eq!(
            range,
            ScannedRange {
                area: 1,
                line: 1,
                first_device: 1,
                last_device: 255
            }
        );
        assert!(excluded.contains(&project_excluded));
        assert_eq!(plan.omitted(), &[project_excluded]);
    }

    #[test]
    fn range_narrows_the_device_span_within_the_line() {
        let (plan, range, _) = build_scan_plan("1.1", Some("1.1.2-1.1.9"), &[]).unwrap();
        assert_eq!(plan.addresses().len(), 8);
        assert_eq!(range.first_device, 2);
        assert_eq!(range.last_device, 9);
    }

    #[test]
    fn range_spanning_two_lines_is_rejected() {
        let err = build_scan_plan("1.1", Some("1.1.2-1.2.9"), &[]).unwrap_err();
        assert!(
            err.contains("1.1"),
            "error should name the requested line: {err}"
        );
    }

    #[test]
    fn range_implying_a_different_line_than_line_flag_is_rejected() {
        // Both endpoints agree with each other, but not with --line.
        let err = build_scan_plan("1.1", Some("1.2.2-1.2.9"), &[]).unwrap_err();
        assert!(err.contains("1.1"));
    }

    #[test]
    fn range_with_start_after_end_is_rejected() {
        let err = build_scan_plan("1.1", Some("1.1.9-1.1.2"), &[]).unwrap_err();
        assert!(err.contains("start"));
    }

    #[test]
    fn range_starting_at_device_zero_is_rejected_as_the_coupler_address() {
        let err = build_scan_plan("1.1", Some("1.1.0-1.1.9"), &[]).unwrap_err();
        assert!(
            err.contains("coupler"),
            "error should name the reason: {err}"
        );
    }

    #[test]
    fn malformed_exclude_refuses_to_start_rather_than_dropping_the_entry() {
        let err = build_scan_plan("1.1", None, &args(&["1.1.5,not-an-address"])).unwrap_err();
        assert!(err.contains("not-an-address"));
    }

    #[test]
    fn a_configured_address_is_never_a_scan_candidate_once_excluded() {
        let (plan, range, excluded) = build_scan_plan("2.3", None, &args(&["2.3.40"])).unwrap();
        assert!(!plan.addresses().contains(&addr(2, 3, 40)));
        assert_eq!(plan.addresses().len(), 254);
        assert!(excluded.contains(&addr(2, 3, 40)));
        assert_eq!(range.first_device, 1);
        assert_eq!(range.last_device, 255);
    }

    #[test]
    fn invalid_line_is_rejected() {
        assert!(build_scan_plan("16.1", None, &[]).is_err());
    }

    // --- build_single_device_plan ---

    #[test]
    fn single_device_plan_probes_exactly_that_address() {
        let project_excluded = EXCLUDED_INDIVIDUAL_ADDRESSES[0];
        let (plan, range, excluded) = build_single_device_plan("1.1.5", &[]).unwrap();
        assert_eq!(plan.addresses(), &[addr(1, 1, 5)]);
        assert_eq!(
            range,
            ScannedRange {
                area: 1,
                line: 1,
                first_device: 5,
                last_device: 5
            }
        );
        assert!(excluded.contains(&project_excluded));
        assert_eq!(excluded.len(), EXCLUDED_INDIVIDUAL_ADDRESSES.len());
        assert!(plan.omitted().is_empty());
    }

    #[test]
    fn device_zero_is_refused_as_the_coupler_address() {
        let err = build_single_device_plan("1.1.0", &[]).unwrap_err();
        assert!(
            err.contains("coupler"),
            "error should name the reason: {err}"
        );
    }

    #[test]
    fn malformed_device_is_refused() {
        assert!(build_single_device_plan("1.1", &[]).is_err());
        assert!(build_single_device_plan("not-an-address", &[]).is_err());
        assert!(build_single_device_plan("16.1.5", &[]).is_err());
    }

    #[test]
    fn excluding_the_single_device_empties_the_plan_and_is_refused() {
        let err = build_single_device_plan("1.1.5", &args(&["1.1.5"])).unwrap_err();
        assert!(err.contains("empty"), "{err}");
    }

    #[test]
    fn the_project_excluded_address_cannot_be_a_single_device_target() {
        let project_excluded = EXCLUDED_INDIVIDUAL_ADDRESSES[0];
        let err = build_single_device_plan(&project_excluded.to_string(), &[]).unwrap_err();
        assert!(err.contains("empty"), "{err}");
    }

    #[test]
    fn an_unrelated_exclusion_does_not_touch_a_single_device_plan() {
        let (plan, _, excluded) = build_single_device_plan("1.1.5", &args(&["2.3.40"])).unwrap();
        assert_eq!(plan.addresses(), &[addr(1, 1, 5)]);
        assert!(excluded.contains(&addr(2, 3, 40)));
    }

    // --- format_dry_run ---

    #[test]
    fn dry_run_reports_candidate_count_bounds_and_excluded_list() {
        let project_excluded = EXCLUDED_INDIVIDUAL_ADDRESSES[0];
        let (plan, _, excluded) =
            build_scan_plan("1.1", Some("1.1.2-1.1.9"), &args(&["1.1.4,1.1.5"])).unwrap();
        let text = format_dry_run(&plan, &excluded);
        assert!(text.contains("6 candidate address(es)"));
        assert!(text.contains("first 1.1.2"));
        assert!(text.contains("last 1.1.9"));
        // The two configured exclusions plus the project exclusion are all
        // reported.
        assert!(text.contains("excluded (3):"), "{text}");
        assert!(text.contains("1.1.4"));
        assert!(text.contains("1.1.5"));
        assert!(text.contains(&project_excluded.to_string()));
        // Only the two that fall inside the span are named as omitted.
        assert!(text.contains("omitted from this span (2):"), "{text}");
    }

    #[test]
    fn dry_run_with_no_configuration_still_names_the_project_exclusion() {
        let project_excluded = EXCLUDED_INDIVIDUAL_ADDRESSES[0];
        let (plan, _, excluded) = build_scan_plan("1.1", Some("1.1.2-1.1.3"), &[]).unwrap();
        let text = format_dry_run(&plan, &excluded);
        // With no configured exclusions, the project exclusion is still
        // reported rather than reading as an empty list.
        assert!(text.contains("excluded (1):"), "{text}");
        assert!(text.contains(&project_excluded.to_string()));
        // It is outside this span, so nothing is omitted from it.
        assert!(text.contains("omitted from this span (0):"), "{text}");
    }

    // --- build_probe_policy ---

    #[test]
    fn default_policy_when_nothing_given() {
        let policy = build_probe_policy(None, None).unwrap();
        let default = ProbePolicy::default();
        assert_eq!(policy.response_timeout(), default.response_timeout());
        assert_eq!(policy.inter_probe_pause(), default.inter_probe_pause());
    }

    #[test]
    fn overrides_timeout_and_pause() {
        let policy = build_probe_policy(Some("500"), Some("25")).unwrap();
        assert_eq!(policy.response_timeout(), Duration::from_millis(500));
        assert_eq!(policy.inter_probe_pause(), Duration::from_millis(25));
    }

    #[test]
    fn non_numeric_timeout_is_rejected() {
        assert!(build_probe_policy(Some("soon"), None).is_err());
    }

    #[test]
    fn zero_timeout_is_rejected_rather_than_silently_misreporting_every_device_as_vacant() {
        let err = build_probe_policy(Some("0"), None).unwrap_err();
        assert!(err.contains("--timeout-ms"));
    }

    // --- round_trip ---

    #[test]
    fn round_trip_of_the_first_address_is_the_raw_elapsed_time() {
        let elapsed = Duration::from_millis(30);
        let pause = Duration::from_millis(100);
        assert_eq!(round_trip(elapsed, pause, None), elapsed);
    }

    #[test]
    fn round_trip_after_a_normal_outcome_subtracts_the_inter_probe_pause() {
        let elapsed = Duration::from_millis(130);
        let pause = Duration::from_millis(100);
        assert_eq!(
            round_trip(elapsed, pause, Some(ProbeOutcome::Vacant)),
            Duration::from_millis(30)
        );
    }

    #[test]
    fn round_trip_after_self_address_is_not_reduced_because_scan_line_never_slept() {
        let elapsed = Duration::from_millis(30);
        let pause = Duration::from_millis(100);
        assert_eq!(
            round_trip(elapsed, pause, Some(ProbeOutcome::SelfAddress)),
            elapsed
        );
    }

    // --- format_probe_line ---

    #[test]
    fn formats_every_outcome_distinctly() {
        let a = addr(1, 1, 5);
        let d = Duration::from_millis(12);
        let occupied = format_probe_line(
            a,
            ProbeOutcome::Occupied {
                mask_version: Some(0x0705),
            },
            d,
        );
        let occupied_unknown_mask =
            format_probe_line(a, ProbeOutcome::Occupied { mask_version: None }, d);
        let silent = format_probe_line(a, ProbeOutcome::OccupiedSilent, d);
        let busy = format_probe_line(a, ProbeOutcome::OccupiedBusy, d);
        let vacant = format_probe_line(a, ProbeOutcome::Vacant, d);
        let indeterminate = format_probe_line(a, ProbeOutcome::Indeterminate, d);
        let own = format_probe_line(a, ProbeOutcome::SelfAddress, d);
        let labels = [
            &occupied,
            &occupied_unknown_mask,
            &silent,
            &busy,
            &vacant,
            &indeterminate,
            &own,
        ];
        let unique: HashSet<&&String> = labels.iter().collect();
        assert_eq!(
            unique.len(),
            labels.len(),
            "every outcome must render distinctly: {labels:?}"
        );
        assert!(occupied.contains("0x0705"));
        assert!(occupied.contains("12ms"));
    }

    // --- summarize / format_summary ---

    fn fixed_results() -> Vec<(IndividualAddress, ProbeOutcome)> {
        vec![
            (
                addr(1, 1, 2),
                ProbeOutcome::Occupied {
                    mask_version: Some(0x0705),
                },
            ),
            (addr(1, 1, 3), ProbeOutcome::OccupiedSilent),
            (addr(1, 1, 4), ProbeOutcome::OccupiedBusy),
            (addr(1, 1, 5), ProbeOutcome::Vacant),
            (addr(1, 1, 6), ProbeOutcome::Vacant),
            (addr(1, 1, 7), ProbeOutcome::Indeterminate),
            (addr(1, 1, 8), ProbeOutcome::SelfAddress),
        ]
    }

    #[test]
    fn summarize_counts_every_outcome_kind_separately() {
        let summary = summarize(&fixed_results(), 3);
        assert_eq!(
            summary,
            ScanSummary {
                occupied: 1,
                occupied_silent: 1,
                busy: 1,
                vacant: 2,
                indeterminate: 1,
                self_address: 1,
                excluded: 3,
            }
        );
        assert_eq!(summary.total_probed(), 7);
    }

    #[test]
    fn format_summary_names_the_policy_used() {
        let summary = summarize(&fixed_results(), 3);
        let policy =
            ProbePolicy::new(Duration::from_millis(500), 1, Duration::from_millis(25)).unwrap();
        let text = format_summary(&summary, Duration::from_millis(4200), &policy);
        assert!(text.contains("timeout=500ms"));
        assert!(text.contains("pause=25ms"));
        assert!(text.contains("confirmations=1"));
        assert!(text.contains("4200ms"));
        assert!(text.contains("1 occupied"));
        assert!(text.contains("1 indeterminate"));
        assert!(text.contains("3 excluded"));
    }

    // --- compare_with_project ---

    #[test]
    fn compare_finds_unexpected_missing_and_excluded_devices() {
        let range = ScannedRange {
            area: 1,
            line: 1,
            first_device: 1,
            last_device: 9,
        };
        let results = fixed_results();
        // 1.1.8 is excluded from this fixture's project comparison scenario
        // (it was probed as SelfAddress in `fixed_results`, not relevant
        // here — this test exercises the *project* exclusion bucket via a
        // separate excluded address, 1.1.9, which never appears in results
        // at all because the plan never probed it).
        let excluded: HashSet<IndividualAddress> = [addr(1, 1, 9)].into_iter().collect();
        let project_addresses = vec![
            addr(1, 1, 3), // occupied-silent: present in both -> neither bucket
            addr(1, 1, 5), // vacant, in project, not excluded -> missing
            addr(1, 1, 9), // excluded from the scan -> excluded_in_project
            addr(1, 2, 1), // different line entirely -> out of scope, ignored
        ];
        let cmp = compare_with_project(&range, &results, &excluded, &project_addresses);
        assert_eq!(cmp.unexpected, vec![addr(1, 1, 2), addr(1, 1, 4)]);
        assert_eq!(cmp.missing, vec![addr(1, 1, 5)]);
        assert_eq!(cmp.excluded_in_project, vec![addr(1, 1, 9)]);
    }

    #[test]
    fn format_project_comparison_lists_every_bucket() {
        let cmp = ProjectComparison {
            unexpected: vec![addr(1, 1, 2)],
            missing: vec![addr(1, 1, 5)],
            excluded_in_project: vec![addr(1, 1, 9)],
        };
        let text = format_project_comparison(&cmp);
        assert!(text.contains("1 answered but not in project"));
        assert!(text.contains("1 in project but did not answer"));
        assert!(text.contains("1 in project but excluded from this scan"));
        assert!(text.contains("1.1.2"));
        assert!(text.contains("1.1.5"));
        assert!(text.contains("1.1.9"));
    }

    #[test]
    fn format_project_comparison_with_nothing_to_report_still_prints_the_zero_counts() {
        let text = format_project_comparison(&ProjectComparison::default());
        assert!(text.contains("0 answered but not in project"));
        assert!(text.contains("0 in project but did not answer"));
        assert!(text.contains("0 in project but excluded from this scan"));
    }
}

#[cfg(test)]
mod all_vacant_tests {
    use super::*;

    #[test]
    fn warns_only_when_every_probe_is_vacant() {
        let a = IndividualAddress::new(1, 1, 1).unwrap();
        assert!(!all_vacant(&[]));
        assert!(all_vacant(&[(a, ProbeOutcome::Vacant)]));
        assert!(!all_vacant(&[
            (a, ProbeOutcome::Vacant),
            (a, ProbeOutcome::OccupiedSilent)
        ]));
    }
}
