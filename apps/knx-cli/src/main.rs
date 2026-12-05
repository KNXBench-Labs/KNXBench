//! The headless `knx` command-line entry point.
//!
//! Keeping a real CLI alongside the desktop application is what forces the
//! core to stay free of user-interface dependencies and makes import and
//! regression tests runnable in CI without a display.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

mod activity_history_paths;
mod bus_transport;
mod catalog_update;
mod contribution;
mod devconf;
mod device_address;
mod device_byte_order_probe;
mod device_compare;
mod device_diagnostics;
mod device_download;
mod device_readiness;
mod device_reset_address;
mod device_selector;
mod device_serial;
mod device_service_control;
mod device_system2_prepare;
mod device_system2_project;
mod device_system2_validation;
mod diagnostic_bundle_cli;
mod distribution_inspect;
mod legacy_import;
mod legacy_inspect;
mod legacy_password;
mod monitor_export;
mod name_recipe;
mod plugin_data;
mod scan;
mod selective_import;
mod tunnel_runtime;

const USAGE: &str = "usage: knx import <file.knxproj> [--store <path.knxdb> [--replace]] [--report-json <path.json>]\n\
     \x20                  [--product-db <path>] [--no-product-db] [--password-stdin]\n\
     \x20         (an existing --store file is refused, untouched, unless --replace is given)\n\
     \x20     knx import-selection inspect <source.knxproj> [--password-stdin]\n\
     \x20     knx import-selection <source.knxproj> --project <target.knxdb>\n\
     \x20                   --source-installation <id> --target-installation <id>\n\
     \x20                   [--device <id>]... [--line <id>]... [--confirm <token>] [--password-stdin]\n\
     \x20     knx adopt-plugin-data <source.knxproj> --project <target.knxdb> [--password-stdin]\n\
     \x20     knx adopt-plugin-data <source.knxproj> --project <target.knxdb>\n\
     \x20                   --source-device <id> --target-device <id> [--confirm <token>] [--password-stdin]\n\
     \x20     knx name-recipe <project.knxdb> --group-address <id>...\n\
     \x20                   [--prefix <literal>] [--suffix <literal>] [--confirm <token>]\n\
     \x20     knx ga-export <store.knxdb> <out.csv> [--installation <id>]\n\
     \x20     knx ga-import <store.knxdb> <in.csv> [--dry-run] [--confirm <token>]\n\
     \x20                   [--installation <id>] [--encoding utf-8|windows-1252]\n\
     \x20                   [--clear-blank-descriptions]\n\
     \x20     knx monitor-export <project.knxdb> <new.zip> [--installation <id>]\n\
     \x20                   [--language <code>] [--product-db <path>] [--no-product-db]\n\
     \x20         (offline reduced monitoring projection, not a backup; never overwrites)\n\
     \x20     knx doc-export <store.knxdb> <out.html> [--language en|en-US|de|de-DE]\n\
     \x20     knx diff [--exit-code] <a.knxdb|a.knxproj> <b.knxdb|b.knxproj>\n\
     \x20     knx devconf check|validate|export|export-stored ...  (device configuration modules)\n\
     \x20     knx contribution analyze <file.knxproj|file.knxprod>\n\
     \x20     knx contribution preview <file> --options <options.json>\n\
     \x20     knx contribution export <file> <out.zip> --options <options.json>\n\
     \x20         (offline evidence, no installation or upload; export never overwrites)\n\
     \x20     knx products inspect-distribution <source.xml|source.zip>\n\
     \x20         (read-only JSON; no installation, code execution or write authority)\n\
     \x20     knx products list [--manufacturer M-xxxx] [--product-db <path>]\n\
     \x20     knx products ingest <file.knxproj|file.knxprod|file.zip|file.vd2> [--product-db <path>] [--allow-large-package]\n\
     \x20     knx products update <file.knxprod|file.zip> [--product-db <path>] [--allow-large-package] [--confirm <token>]\n\
     \x20     knx products restore <backup.sqlite> [--product-db <path>]\n\
     \x20     knx products inspect-legacy <file.vd1|file.vd3|file.vd4|file.vd5|file.pr5>\n\
     \x20                  [--password-stdin | --password-file <path>]\n\
     \x20         (reads a legacy EX-IM file and summarises it; writes nothing.\n\
     \x20         VD1 inspection only; no VD1 import support is claimed.\n\
     \x20         The password is never accepted on the command line, never stored)\n\
     \x20     knx products import-legacy <file.vd3|file.vd4|file.vd5> [--product-db <path>]\n\
     \x20                  [--password-stdin | --password-file <path>] [--remember]\n\
     \x20         (publishes every application program of a legacy ETS3 product database\n\
     \x20         for offline use; without a password the remembered one is tried;\n\
     \x20         --remember keeps a given password once it opened the file)\n\
     \x20     knx products legacy-password set [--password-stdin | --password-file <path>]\n\
     \x20     knx products legacy-password forget | status\n\
     \x20         (the one remembered legacy password: $XDG_CONFIG_HOME/knx/legacy-vd-password,\n\
     \x20         mode 0600; it is never printed)\n\
     \x20     knx products show <program-id> [--product-db <path>]\n\
     \x20     knx products verify [--product-db <path>]\n\
     \x20     knx products identity <table> <id> [--product-db <path>]\n\
     \x20     knx products family <program-id> [--product-db <path>]\n\
     \x20     knx products order-number <manufacturer-id> <order-number> [--product-db <path>]\n\
     \x20     knx products coverage [--manufacturer M-xxxx] [--product-db <path>]\n\
     \x20         (per application program: verified (downloaded on hardware), untested (the\n\
     \x20         load procedure plans completely offline) or unsupported (with the refusal);\n\
     \x20         offline, product defaults, no connection)\n\
     \x20     knx bus discover\n\
     \x20     knx bus monitor (--gateway <host:port> [--tunnel-transport <udp|tcp>] | --serial <tty> --source <area.line.device>) [--project <path.knxdb>] [--control]\n\
     \x20         (with --project, decodes against each address's resolved DPT;\n\
     \x20         --control appends priority, hop count and repeat flag;\n\
     \x20         --tunnel-transport defaults to udp; tcp opens the optional TCP tunnel for\n\
     \x20         this command only, never falls back to udp, and is refused with --serial)\n\
     \x20     knx bus write (--gateway <host:port> [--tunnel-transport <udp|tcp>] | --serial <tty> --source <area.line.device>) [--project <path.knxdb>] [--dpt <DPST-m-s>]\n\
     \x20                  [--input-format <canonical|decimal|hexadecimal|binary|text>]\n\
     \x20                  [--dry-run] <main/middle/sub> <value>\n\
     \x20         (--dpt encodes <value> as that type; --project resolves it from the\n\
     \x20         linked communication objects; neither given falls back to raw\n\
     \x20         0|1|hex; --dry-run encodes and prints without opening a connection;\n\
     \x20         over tcp a success means the TCP socket accepted the frame, not that a\n\
     \x20         device confirmed it)\n\
     \x20         (serial: Linux raw 19200 8E1, transparent NCN5130 firmware, not console/HID;\n\
     \x20         monitor is passive; write uses active auto-ACK for own address and ALL groups.\n\
     \x20         Standard frames only; opening/closing may affect modem lines)\n\
     \x20     knx bus route-monitor --source-address <area.line.device> [--project <path.knxdb>]\n\
     \x20                  [--multicast-group <addr>]\n\
     \x20     knx bus route-send --source-address <area.line.device> [--multicast-group <addr>]\n\
     \x20                  <main/middle/sub> <0|1|hex>\n\
     \x20         (--multicast-group joins that IPv4 multicast address instead of the\n\
     \x20         standard 224.0.23.12, port fixed at 3671 either way — Routing v01.05.02 AS\n\
     \x20         §2.3.1; omitted, both route-monitor and route-send join the standard group)\n\
     \x20     knx bus scan (--gateway <host:port> | --serial <tty> --source <area.line.device>)\n\
     \x20                  (--line <area.line> | --device <area.line.device>)\n\
     \x20                  [--range <first>-<last>] [--exclude <addr>[,<addr>...]]...\n\
     \x20                  [--tunnel-transport <udp|tcp>]\n\
     \x20                  [--timeout-ms <n>] [--pause-ms <n>] [--project <path.knxdb>] [--dry-run]\n\
     \x20         (--line scans a whole line; --device probes exactly one device. --range takes\n\
     \x20         two full area.line.device addresses on the --line given, and its first device\n\
     \x20         may not be 0, the line coupler's own address, which --device also refuses;\n\
     \x20         --exclude may be given more than once and every occurrence accumulates, never\n\
     \x20         probes the listed addresses, and a malformed one aborts before any frame is\n\
     \x20         sent; --project prints a comparison, never writes it back; --dry-run prints the\n\
     \x20         candidate count, first/last candidate and excluded list, then exits without\n\
     \x20         opening a connection; --tunnel-transport defaults to udp; tcp never falls back\n\
     \x20         to udp. Scans require device evidence, not just a TCP socket send; --serial\n\
     \x20         opens a TP-UART in Active mode as --source, excludes --gateway and\n\
     \x20         --tunnel-transport, and closes the port on every normal and error return (not on SIGKILL); simulator-tested only)\n\
     \x20     knx device download <area.line.device> --project <path.knxdb> [--product-db <path>]\n\
     \x20                  [--tunnel-transport <udp|tcp>]\n\
     \x20         (source builds: defaults to udp; tcp never falls back to udp; refused in plan-only mode)\n\
     \x20                  [--activity-history <path>]\n\
     \x20         (activity history: required for confirmed writes; metadata, not recovery)\n\
     \x20                  [--key-file <path>] [--partial parameters|group-addresses|both | --changes]\n\
     \x20                  [--gateway <host:port> --confirm \"I confirm download to <address>\"]\n\
     \x20         (a download TO the device over the bus; without --confirm it prints the\n\
     \x20         plan (segments, octets, steps) and opens no connection. The phrase must\n\
     \x20         name this device; excluded addresses are refused before anything opens.\n\
     \x20         The access key is the project's Installation/@BCUKey unless --key-file\n\
     \x20         names a file holding one (decimal or 0x hex); it is never printed and\n\
     \x20         never guessed. --partial derives CP §3.9.2.4's partial download from the\n\
     \x20         complete one: no unload of the application, and it first checks that the\n\
     \x20         device carries this application with every part loaded.\n\
     \x20         --changes plans only the scope the project's programming flags mark\n\
     \x20         pending (flags, not device evidence) and prints the --partial to write it\n\
     \x20         with; it never writes. A pending address or medium configuration is\n\
     \x20         shown separately: no download writes either.\n\
     \x20         Before the first write it reads what the plan overwrites into a backup\n\
     \x20         file (--backup-dir, default <project>.backups/); no backup, no write.\n\
     \x20         An application nobody has downloaded this way on hardware is UNTESTED\n\
     \x20         and needs --accept-untested \"I accept an untested download to <address>\".\n\
     \x20         --report <file> writes a tester's report of the run (program, scope,\n\
     \x20         outcome and the parameter values written; no project or device name,\n\
     \x20         no address) to send in by issue or to issue@knxbench.com.\n\
     \x20     knx device readiness --project <path.knxdb> [--product-db <path>]\n\
     \x20         (offline, per project device: verified, untested (plans, never downloaded\n\
     \x20         on hardware), unsupported (with the download's own refusal), excluded or\n\
     \x20         no-address. It prepares what `knx device download` would; nothing is sent)\n\
     \x20     knx device compare <area.line.device> --project <path.knxdb> [--product-db <path>]\n\
     \x20                  [--partial parameters|group-addresses|both] --gateway <host:port>\n\
     \x20                  [--activity-history <path>] [--tunnel-transport <udp|tcp>]\n\
     \x20         (source builds: transport defaults to udp; tcp never falls back to udp)\n\
     \x20         (activity history: optional; metadata, not recovery; omission is unjournaled)\n\
     \x20         (READ ONLY: reads exactly what `knx device download` would write and lists\n\
     \x20         every octet run where the device and the project differ. It sends no\n\
     \x20         access key and has no write path; a read-protected device says so.\n\
     \x20         Exit 0: the device holds the plan; 2: it differs; 1: not compared.)\n\
     \x20     knx device system2-validation --bundle <prepared.json> [--simulate]\n\
     \x20                  [--operation <new-directory> --confirm <target-plan-phrase> --accept-hypothesis <phrase>]\n\
     \x20                  [--recover <existing-operation> --confirm-recovery <target-plan-phrase>] [--report <new.json>]\n\
     \x20         (offline preview by default; --simulate for an isolated synthetic device; or a\n\
     \x20          consent-gated real write: add --gateway <ip:port> --download-confirm <phrase>\n\
     \x20          --release-confirm <phrase> --activity-history <path> [--tunnel-transport <udp|tcp>]; best-effort, ADR-0152)\n\
     \x20     knx device system2-project --project <path.knxdb> --device-id <id> --product-db <path>\n\
     \x20                  --operation-id <id> --source-mode retained-sources\n\
     \x20                  [--recovery-track knxbench-best-effort|external-ets]\n\
     \x20                  [--gateway <host:port> --observe-confirm <phrase> --output <new-private.json>\n\
     \x20                   [--tunnel-transport <udp|tcp>]]\n\
     \x20         (source builds: transport defaults to udp; tcp never falls back to udp; refused in preview)\n\
     \x20         (offline configured UP258 preview by default; explicit read-only observation\n\
     \x20         creates separate physical preparation. --source-mode profile --profile <v2.json>\n\
     \x20         permits an explicitly selected standalone package; never defaults substitution.)\n\
     \x20     knx device system2-validation --bundle <prepared.json>\n\
     \x20                  [--gateway <host:port> --operation <new-dir> --confirm <phrase>\n\
     \x20                   --accept-hypothesis <phrase> --download-confirm <phrase>\n\
     \x20                   --release-confirm <phrase> --activity-history <path>\n\
     \x20                   --project <path.knxdb> --device-id <id> --product-db <path> [--tunnel-transport <udp|tcp>]]\n\
     \x20                  [--recover <existing-dir> --confirm-recovery <phrase>] [--report <new.json>]\n\
     \x20         (experimental best-effort; previews print exact phrases, no connection by default.\n\
     \x20         Configured execution rebuilds current project/source; recovery uses the original\n\
     \x20         backup, not project defaults. No automatic retry/restore or recovery guarantee.\n\
     \x20         Source builds: execute and recovery accept transport udp (default) or tcp; no fallback.\n\
     \x20         Explicit transport is refused in preview and --simulate; all write/recovery gates remain.\n\
     \x20         --simulate is synthetic only; v2 simulator bundles cannot gain hardware admission.)\n\
     \x20     knx device diagnostics --project <path.knxdb>\n\
     \x20                  (--device <area.line.device> | --device-id <id>) --gateway <host:port>\n\
     \x20                  [--product-db <path>] [--tunnel-transport <udp|tcp>]\n\
     \x20                  --output <new.zip> [--confirm-read]\n\
     \x20     knx device diagnostics --simulate --output <new.zip> [--confirm-read]\n\
     \x20         (READ ONLY generic identity export; preview without --confirm-read. No memory\n\
     \x20         profile, keys or download admission required. --simulate never opens a gateway.\n\
     \x20         Both selectors require the address to uniquely identify one device across the project.\n\
     \x20         Duplicates list ids/names for identification; resolve the project address assignments.\n\
     \x20         --device-id does not bypass this requirement, even across installations.)\n\
     \x20         (tunnel transport defaults to udp for both profiles; explicit tcp never falls\n\
     \x20         back to udp; --simulate refuses a transport.)\n\
     \x20     knx device diagnostics --profile system2-declared-segments-v1 --project <path.knxdb>\n\
     \x20                  (--device <area.line.device> | --device-id <id>) --product-db <path>\n\
     \x20                  (--gateway <host:port> | --simulate) --output <new.zip> [--confirm-read]\n\
     \x20         (READ ONLY: after the device shows the asserted mask, manufacturer and PID78,\n\
     \x20         reads the memory ranges its System-2 load procedure declares; candidate\n\
     \x20         locations, not a backup. Nothing is written. ADR-0143.)\n\
     \x20     knx device byte-order-probe <area.line.device> --project <path.knxdb>\n\
     \x20                  [--product-db <path>] [--gateway <host:port>] [--preview]\n\
     \x20                  [--tunnel-transport <udp|tcp>] [--system2-source --parameter-ref <id>...]\n\
     \x20         (tunnel transport defaults to udp; explicit tcp never falls back to udp)\n\
     \x20         (--preview is offline and refuses a transport; System-2 source selection\n\
     \x20         requires it and never enables a read.)\n\
     \x20         (READ ONLY, KL-170: for a device ETS programmed with this project, reads\n\
     \x20         only its multi-octet parameter fields and one-octet controls and says\n\
     \x20         whether it holds the values high or low octet first. Works for any declared\n\
     \x20         ParameterByteOrder, LittleEndian included; changes nothing a download writes.\n\
     \x20         Exit 0: read and reported; 1: not probed.)\n\
     \x20     knx device restore <backup.json> [--product-db <path>] [--key-file <path>]\n\
     \x20                  [--tunnel-transport <udp|tcp>]\n\
     \x20         (source builds: defaults to udp; tcp never falls back to udp; refused in plan-only mode)\n\
     \x20                  [--activity-history <path>]\n\
     \x20         (activity history: required for confirmed writes; metadata, not recovery)\n\
     \x20                  [--backup-dir <dir>] [--gateway <host:port> --confirm \"I confirm download to <address>\"]\n\
     \x20         (writes a backup back through the same load procedure; without --confirm\n\
     \x20         it prints the plan. It backs up the current state first, too. An\n\
     \x20         untested restore also needs --accept-untested as above.)\n\
     \x20     knx device program-address <area.line.device> [--wait <seconds>]\n\
     \x20                  [--gateway <host:port> --confirm \"I confirm individual-address programming to <address>\"]\n\
     \x20         (MP §2.3 plan only: confirmed writes currently fail closed before a tunnel\n\
     \x20         because a complete durable pre-write backup for the pressed device is\n\
     \x20         not implemented; no connection opens in plan-only mode)\n\
     \x20     knx device reset-address <area.line.device>...\n\
     \x20                  [--gateway <host:port> --confirm \"I confirm individual-address reset to 15.15.255\"]\n\
     \x20         (MP §2.18 plan only; confirmed resets currently fail closed before a tunnel:\n\
     \x20         a durable pre-write backup of all affected storage for every pressed device\n\
     \x20         is not implemented. The plan names the expected devices and recovery steps)\n\
     \x20     knx device address-by-serial <area.line.device>\n\
     \x20                  (--serial MMMM:NNNNNNNN | --project <p.knxdb> --device <DeviceInstance Id>)\n\
     \x20                  [--gateway <host:port> --confirm \"I confirm individual-address programming to <address>\"]\n\
     \x20         (MP §2.5 plan only; confirmed writes currently fail closed before any tunnel:\n\
     \x20         a durable pre-write backup of all affected storage is not implemented.\n\
     \x20         Read-only find-serial remains available; no restart is sent)\n\
     \x20     knx device find-serial (<MMMM:NNNNNNNN> | --address <a.l.d>) --gateway <host:port>\n\
     \x20                  [--tunnel-transport <udp|tcp>] [--activity-history <path>]\n\
     \x20         (tunnel transport defaults to udp; explicit tcp never falls back to udp)\n\
     \x20         (optional metadata history; unavailable explicit history refuses lookup before a tunnel)\n\
     \x20         (which address has this serial number, MP §2.4 broadcast; or which serial\n\
     \x20         number the device at --address has, PID_SERIAL_NUMBER; read-only)\n\
     \x20     knx device service-control <area.line.device> --gateway <host:port> [--key-file <path>]\n\
     \x20                  [--tunnel-transport <udp|tcp>]\n\
     \x20         (source builds: defaults to udp; tcp never falls back to udp; refused in plan-only mode)\n\
     \x20                  [--activity-history <path>]\n\
     \x20         (activity history: required for confirmed writes; metadata, not recovery)\n\
     \x20                  [--enable|--disable [--confirm \"I confirm individual-address write enable to <address>\"]] [--backup-dir <path>]\n\
     \x20         (reads PID_SERVICE_CONTROL bit 2, Individual Address Write Enable, RES §4.2.8;\n\
     \x20         --enable/--disable changes only that bit after a durable property backup in\n\
     \x20         ./device-backups/ by default. Without --confirm no connection opens)\n\
     \x20     knx --version\n\
     \x20   any `knx device ...` or `knx bus ...` command also takes\n\
     \x20     --diagnostic-bundle <new.zip>\n\
     \x20         (records every device connection of this command byte for byte and writes\n\
     \x20         one diagnostic bundle ZIP afterwards. Recognised KNX keys are redacted, but\n\
     \x20         the recordings contain device configuration and possibly passwords: keep the\n\
     \x20         file private. System-2 commands never include raw recordings. The file must\n\
     \x20         not exist yet. Email is not encrypted: send it knowingly)\n\
     exit codes: 0 = success (for import/ga-import, warnings are still success),\n\
     1 = failure (bad arguments, I/O, a transport problem, or no usable data);\n\
     2 = import/ga-import only: a project was produced but the report contains\n\
     errors. For `diff --exit-code`: 0 = equal, 1 = different (including\n\
     ambiguity), 2 = arguments, input, import, or store failure.";

/// Exit code for "the import produced a project, but the report contains
/// `Severity::Error` entries" — data the mapper could not use, such as a
/// dangling reference or a duplicate id. Distinct from `ExitCode::FAILURE`
/// (nothing was imported at all) so a script can tell "no project" from
/// "a project with known holes in it", and distinct from success so those
/// holes cannot pass unnoticed in CI.
const EXIT_IMPORTED_WITH_ERRORS: u8 = 2;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (args, bundle) = match diagnostic_bundle_cli::take_flag(args) {
        Ok(taken) => taken,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };
    if let Some(bundle) = &bundle {
        if !matches!(args.first().map(String::as_str), Some("device" | "bus")) {
            eprintln!(
                "{} applies to `knx device ...` and `knx bus ...` commands only",
                diagnostic_bundle_cli::FLAG
            );
            return ExitCode::FAILURE;
        }
        let command = args.get(1).cloned().unwrap_or_default();
        if let Err(error) = diagnostic_bundle_cli::begin(bundle, &command) {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    }
    let code = dispatch(&args);
    match diagnostic_bundle_cli::finish(code == ExitCode::SUCCESS) {
        Some(Ok(path)) => {
            eprintln!(
                "diagnostic bundle written to {} (recognised KNX keys are redacted; it may \
                 contain device configuration and passwords: keep it private; email is not \
                 encrypted)",
                path.display()
            );
            code
        }
        Some(Err(error)) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
        None => code,
    }
}

/// Runs one subcommand.
fn dispatch(args: &[String]) -> ExitCode {
    match args.first().map(String::as_str) {
        Some("import") => run_import(&args[1..]),
        Some("import-selection") => selective_import::run(&args[1..]),
        Some("adopt-plugin-data") => plugin_data::run(&args[1..]),
        Some("name-recipe") => name_recipe::run(&args[1..]),
        Some("ga-export") => run_ga_export(&args[1..]),
        Some("ga-import") => run_ga_import(&args[1..]),
        Some("doc-export") => run_doc_export(&args[1..]),
        Some("monitor-export") => monitor_export::run(&args[1..]),
        Some("diff") => run_diff(&args[1..]),
        Some("products") => run_products(&args[1..]),
        Some("contribution") => contribution::run(&args[1..]),
        Some("devconf") => devconf::run(&args[1..]),
        Some("bus") => run_bus(&args[1..]),
        Some("device") => run_device(&args[1..]),
        Some("--version" | "-V") => {
            println!("{}", version_line());
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("{USAGE}");
            ExitCode::FAILURE
        }
    }
}

/// `knx <version>[+g<sha>]`: the manifest version, plus SemVer 2.0.0 build
/// metadata naming the commit when the build knew it (`build.rs` asks git;
/// a tarball or Docker build may not have one). The manifest version is
/// what the program *is*; the sha is which sources it was built from —
/// every file's state at once, which is why no file carries a version of
/// its own (ADR-0018).
fn version_line() -> String {
    format_version_line(
        env!("CARGO_BIN_NAME"),
        env!("CARGO_PKG_VERSION"),
        option_env!("KNX_BUILD_SHA").filter(|sha| !sha.is_empty()),
    )
}

/// The version alone, as the server states it: `0.1.0-alpha.10+gabc1234`.
fn version_string() -> String {
    let line = version_line();
    match line.split_once(' ') {
        Some((_, version)) => version.to_string(),
        None => line,
    }
}

fn format_version_line(name: &str, version: &str, sha: Option<&str>) -> String {
    match sha {
        Some(sha) => format!("{name} {version}+g{sha}"),
        None => format!("{name} {version}"),
    }
}

struct ImportArgs {
    file: String,
    store: Option<String>,
    report_json: Option<String>,
    product_db: Option<String>,
    no_product_db: bool,
    /// Read the project password from the first line of standard input.
    /// There is deliberately no flag that takes the password as a value:
    /// an argument vector is visible to every process on the machine.
    password_stdin: bool,
    /// Overwrite the project in an existing `--store` file (AR18 review
    /// F4); without it an existing file is refused untouched.
    replace: bool,
}

/// Reads the value following a `--flag`. Refuses to treat the *next* flag
/// as this one's value (`--store --report-json out.json f.knxproj` would
/// otherwise silently swallow `--report-json` as `--store`'s path, leaving
/// `--report-json` itself unrecognized) — a missing value is a usage
/// error, not a value that happens to start with `--`.
pub(crate) fn take_value(args: &[String], i: usize, flag: &str) -> Result<String, String> {
    match args.get(i) {
        Some(v) if !v.starts_with("--") => Ok(v.clone()),
        _ => Err(format!("{flag} needs a value")),
    }
}

fn parse_import_args(args: &[String]) -> Result<ImportArgs, String> {
    let mut file = None;
    let mut store = None;
    let mut report_json = None;
    let mut product_db = None;
    let mut no_product_db = false;
    let mut password_stdin = false;
    let mut replace = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--store" => {
                i += 1;
                store = Some(take_value(args, i, "--store")?);
            }
            "--report-json" => {
                i += 1;
                report_json = Some(take_value(args, i, "--report-json")?);
            }
            "--product-db" => {
                i += 1;
                product_db = Some(take_value(args, i, "--product-db")?);
            }
            "--no-product-db" => {
                no_product_db = true;
            }
            "--password-stdin" => {
                password_stdin = true;
            }
            "--replace" => {
                replace = true;
            }
            // Refused before anything else is read, and the value is never
            // repeated back: it may already be the password.
            flag if flag == "--password" || flag.starts_with("--password=") => {
                return Err("a project password is never accepted on the command line; \
                     pass it on standard input with --password-stdin"
                    .to_string());
            }
            other if other.starts_with("--") => {
                return Err(format!("unknown flag: {other}"));
            }
            other if file.is_none() => file = Some(other.to_string()),
            other => return Err(format!("unexpected extra argument: {other}")),
        }
        i += 1;
    }
    if product_db.is_some() && no_product_db {
        return Err("--product-db and --no-product-db cannot both be given".to_string());
    }
    if replace && store.is_none() {
        return Err("--replace needs --store: without a store nothing is replaced".to_string());
    }
    let file = file.ok_or_else(|| "missing <file.knxproj>".to_string())?;
    Ok(ImportArgs {
        file,
        store,
        report_json,
        product_db,
        no_product_db,
        password_stdin,
        replace,
    })
}

/// Copies an import held in the in-memory `staged` store to `path` in one
/// transaction: the project, its opaque entries and its manufacturer
/// manifest land together or not at all. Then the file takes the
/// manufacturer files themselves from `products` (ADR-0128); one it cannot
/// carry is named on stderr, the project is still written.
fn write_imported_store(
    path: &Path,
    staged: &knx_store::Connection,
    project: &knx_core::Project,
    report: &knx_etsproj::ImportReport,
    products: Option<&knx_productdb::Connection>,
) -> Result<(), String> {
    let mut opaque = knx_store::load_opaque(staged).map_err(|e| e.to_string())?;
    // Capture final enriched findings before touching the destination. The
    // source-only ImportedProject counter is not increased by native metadata.
    knx_app::import_evidence::capture_primary(&mut opaque, report)?;
    let refs = knx_store::load_manufacturer_refs(staged).map_err(|e| e.to_string())?;
    let conn = knx_store::open_and_migrate(path).map_err(|e| e.to_string())?;
    knx_store::save_project_with_passthrough(&conn, project, &opaque, &refs)
        .map_err(|e| e.to_string())?;
    let carried = knx_app::manufacturer_files::embed_into(&conn, products, &[]).map_err(|e| {
        format!("the project was written, but its manufacturer files were not: {e}")
    })?;
    for missing in &carried.unavailable {
        eprintln!(
            "warning: the store does not carry {} (not in the product database)",
            missing.source_path
        );
    }
    Ok(())
}

/// The first line of standard input as a project password: everything up
/// to the first newline, with one trailing `\r\n` or `\n` removed and
/// nothing else trimmed (a password may start or end with a space). The
/// same rule `knx-server --hash-password` applies to its own secret.
fn read_password_from_stdin() -> Result<knx_etsproj::ProjectPassword, String> {
    let mut line = String::new();
    std::io::stdin()
        .read_line(&mut line)
        .map_err(|e| format!("failed to read the project password from stdin: {e}"))?;
    let line = line.strip_suffix('\n').unwrap_or(&line);
    let line = line.strip_suffix('\r').unwrap_or(line);
    if line.is_empty() {
        return Err("refusing an empty password on stdin".to_string());
    }
    Ok(knx_etsproj::ProjectPassword::new(line))
}

/// Resolves the product database path: the explicit `--product-db` value,
/// else `knx_productdb::default_path()`, else a usage error naming the
/// environment variable that would have supplied one.
fn resolve_product_db_path(explicit: Option<&str>) -> Result<PathBuf, String> {
    if let Some(path) = explicit {
        return Ok(PathBuf::from(path));
    }
    knx_productdb::default_path().ok_or_else(|| {
        "no --product-db given and neither XDG_DATA_HOME nor HOME is set to derive a default"
            .to_string()
    })
}

fn run_import(args: &[String]) -> ExitCode {
    let parsed = match parse_import_args(args) {
        Ok(parsed) => parsed,
        Err(e) => {
            eprintln!("{e}\n{USAGE}");
            return ExitCode::FAILURE;
        }
    };

    if let Err(error) = knx_etsproj::check_project_filename(Path::new(&parsed.file)) {
        eprintln!("import refused: {error}");
        return ExitCode::FAILURE;
    }

    // An existing store holds a project; replacing it is a decision, not a
    // side effect (AR18 review F4). Checked before anything opens, migrates
    // or prompts, so a refusal leaves the file exactly as it was.
    if let Some(store) = &parsed.store {
        if !parsed.replace && std::fs::symlink_metadata(store).is_ok() {
            eprintln!(
                "import refused: {store} already exists; pass --replace to overwrite the \
                 project in it, or choose a new --store path"
            );
            return ExitCode::FAILURE;
        }
    }

    let password = if parsed.password_stdin {
        match read_password_from_stdin() {
            Ok(password) => Some(password),
            Err(e) => {
                eprintln!("{e}");
                return ExitCode::FAILURE;
            }
        }
    } else {
        None
    };

    // The import runs into an in-memory store first (AR18 review M1a/M2):
    // a failed import must not create, migrate or touch the `--store` file,
    // and a successful one writes project, opaque entries and manifest into
    // it in one transaction.
    let conn = match knx_store::open_and_migrate_in_memory() {
        Ok(conn) => conn,
        Err(e) => {
            eprintln!("failed to prepare the import: {e}");
            return ExitCode::FAILURE;
        }
    };

    // `--no-product-db` runs exactly the Session 3 path: manufacturer bytes
    // go into the project's own opaque store, no ingest, no enrichment —
    // a tested fallback rather than an assertion (spec §8).
    let products_conn = if parsed.no_product_db {
        None
    } else {
        let path = match resolve_product_db_path(parsed.product_db.as_deref()) {
            Ok(path) => path,
            Err(e) => {
                eprintln!("{e}\n{USAGE}");
                return ExitCode::FAILURE;
            }
        };
        match knx_productdb::open_and_migrate(&path) {
            Ok(conn) => Some(conn),
            Err(e) => {
                eprintln!("failed to open product database at {}: {e}", path.display());
                return ExitCode::FAILURE;
            }
        }
    };

    let imported = match knx_app::import_ets_project_with_password(
        Path::new(&parsed.file),
        &conn,
        knx_app::ImportOptions {
            product_db: products_conn.as_ref(),
        },
        password.as_ref(),
        &(),
    ) {
        Ok(imported) => imported,
        Err(e) => {
            eprintln!("import failed for {}: {e}", parsed.file);
            if matches!(
                e,
                knx_app::AppError::Import(knx_etsproj::ImportFailure::Container(
                    knx_etsproj::ContainerError::PasswordProtected { .. }
                ))
            ) {
                eprintln!("rerun with --password-stdin and type the project password on stdin");
            }
            return ExitCode::FAILURE;
        }
    };

    // Only now does the `--store` file come into play.
    if let Some(store) = &parsed.store {
        if let Err(e) = write_imported_store(
            Path::new(store),
            &conn,
            &imported.project,
            &imported.report,
            products_conn.as_ref(),
        ) {
            eprintln!("failed to save project to store {store}: {e}");
            return ExitCode::FAILURE;
        }
    }

    print_summary(&parsed.file, &imported);

    if let Some(path) = &parsed.report_json {
        if let Err(e) = std::fs::write(path, imported.report.to_json()) {
            eprintln!("failed to write report to {path}: {e}");
            return ExitCode::FAILURE;
        }
    }

    // Warnings never change the exit code: an import that reports plenty of
    // unsupported constructs still succeeded at producing a project. Real
    // errors do — see EXIT_IMPORTED_WITH_ERRORS.
    if error_count(&imported.report) > 0 {
        return ExitCode::from(EXIT_IMPORTED_WITH_ERRORS);
    }
    ExitCode::SUCCESS
}

/// Report entries that are genuine errors, not warnings — `ImportReport`
/// keeps both in one `errors` Vec, told apart by their `Severity`.
fn error_count(report: &knx_etsproj::ImportReport) -> usize {
    report.error_count()
}

fn print_summary(file: &str, imported: &knx_app::ImportedProject) {
    let count = |entity: &str| {
        imported
            .report
            .counts
            .rows
            .iter()
            .find(|c| c.entity == entity)
            .map(|c| c.mapped)
            .unwrap_or(0)
    };

    println!("imported {file}");
    println!("  {} devices", count("DeviceInstance"));
    println!("  {} group addresses", count("GroupAddress"));
    println!("  {} communication objects", count("ComObjectInstanceRef"));
    println!(
        "  {} unsupported feature(s), {} opaque entr{} stored",
        imported.report.unsupported.len(),
        imported.opaque_entries,
        if imported.opaque_entries == 1 {
            "y"
        } else {
            "ies"
        }
    );
    let error_count = error_count(&imported.report);
    let warning_count = imported.report.errors.len() - error_count;
    if imported.report.has_losses() {
        println!(
            "  {error_count} error(s), {} unknown construct(s) — see the report for detail",
            imported.report.unknown.len()
        );
    }
    if warning_count > 0 {
        println!("  {warning_count} warning(s) — see the report for detail");
    }
    if let Some(enrichment) = &imported.enrichment {
        println!(
            "  {} manufacturer file(s) ingested, {} already known",
            imported.manufacturer_ingested, imported.manufacturer_skipped
        );
        println!(
            "  {} communication object(s) enriched from {} application program(s), {} issue(s)",
            enrichment.com_objects_enriched,
            enrichment.devices_resolved,
            enrichment.issues.len()
        );
        // Said out loud, because the line above cannot: with an empty
        // product database it reads "0 enriched from 0 programs, 0
        // issues", three zeroes that look like a clean run rather than a
        // project whose devices are all unknown. Since T27 withdrew
        // `.knxproj` export there is no `MissingManufacturerData` export
        // warning left to say it either.
        if enrichment.devices_unresolved > 0 {
            let cause = if enrichment.available {
                "no application program in the product database matches them"
            } else {
                "the product database holds no application program at all"
            };
            println!(
                "  of which {} device(s) have no resolvable product: {cause} — \
                 their communication objects keep only what the project file itself stated",
                enrichment.devices_unresolved
            );
        }
    }
}

struct GaExportArgs {
    store: String,
    output: String,
    /// MODEL-01: `None` = the first installation.
    installation: Option<knx_core::InstallationId>,
}

/// `--installation <id>`: an installation id (0–255).
fn parse_installation(value: String) -> Result<knx_core::InstallationId, String> {
    value
        .parse::<u8>()
        .map(knx_core::InstallationId)
        .map_err(|_| format!("invalid --installation {value:?}: expected 0-255"))
}

fn parse_ga_export_args(args: &[String]) -> Result<GaExportArgs, String> {
    let mut store = None;
    let mut output = None;
    let mut installation = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--installation" => {
                i += 1;
                installation = Some(parse_installation(take_value(args, i, "--installation")?)?);
            }
            other if other.starts_with("--") => {
                return Err(format!("unknown flag: {other}"));
            }
            other if store.is_none() => store = Some(other.to_string()),
            other if output.is_none() => output = Some(other.to_string()),
            other => return Err(format!("unexpected extra argument: {other}")),
        }
        i += 1;
    }
    let store = store.ok_or_else(|| "missing <store.knxdb>".to_string())?;
    let output = output.ok_or_else(|| "missing <out.csv>".to_string())?;
    Ok(GaExportArgs {
        store,
        output,
        installation,
    })
}

/// `knx ga-export` — writes every group address in the store's project as
/// "KNXBench group-address CSV v1" text (design §3, §7). This is a project
/// format this application defines and owns; it is not a claim of
/// compatibility with any export ETS produces.
fn run_ga_export(args: &[String]) -> ExitCode {
    let parsed = match parse_ga_export_args(args) {
        Ok(parsed) => parsed,
        Err(e) => {
            eprintln!("{e}\n{USAGE}");
            return ExitCode::FAILURE;
        }
    };

    let conn = match open_native_for_reading(&PathBuf::from(&parsed.store)) {
        Ok(conn) => conn,
        Err(e) => {
            eprintln!("failed to open store at {}: {e}", parsed.store);
            return ExitCode::FAILURE;
        }
    };

    let project = match knx_store::load_project(&conn) {
        Ok(project) => project,
        Err(e) => {
            eprintln!("failed to load project from store: {e}");
            return ExitCode::FAILURE;
        }
    };

    let export = match knx_csv::export_group_addresses_from(&project, parsed.installation) {
        Ok(export) => export,
        Err(e) => {
            eprintln!("{e}; nothing written");
            return ExitCode::FAILURE;
        }
    };

    if let Err(e) = std::fs::write(&parsed.output, export.text.as_bytes()) {
        eprintln!("failed to write {}: {e}", parsed.output);
        return ExitCode::FAILURE;
    }

    print_export_report(&parsed.output, &export);
    ExitCode::SUCCESS
}

/// Prints an export's report as human-readable lines (design §7: "the
/// report prints as human-readable lines, not JSON") — every warning
/// `knx-csv` produced, not just a count, so nothing it reported is
/// silently dropped on the way to the terminal.
fn print_export_report(output: &str, export: &knx_csv::CsvExport) {
    println!("exported group addresses to {output}");
    println!("  {} warning(s)", export.warnings.len());
    for warning in &export.warnings {
        print_csv_problem(warning);
    }
}

fn print_csv_problem(problem: &knx_csv::CsvProblem) {
    let kind = match problem.severity {
        knx_csv::Severity::Error => "error",
        knx_csv::Severity::Warning => "warning",
    };
    match problem.row {
        Some(row) => println!("  {kind}: row {row}: {}", problem.detail),
        None => println!("  {kind}: {}", problem.detail),
    }
}

struct DocExportArgs {
    store: String,
    output: String,
    language: knx_report::ReportLanguage,
}

/// The same spellings, and nothing more, as the HTTP `language` field
/// (`documentation_options` in `knx-server`).
fn parse_report_language(value: &str) -> Result<knx_report::ReportLanguage, String> {
    match value {
        "en" | "en-US" => Ok(knx_report::ReportLanguage::English),
        "de" | "de-DE" => Ok(knx_report::ReportLanguage::German),
        other => Err(format!("unsupported report language: {other}")),
    }
}

fn parse_doc_export_args(args: &[String]) -> Result<DocExportArgs, String> {
    let mut store = None;
    let mut output = None;
    let mut language = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--language" => {
                i += 1;
                let value = take_value(args, i, "--language")?;
                if language.is_some() {
                    return Err("--language given more than once".to_string());
                }
                language = Some(parse_report_language(&value)?);
            }
            other if other.starts_with("--") => {
                return Err(format!("unknown flag: {other}"));
            }
            other if store.is_none() => store = Some(other.to_string()),
            other if output.is_none() => output = Some(other.to_string()),
            other => return Err(format!("unexpected extra argument: {other}")),
        }
        i += 1;
    }
    let store = store.ok_or_else(|| "missing <store.knxdb>".to_string())?;
    let output = output.ok_or_else(|| "missing <out.html>".to_string())?;
    Ok(DocExportArgs {
        store,
        output,
        language: language.unwrap_or(knx_report::ReportLanguage::English),
    })
}

/// `knx doc-export` — writes the store's project as one self-contained
/// "project documentation" HTML file (`knx_report::render_html`). This is
/// a document this application defines and owns; it is not a claim of
/// compatibility with any report ETS produces, and is never described as
/// one.
fn run_doc_export(args: &[String]) -> ExitCode {
    let parsed = match parse_doc_export_args(args) {
        Ok(parsed) => parsed,
        Err(e) => {
            eprintln!("{e}\n{USAGE}");
            return ExitCode::FAILURE;
        }
    };

    let conn = match open_native_for_reading(&PathBuf::from(&parsed.store)) {
        Ok(conn) => conn,
        Err(e) => {
            eprintln!("failed to open store at {}: {e}", parsed.store);
            return ExitCode::FAILURE;
        }
    };

    let project = match knx_store::load_project(&conn) {
        Ok(project) => project,
        Err(e) => {
            eprintln!("failed to load project from store: {e}");
            return ExitCode::FAILURE;
        }
    };

    // The clock read lives here, never inside `knx-report` — that crate
    // reads only `ReportOptions`, which is what keeps its own tests
    // deterministic (see `knx-report`'s doc comment; `knx-server` does the
    // same thing on the HTTP side).
    // Read-only, as the MCP adapter opens it (ADR-0090): migrating the
    // user's file in place would lock every older KNXBench out of its own
    // catalogue.
    let products = knx_productdb::default_path()
        .filter(|path| path.exists())
        .and_then(|path| match knx_productdb::open_read_only(&path) {
            Ok(products) => Some(products.conn),
            Err(error) => {
                eprintln!(
                    "warning: failed to open product database at {}: {error}",
                    path.display()
                );
                None
            }
        });
    let options = knx_app::documentation::report_options(
        &project,
        products.as_ref(),
        chrono::Utc::now(),
        parsed.language,
        knx_report::ReportSection::ALL.into_iter().collect(),
    );
    let report = knx_report::render_html(&project, &options);

    if let Err(e) = std::fs::write(&parsed.output, report.html.as_bytes()) {
        eprintln!("failed to write {}: {e}", parsed.output);
        return ExitCode::FAILURE;
    }

    print_doc_export_report(&parsed.output, &report);
    // No third exit code here: unlike `import`'s `EXIT_IMPORTED_WITH_ERRORS`,
    // `report.warnings` describes the project the render walked, not a
    // failed export — `render_html` has no `Result` because it cannot
    // fail this way. A document that carries warnings is still a
    // complete, correct report.
    ExitCode::SUCCESS
}

/// Prints a documentation export's report as human-readable lines, mirroring
/// `print_export_report` — every warning `knx-report` found, not just a
/// count, so nothing it reported is silently dropped on the way to the
/// terminal.
fn print_doc_export_report(output: &str, report: &knx_report::HtmlReport) {
    println!("exported documentation to {output}");
    println!("  {} warning(s)", report.warnings.len());
    for warning in &report.warnings {
        println!("  warning: {}: {}", warning.location, warning.detail);
    }
}

struct DiffArgs {
    a: String,
    b: String,
    exit_code: bool,
}

fn parse_diff_args(args: &[String]) -> Result<DiffArgs, String> {
    let mut a = None;
    let mut b = None;
    let mut exit_code = false;
    for arg in args {
        match arg.as_str() {
            "--exit-code" => exit_code = true,
            other if other.starts_with("--") => {
                return Err(format!("unknown flag: {other}"));
            }
            other if a.is_none() => a = Some(other.to_string()),
            other if b.is_none() => b = Some(other.to_string()),
            other => return Err(format!("unexpected extra argument: {other}")),
        }
    }
    let a = a.ok_or_else(|| "missing <a.knxdb|a.knxproj>".to_string())?;
    let b = b.ok_or_else(|| "missing <b.knxdb|b.knxproj>".to_string())?;
    Ok(DiffArgs { a, b, exit_code })
}

/// `knx diff` — computes and prints "what changed" between two native stores,
/// two raw ETS archives, or one of each. Unlike the server's
/// `POST /api/project/diff`, both sides here are files and are normalized by
/// `knx_app::comparison` before the pure diff receives them.
///
/// Both paths are checked with `Path::exists` *before* either store is
/// opened — this command's own new call site for the gotcha design spec §7
/// names by name: `open_and_migrate` "opens, creating if absent", so a
/// typo'd path would otherwise silently become an empty, freshly created
/// `.knxdb`, and the diff would then dutifully report every entity on the
/// other side as removed instead of failing with a clear "not found".
fn run_diff(args: &[String]) -> ExitCode {
    let parsed = match parse_diff_args(args) {
        Ok(parsed) => parsed,
        Err(e) => {
            eprintln!("{e}\n{USAGE}");
            return if args.iter().any(|arg| arg == "--exit-code") {
                ExitCode::from(2)
            } else {
                ExitCode::FAILURE
            };
        }
    };
    let input_error = || {
        if parsed.exit_code {
            ExitCode::from(2)
        } else {
            ExitCode::FAILURE
        }
    };

    if !Path::new(&parsed.a).exists() {
        eprintln!("store not found: {}", parsed.a);
        return input_error();
    }
    if !Path::new(&parsed.b).exists() {
        eprintln!("store not found: {}", parsed.b);
        return input_error();
    }

    let input_a = match knx_app::comparison::load_comparison_input(Path::new(&parsed.a)) {
        Ok(input) => input,
        Err(error) => {
            eprintln!("{error}");
            return input_error();
        }
    };
    let input_b = match knx_app::comparison::load_comparison_input(Path::new(&parsed.b)) {
        Ok(input) => input,
        Err(error) => {
            eprintln!("{error}");
            return input_error();
        }
    };

    if let Some(report) = &input_a.import_report {
        eprintln!(
            "comparison import report for {}: {}",
            parsed.a,
            report.to_json()
        );
    }
    if let Some(report) = &input_b.import_report {
        eprintln!(
            "comparison import report for {}: {}",
            parsed.b,
            report.to_json()
        );
    }

    let import_error_count = input_a
        .import_report
        .iter()
        .chain(input_b.import_report.iter())
        .map(error_count)
        .sum::<usize>();
    if import_error_count > 0 {
        eprintln!(
            "comparison aborted: {import_error_count} error diagnostics across the normalized ETS input(s)"
        );
        return input_error();
    }

    let diff = knx_diff::diff_projects(&input_a.project, &input_b.project);
    print_diff_report(&diff);
    if parsed.exit_code && !diff.is_empty() {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

// ---------------------------------------------------------------------
// `knx diff` rendering — plain text, `+`/`-`/`~`/`?` prefixed lines (design
// spec §5). Each `*Key` prints its own natural, human-readable form rather
// than a `Debug` dump: an `AreaKey` prints its address, a `LineKey` prints
// "area.line", a `BuildingPartKey` prints its path joined with `/`, a
// `GroupRangeKey` prints "start-end", a `GroupAddressKey` prints the
// address exactly as `knx-diff` already formatted it per the project's own
// `GroupAddressStyle`, and a `DeviceKey` prints its individual address, or
// its ETS id when it has none (design spec §6's `DeviceKey` shape).
// ---------------------------------------------------------------------

fn area_key_display(key: &knx_diff::AreaKey) -> String {
    key.address.to_string()
}

fn line_key_display(key: &knx_diff::LineKey) -> String {
    format!("{}.{}", key.area_address, key.line_address)
}

fn group_range_key_display(key: &knx_diff::GroupRangeKey) -> String {
    format!("{}-{}", key.start, key.end)
}

fn group_address_key_display(key: &knx_diff::GroupAddressKey) -> String {
    key.address.clone()
}

fn building_part_key_display(key: &knx_diff::BuildingPartKey) -> String {
    key.path.join("/")
}

/// `Name in Building/Room`, plus the ETS id when the Function has one.
fn function_key_display(key: &knx_diff::FunctionKey) -> String {
    let base = format!("{} in {}", key.name, key.location.join("/"));
    match &key.ets_id {
        Some(id) => format!("{base} ({id})"),
        None => base,
    }
}

fn device_key_display(key: &knx_diff::DeviceKey) -> String {
    match &key.address {
        Some(address) => address.clone(),
        None => key.ets_id.clone().unwrap_or_else(|| "-".to_string()),
    }
}

fn com_object_key_display(key: &knx_diff::ComObjectKey) -> String {
    key.number.to_string()
}

fn parameter_key_display(key: &knx_diff::ParameterKey) -> String {
    key.ets_id.clone()
}

/// Prints one `+`/`-`/`~`/`?` line per `added`/`removed`/`changed`/
/// `ambiguous` entry of a generic `EntityTable<K, F>`, in that order — the
/// "four-line shape" every entity kind but devices shares. `indent` is `""`
/// at the top level, `"  "` for a device's nested `com_objects`/
/// `parameters` tables.
fn print_entity_table<K, F: knx_diff::FieldDiff>(
    table: &knx_diff::EntityTable<K, F>,
    label: &str,
    indent: &str,
    key_display: impl Fn(&K) -> String,
) {
    for (key, _) in &table.added {
        println!("{indent}+ {label} {}", key_display(key));
    }
    for (key, _) in &table.removed {
        println!("{indent}- {label} {}", key_display(key));
    }
    for change in &table.changed {
        for field in change.field_changes() {
            println!(
                "{indent}~ {label} {}: {}: {} -> {}",
                key_display(&change.key),
                field.field,
                field.left,
                field.right
            );
        }
    }
    for note in &table.ambiguous {
        println!(
            "{indent}? {label} {}: {} left candidate(s), {} right candidate(s)",
            key_display(&note.key),
            note.left_candidates,
            note.right_candidates
        );
    }
}

/// Devices' own printer: same four-line shape as [`print_entity_table`],
/// except a `~ device` line additionally prints, indented two spaces, one
/// line per changed communication object and parameter — including when
/// `changed_fields` is itself empty (`"(own fields unchanged)"`), so a
/// device whose only change is a nested communication object or parameter
/// is never silently dropped (orchestrator ruling 1).
fn print_device_table(table: &knx_diff::DeviceTable) {
    for (key, _) in &table.added {
        println!("+ device {}", device_key_display(key));
    }
    for (key, _) in &table.removed {
        println!("- device {}", device_key_display(key));
    }
    for change in &table.changed {
        let own_field_changes = change.field_changes();
        if own_field_changes.is_empty() {
            println!(
                "~ device {}: (own fields unchanged)",
                device_key_display(&change.key)
            );
        } else {
            for field in own_field_changes {
                println!(
                    "~ device {}: {}: {} -> {}",
                    device_key_display(&change.key),
                    field.field,
                    field.left,
                    field.right
                );
            }
        }
        print_entity_table(
            &change.com_objects,
            "communication object",
            "  ",
            com_object_key_display,
        );
        print_entity_table(&change.parameters, "parameter", "  ", parameter_key_display);
    }
    for note in &table.ambiguous {
        println!(
            "? device {}: {} left candidate(s), {} right candidate(s)",
            device_key_display(&note.key),
            note.left_candidates,
            note.right_candidates
        );
    }
}

fn print_field_change(label: &str, change: &knx_diff::FieldChange) {
    println!(
        "~ {label}: {}: {} -> {}",
        change.field, change.left, change.right
    );
}

fn print_installation_diff(installation: &knx_diff::InstallationDiff) {
    match installation.status {
        knx_diff::EntityStatus::Added => println!("+ installation {}", installation.id),
        knx_diff::EntityStatus::Removed => println!("- installation {}", installation.id),
        knx_diff::EntityStatus::Matched => {}
    }
    for change in &installation.field_changes {
        print_field_change(&format!("installation {}", installation.id), change);
    }

    print_entity_table(&installation.areas, "area", "", area_key_display);
    print_entity_table(&installation.lines, "line", "", line_key_display);
    print_entity_table(
        &installation.group_ranges,
        "group range",
        "",
        group_range_key_display,
    );
    print_entity_table(
        &installation.group_addresses,
        "group address",
        "",
        group_address_key_display,
    );
    print_entity_table(
        &installation.buildings,
        "building",
        "",
        building_part_key_display,
    );
    print_device_table(&installation.devices);
    print_entity_table(
        &installation.functions,
        "function",
        "",
        function_key_display,
    );
}

/// Prints a `ProjectDiff` as plain text (design spec §5): `"no differences
/// found"` when nothing differs anywhere, otherwise `info_changes`, then
/// each installation's own status/field changes and entity tables in turn.
fn print_diff_report(diff: &knx_diff::ProjectDiff) {
    if diff.is_empty() {
        println!("no differences found");
        return;
    }

    for change in &diff.info_changes {
        print_field_change("project info", change);
    }

    for installation in &diff.installations {
        print_installation_diff(installation);
    }
}

struct GaImportArgs {
    store: String,
    input: String,
    dry_run: bool,
    confirmation_token: Option<String>,
    /// MODEL-01: `None` = the first installation.
    installation: Option<knx_core::InstallationId>,
    /// The file's encoding as the user stated it; UTF-8 unless `--encoding`.
    encoding: knx_csv::CsvEncoding,
    /// `--clear-blank-descriptions`: a blank `Description` cell removes an
    /// existing description, a destructive change that needs `--confirm`.
    clear_blank_descriptions: bool,
}

fn parse_ga_import_args(args: &[String]) -> Result<GaImportArgs, String> {
    let mut store = None;
    let mut input = None;
    let mut dry_run = false;
    let mut confirmation_token = None;
    let mut installation = None;
    let mut encoding = knx_csv::CsvEncoding::default();
    let mut clear_blank_descriptions = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--dry-run" => dry_run = true,
            "--clear-blank-descriptions" => clear_blank_descriptions = true,
            "--encoding" => {
                i += 1;
                let label = take_value(args, i, "--encoding")?;
                encoding = knx_csv::CsvEncoding::from_label(&label).ok_or_else(|| {
                    format!("unknown --encoding {label:?}: expected utf-8 or windows-1252")
                })?;
            }
            "--installation" => {
                i += 1;
                installation = Some(parse_installation(take_value(args, i, "--installation")?)?);
            }
            "--confirm" => {
                i += 1;
                confirmation_token = Some(take_value(args, i, "--confirm")?);
            }
            other if other.starts_with("--") => {
                return Err(format!("unknown flag: {other}"));
            }
            other if store.is_none() => store = Some(other.to_string()),
            other if input.is_none() => input = Some(other.to_string()),
            other => return Err(format!("unexpected extra argument: {other}")),
        }
        i += 1;
    }
    let store = store.ok_or_else(|| "missing <store.knxdb>".to_string())?;
    let input = input.ok_or_else(|| "missing <in.csv>".to_string())?;
    Ok(GaImportArgs {
        store,
        input,
        dry_run,
        confirmation_token,
        installation,
        encoding,
        clear_blank_descriptions,
    })
}

/// `knx ga-import` — reads `in.csv` as "KNXBench group-address CSV v1"
/// text, plans the edit against the store's project (design §4), and,
/// unless any row is a row-level error, applies the single resulting
/// `Command::Batch` and saves the store. `--dry-run` runs the identical
/// plan and prints the identical report but returns before the `apply`/
/// `save_project` calls below, so the store is provably untouched — the
/// printed report is built solely from `plan.report`, never from whether
/// the save happened, so it is byte-identical either way. A single
/// trailing `store written: yes|no (reason)` line is appended *after*
/// that report body on every terminal path, so it can never make the
/// report itself diverge between a dry run and a real one, and a reader
/// never has to infer from the exit code or counts alone whether a save
/// actually happened.
fn run_ga_import(args: &[String]) -> ExitCode {
    let parsed = match parse_ga_import_args(args) {
        Ok(parsed) => parsed,
        Err(e) => {
            eprintln!("{e}\n{USAGE}");
            return ExitCode::FAILURE;
        }
    };

    // Planned against a read-only view (KL-157): a dry run, a rejected CSV
    // or a refused confirmation leaves an older file exactly as it was. Only
    // the save below opens the file for writing.
    let store_path = PathBuf::from(&parsed.store);
    let conn = match open_native_for_reading(&store_path) {
        Ok(conn) => conn,
        Err(e) => {
            eprintln!("failed to open store at {}: {e}", parsed.store);
            return ExitCode::FAILURE;
        }
    };

    let mut project = match knx_store::load_project_reporting(&conn) {
        Ok((project, repair)) => {
            // ADR-0039 D7: a repair is never silent. `ga-import` is the one
            // CLI command that writes the file back, so the user learns why
            // the saved counters differ from what was on disk.
            if let Some(repair) = repair {
                eprintln!(
                    "warning: raised a stored id counter that was below an id already in use \
                     (stored {:?}, repaired {:?}); no project content was changed",
                    repair.stored, repair.repaired
                );
            }
            project
        }
        Err(e) => {
            eprintln!("failed to load project from store: {e}");
            return ExitCode::FAILURE;
        }
    };

    // A semantic snapshot catches changes committed through SQLite WAL as
    // well as main-file changes, and ignores SQLite bookkeeping bytes that
    // do not alter the project the user previewed.
    let expected_project = project.clone();
    let project_snapshot = format!("{project:?}");

    let bytes = match std::fs::read(&parsed.input) {
        Ok(bytes) => bytes,
        Err(e) => {
            eprintln!("failed to read {}: {e}", parsed.input);
            return ExitCode::FAILURE;
        }
    };
    let text = match knx_csv::decode_csv_bytes(&bytes, parsed.encoding) {
        Ok(text) => text,
        Err(e) => {
            eprintln!("failed to read {}: {e}", parsed.input);
            return ExitCode::FAILURE;
        }
    };

    let parsed_csv = knx_csv::parse_group_addresses(&text, project.info.group_address_style);
    let options = knx_csv::CsvImportOptions {
        clear_blank_descriptions: parsed.clear_blank_descriptions,
    };
    let plan = knx_csv::plan_import_with(&project, &parsed_csv, parsed.installation, options);

    print_import_report(&parsed.input, &plan.report);

    let has_row_errors = plan
        .report
        .problems
        .iter()
        .any(|p| p.severity == knx_csv::Severity::Error);
    if has_row_errors {
        // design §4's all-or-nothing rule: `plan.command` is already `None`
        // here, so nothing below would have applied anyway — returning
        // early just keeps that guarantee explicit and keeps the store
        // untouched for both a real run and `--dry-run` alike.
        println!("store written: no (rejected)");
        return ExitCode::from(EXIT_IMPORTED_WITH_ERRORS);
    }

    if !plan.report.destructive_changes.is_empty() {
        let token = ga_import_confirmation_token(
            project_snapshot.as_bytes(),
            &bytes,
            parsed.installation,
            parsed.encoding,
            options,
        );
        println!("confirmation token: {token}");
        if parsed.dry_run || parsed.confirmation_token.is_none() {
            println!("store written: no (destructive confirmation required)");
            return ExitCode::SUCCESS;
        }
        if parsed.confirmation_token.as_deref() != Some(token.as_str()) {
            eprintln!("confirmation token is stale or does not match this project and CSV");
            println!("store written: no (stale confirmation)");
            return ExitCode::FAILURE;
        }
    }

    if parsed.dry_run {
        println!("store written: no (dry run)");
        return ExitCode::SUCCESS;
    }

    match plan.command {
        Some(command) => {
            if let Err(e) = command.apply(&mut project) {
                eprintln!("failed to apply import: {e}");
                println!("store written: no (error)");
                return ExitCode::FAILURE;
            }
            // The deliberate write: opening for it upgrades an older file in
            // place (the remaining KL-157 boundary). The stored project is
            // compared with what was planned inside the save's transaction.
            drop(conn);
            let saved = match knx_store::open_existing_and_migrate(&store_path) {
                Ok(writable) => {
                    knx_store::save_project_if_unchanged(&writable, &expected_project, &project)
                        .map_err(|e| {
                            let stale = matches!(e, knx_store::StoreError::ConcurrentModification);
                            (e.to_string(), stale)
                        })
                }
                Err(e) => Err((e.to_string(), false)),
            };
            if let Err((message, stale)) = saved {
                eprintln!("failed to save project to store: {message}");
                let status = if stale { "stale confirmation" } else { "error" };
                println!("store written: no ({status})");
                return ExitCode::FAILURE;
            }
            println!("store written: yes");
        }
        None => {
            // No row created or updated anything (the report's own "nothing
            // to do" line already said so) — there is nothing to apply, so
            // `save_project` is never called.
            println!("store written: no (nothing to do)");
        }
    }

    ExitCode::SUCCESS
}

/// Binds the semantic project snapshot, the raw CSV bytes, the installation
/// the chosen encoding and import options. Without `--installation`, with
/// the default UTF-8 encoding and no option the token is unchanged from
/// before any of them existed.
fn ga_import_confirmation_token(
    project: &[u8],
    csv: &[u8],
    installation: Option<knx_core::InstallationId>,
    encoding: knx_csv::CsvEncoding,
    options: knx_csv::CsvImportOptions,
) -> String {
    use sha2::{Digest as _, Sha256};

    let mut hasher = Sha256::new();
    hasher.update(b"knxbench-ga-import-v1\0");
    hasher.update((project.len() as u64).to_le_bytes());
    hasher.update(project);
    // MODEL-01: a preview for one installation must not confirm another.
    // Without `--installation` the token is unchanged from before.
    if let Some(id) = installation {
        hasher.update(b"\0installation\0");
        hasher.update([id.0]);
    }
    // The same bytes decode differently in another encoding, so a preview
    // under one must not confirm an apply under the other.
    if encoding != knx_csv::CsvEncoding::Utf8 {
        hasher.update(b"\0encoding\0");
        hasher.update(encoding.label().as_bytes());
    }
    // A preview that clears descriptions must not confirm one that keeps
    // them, nor the other way round.
    if options.clear_blank_descriptions {
        hasher.update(b"\0clear-blank-descriptions\0");
    }
    hasher.update(csv);
    format!("{:x}", hasher.finalize())
}

/// Prints an import report as human-readable lines (design §7). Shared
/// verbatim between a real import and `--dry-run` — see `run_ga_import` —
/// so the two can never drift apart.
fn print_import_report(input: &str, report: &knx_csv::CsvImportReport) {
    println!("imported {input}");
    println!(
        "  {} row(s) read, {} created, {} updated, {} readdressed, {} deleted, {} unchanged",
        report.rows_read,
        report.created,
        report.updated,
        report.readdressed,
        report.deleted,
        report.unchanged
    );
    if report.descriptions_cleared > 0 {
        println!(
            "  {} description(s) cleared by blank cells",
            report.descriptions_cleared
        );
    }
    if report.created == 0 && report.updated == 0 && report.readdressed == 0 && report.deleted == 0
    {
        println!("  nothing to do");
    }
    for change in &report.destructive_changes {
        let target = change
            .target_address
            .map(|address| format!(" -> {}", address.raw()))
            .unwrap_or_default();
        println!(
            "  {:?} row {}: {}{} (stable id {}, {} affected link(s))",
            change.action,
            change.row,
            change.source_address.raw(),
            target,
            change.id.0,
            change.affected_links.len()
        );
    }
    for ignored in &report.ignored_columns {
        let reason = match ignored.reason {
            knx_csv::IgnoredColumnReason::ReadOnly => {
                "read-only validation column, never applied on import"
            }
            knx_csv::IgnoredColumnReason::Unknown => "unrecognized column",
        };
        println!("  ignored column '{}' ({reason})", ignored.name);
    }
    for problem in &report.problems {
        print_csv_problem(problem);
    }
}

/// `knx products list|ingest|show|verify|identity|family|order-number` —
/// inspection and separate ingest of the shared product database (spec §8,
/// ADR-0043).
fn run_products(args: &[String]) -> ExitCode {
    match args.first().map(String::as_str) {
        Some("list") => run_products_list(&args[1..]),
        Some("ingest") => run_products_ingest(&args[1..]),
        Some("update") => catalog_update::run_update(&args[1..]),
        Some("restore") => catalog_update::run_restore(&args[1..]),
        Some("show") => run_products_show(&args[1..]),
        Some("verify") => run_products_verify(&args[1..]),
        Some("identity") => run_products_identity(&args[1..]),
        Some("family") => run_products_family(&args[1..]),
        Some("order-number") => run_products_order_number(&args[1..]),
        Some("coverage") => run_products_coverage(&args[1..]),
        Some("inspect-legacy") => legacy_inspect::run(&args[1..]),
        Some("inspect-distribution") => distribution_inspect::run(&args[1..]),
        Some("import-legacy") => legacy_import::run(&args[1..]),
        Some("legacy-password") => legacy_password::run(&args[1..]),
        _ => {
            eprintln!("{USAGE}");
            ExitCode::FAILURE
        }
    }
}

/// Pulls `--product-db <path>` out of an arbitrary flag/positional mix,
/// returning what is left over (in order) as the positional arguments.
fn split_product_db_flag(args: &[String]) -> Result<(Option<String>, Vec<String>), String> {
    let mut product_db = None;
    let mut rest = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--product-db" {
            i += 1;
            product_db = Some(take_value(args, i, "--product-db")?);
        } else {
            rest.push(args[i].clone());
        }
        i += 1;
    }
    Ok((product_db, rest))
}

/// Validate filesystem identities before history, project or product migrations.
fn check_download_history_inputs(
    history: Option<&str>,
    input: &str,
    product_db: Option<&str>,
    key_file: Option<&str>,
) -> Result<(), String> {
    let Some(history) = history else {
        return Ok(());
    };
    let products = resolve_product_db_path(product_db)?;
    let mut inputs = vec![Path::new(input), products.as_path()];
    if let Some(key_file) = key_file {
        inputs.push(Path::new(key_file));
    }
    activity_history_paths::ensure_separate(Path::new(history), &inputs)
        .map_err(|error| error.to_string())
}

/// Opens a saved native project for a command that only reads it (KL-157,
/// ADR-0090): the file is opened read-only, and one saved by an older
/// KNXBench is upgraded in an in-memory copy, never in place. Refuses a
/// missing path, a foreign or empty database and a newer schema untouched.
fn open_native_for_reading(
    path: &Path,
) -> Result<knx_store::Connection, knx_store::MigrationError> {
    knx_store::open_existing_read_only(path).map(|store| store.conn)
}

fn open_products_db(explicit: Option<&str>) -> Result<knx_productdb::Connection, String> {
    let path = resolve_product_db_path(explicit)?;
    knx_productdb::open_and_migrate(&path)
        .map_err(|e| format!("failed to open product database at {}: {e}", path.display()))
}

/// [`open_products_db`] for a command that only reads the catalogue: the
/// file is opened read-only and an older one is migrated in memory only
/// (`open_read_only`, as the MCP adapter does, ADR-0090); a missing one
/// reads as an empty in-memory catalogue. The user's file is never created
/// or migrated, so a newer CLI cannot lock an older KNXBench out of it.
fn open_products_db_for_reading(
    explicit: Option<&str>,
) -> Result<knx_productdb::Connection, String> {
    let path = resolve_product_db_path(explicit)?;
    let failed = |e: &dyn std::fmt::Display| {
        format!("failed to open product database at {}: {e}", path.display())
    };
    // `try_exists`, not `exists`: a path that cannot be checked (permission,
    // a file where a directory belongs) is refused, not read as "no catalogue".
    let opened = if path.try_exists().map_err(|e| failed(&e))? {
        knx_productdb::open_read_only(&path).map(|products| products.conn)
    } else {
        knx_productdb::open_and_migrate(Path::new(":memory:"))
    };
    opened.map_err(|e| failed(&e))
}

/// `knx products coverage`: the download support level of every program
/// (`knx_app::download_support`), offline.
fn run_products_coverage(args: &[String]) -> ExitCode {
    let (product_db, rest) = match split_product_db_flag(args) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("{e}\n{USAGE}");
            return ExitCode::FAILURE;
        }
    };
    let manufacturer = match rest.as_slice() {
        [] => None,
        [flag, value] if flag == "--manufacturer" => Some(value.clone()),
        _ => {
            eprintln!("unexpected arguments: {}\n{USAGE}", rest.join(" "));
            return ExitCode::FAILURE;
        }
    };
    let conn = match open_products_db_for_reading(product_db.as_deref()) {
        Ok(conn) => conn,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    let evidence = match knx_app::download_support::shipped_evidence() {
        Ok(evidence) => evidence,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    let rows = match knx_app::download_support::coverage(&conn, manufacturer.as_deref(), &evidence)
    {
        Ok(rows) => rows,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    print!("{}", format_coverage(&rows));
    ExitCode::SUCCESS
}

/// The coverage report: one line per program, then the counts.
fn format_coverage(rows: &[knx_app::download_support::ProgramSupport]) -> String {
    use knx_app::download_support::{CoverageSummary, SupportLevel};
    use std::fmt::Write as _;
    let mut out = String::new();
    for row in rows {
        let detail = match &row.level {
            SupportLevel::Verified { steps, octets, .. } => {
                format!("{steps} steps, {octets} octets")
            }
            SupportLevel::Untested {
                steps,
                octets,
                inferences,
            } => {
                let mut detail = format!("{steps} steps, {octets} octets");
                for inference in inferences {
                    let _ = write!(detail, "; inference {inference}");
                }
                detail
            }
            SupportLevel::Unsupported { category, detail } => format!("{category}: {detail}"),
        };
        let _ = writeln!(
            out,
            "{:<11} {}  {}  {}  {detail}",
            row.level.code(),
            row.program_id,
            row.mask_version.as_deref().unwrap_or("?"),
            row.name.as_deref().unwrap_or(""),
        );
    }
    let summary = CoverageSummary::of(rows);
    let _ = writeln!(
        out,
        "\n{} programs: {} verified, {} untested, {} unsupported",
        summary.programs,
        summary.verified,
        summary.untested,
        summary.programs - summary.verified - summary.untested
    );
    for (category, count) in &summary.unsupported {
        let _ = writeln!(out, "  unsupported {category}: {count}");
    }
    for (mask, (programs, plan)) in &summary.by_mask {
        let _ = writeln!(out, "  {mask}: {plan} of {programs} plan");
    }
    out
}

fn run_products_list(args: &[String]) -> ExitCode {
    let (product_db, rest) = match split_product_db_flag(args) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("{e}\n{USAGE}");
            return ExitCode::FAILURE;
        }
    };
    let mut manufacturer_filter = None;
    let mut i = 0;
    while i < rest.len() {
        match rest[i].as_str() {
            "--manufacturer" => {
                i += 1;
                match take_value(&rest, i, "--manufacturer") {
                    Ok(v) => manufacturer_filter = Some(v),
                    Err(e) => {
                        eprintln!("{e}\n{USAGE}");
                        return ExitCode::FAILURE;
                    }
                }
            }
            other => {
                eprintln!("unknown flag: {other}\n{USAGE}");
                return ExitCode::FAILURE;
            }
        }
        i += 1;
    }

    let conn = match open_products_db_for_reading(product_db.as_deref()) {
        Ok(conn) => conn,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };

    let manufacturers = match knx_productdb::query::manufacturers(&conn) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    for (id, name) in &manufacturers {
        if let Some(filter) = &manufacturer_filter {
            if id != filter {
                continue;
            }
        }
        println!("{id}  {}", name.as_deref().unwrap_or("(unnamed)"));
        match knx_productdb::query::programs(&conn, Some(id)) {
            Ok(programs) => {
                for p in programs {
                    println!(
                        "  {}  {}  application {} v{}  mask {}",
                        p.id,
                        p.name.as_deref().unwrap_or(""),
                        p.application_number.as_deref().unwrap_or("?"),
                        p.application_version.as_deref().unwrap_or("?"),
                        p.mask_version.as_deref().unwrap_or("?"),
                    );
                }
            }
            Err(e) => eprintln!("{e}"),
        }
    }
    ExitCode::SUCCESS
}

fn install_facts_json(facts: Option<&knx_productdb::InstallFacts>) -> serde_json::Value {
    let Some(facts) = facts else {
        return serde_json::json!({ "status": "unavailable", "facts": null });
    };
    serde_json::json!({
        "status": "measured",
        "facts": {
            "counts": facts.counts.iter().map(|row| serde_json::json!({
                "category": row.category.as_str(),
                "disposition": row.disposition.as_str(),
                "count": row.count,
            })).collect::<Vec<_>>(),
            "unknownConstructs": facts.unknown_constructs.iter().map(|unknown| serde_json::json!({
                "xpath": unknown.xpath,
                "kind": unknown.kind.as_str(),
                "name": unknown.name,
                "occurrences": unknown.occurrences,
                "sample": unknown.sample,
            })).collect::<Vec<_>>(),
            "unknownOccurrences": facts.unknown_occurrences,
            "diagnostics": facts.diagnostics.iter().map(|diagnostic| serde_json::json!({
                "kind": diagnostic.kind().as_str(),
                "archivePath": diagnostic.archive_path(),
                "xmlPath": diagnostic.xml_path(),
                "occurrences": diagnostic.occurrences(),
                "detail": diagnostic.detail(),
            })).collect::<Vec<_>>(),
        },
    })
}

fn print_install_facts(facts: Option<&knx_productdb::InstallFacts>) {
    if facts.is_some() {
        println!("facts: measured");
    } else {
        println!("facts: unavailable (historical install; measured encounter data was not stored)");
    }
    println!(
        "install_facts_json {}",
        serde_json::to_string(&install_facts_json(facts))
            .expect("install facts JSON is serializable")
    );
}

/// Reads a product package only when its length fits the package bound.
///
/// The read is also capped one byte past the bound, so a file growing after
/// the metadata check still reaches `install_package`'s own typed refusal
/// instead of being read without limit.
fn read_bounded_package(
    file: &str,
) -> std::io::Result<Result<Vec<u8>, knx_productdb::PackageError>> {
    use std::io::Read;
    let handle = std::fs::File::open(file)?;
    let length = handle.metadata()?.len();
    let limit = knx_productdb::MAX_PACKAGE_INPUT_BYTES;
    if length > limit {
        return Ok(Err(knx_productdb::PackageError::SizeLimit {
            path: file.into(),
        }));
    }
    let mut bytes = Vec::with_capacity(usize::try_from(length).unwrap_or(0));
    handle.take(limit + 1).read_to_end(&mut bytes)?;
    Ok(Ok(bytes))
}

/// A size refusal of the package itself or of one inner package of a wrapper.
fn is_size_refusal(error: &knx_productdb::PackageError) -> bool {
    match error {
        knx_productdb::PackageError::SizeLimit { .. } => true,
        knx_productdb::PackageError::WrapperMember { error, .. } => is_size_refusal(error),
        _ => false,
    }
}

fn print_package_report(prefix: &str, report: &knx_productdb::InstallReport) {
    println!(
        "{prefix}package installed: scheme {}, {} member(s), {} unknown construct(s), {} conflict(s), \
         {} translation(s) captured (program {}, catalog {}, hardware {}, master {}), \
         {} datapoint type(s) dropped as duplicates{}",
        report.scheme,
        report.members.len(),
        report.unknown,
        report.conflicts.len(),
        report.translations.total(),
        report.translations.program,
        report.translations.catalog,
        report.translations.hardware,
        report.translations.master,
        report.dropped_datapoint_types,
        if report.skipped {
            format!(
                " (already known; {} source name(s))",
                report.source_names.len()
            )
        } else {
            String::new()
        },
    );
    print_install_facts(report.facts.as_ref());
}

/// A plain package prints exactly the line it always did; a vendor ZIP
/// prints one block per inner package and names every other member.
fn print_product_file_install(installed: &knx_productdb::ProductFileInstall) {
    let Some(wrapper) = installed.wrapper.as_ref() else {
        for package in &installed.packages {
            print_package_report("", &package.report);
        }
        return;
    };
    println!(
        "vendor ZIP: {} product package(s) installed together, {} other member(s) not installed",
        installed.packages.len(),
        wrapper.other_members.len()
    );
    for package in &installed.packages {
        let path = package.path.as_deref().unwrap_or_default();
        print_package_report(&format!("inner package {path}: "), &package.report);
    }
    for member in &wrapper.other_members {
        let note = match member.kind {
            knx_productdb::WrapperMemberKind::File => "",
            knx_productdb::WrapperMemberKind::AppleDouble => ", macOS metadata",
        };
        println!(
            "not installed: {} ({} bytes, sha256 {}{note})",
            member.path, member.size, member.sha256
        );
    }
}

fn run_products_ingest(args: &[String]) -> ExitCode {
    let (product_db, rest) = match split_product_db_flag(args) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("{e}\n{USAGE}");
            return ExitCode::FAILURE;
        }
    };
    // KL-151 (ADR-0082): complete manufacturer bundles need the larger
    // expansion bounds; only an explicit opt-in accepts their cost.
    let allow_large = rest.iter().any(|arg| arg == "--allow-large-package");
    let rest: Vec<String> = rest
        .into_iter()
        .filter(|arg| arg != "--allow-large-package")
        .collect();
    let limits = if allow_large {
        knx_productdb::PackageLimits::LARGE
    } else {
        knx_productdb::PackageLimits::STANDARD
    };
    let Some(file) = rest.first() else {
        eprintln!("missing <file.knxproj|file.knxprod|file.zip|file.vd2>\n{USAGE}");
        return ExitCode::FAILURE;
    };

    if let Err(error) = knx_etsproj::check_project_filename(Path::new(file)) {
        eprintln!("product ingest refused: {error}");
        return ExitCode::FAILURE;
    }

    let extension = Path::new(file)
        .extension()
        .and_then(|extension| extension.to_str());
    let is_package = extension.is_some_and(|extension| {
        extension.eq_ignore_ascii_case("knxprod") || extension.eq_ignore_ascii_case("vd2")
    });
    // A vendor ZIP of product packages (ADR-0140); a project archive under a
    // `.zip` name still reaches the project import below.
    let is_zip = extension.is_some_and(|extension| extension.eq_ignore_ascii_case("zip"));
    if is_package || is_zip {
        // Size admission precedes reading the file and opening (or creating)
        // the product database, so an oversized input neither lands in memory
        // nor touches the store.
        let bytes = match read_bounded_package(file) {
            Ok(Ok(bytes)) => bytes,
            Ok(Err(refusal)) => {
                eprintln!("failed to install product package {file}: {refusal}");
                return ExitCode::FAILURE;
            }
            Err(error) => {
                eprintln!("failed to read product package {file}: {error}");
                return ExitCode::FAILURE;
            }
        };
        let conn = match open_products_db(product_db.as_deref()) {
            Ok(conn) => conn,
            Err(e) => {
                eprintln!("{e}");
                return ExitCode::FAILURE;
            }
        };
        match knx_productdb::install_product_file(&conn, file, &bytes, limits) {
            Ok(installed) => {
                print_product_file_install(&installed);
                return ExitCode::SUCCESS;
            }
            Err(knx_productdb::PackageError::ProjectArchive) if is_zip => {}
            Err(error) => {
                eprintln!("failed to install product package {file}: {error}");
                if !allow_large && is_size_refusal(&error) {
                    let gib = |bytes: u64| bytes / (1024 * 1024 * 1024);
                    eprintln!(
                        "hint: if the package expands beyond {} GiB, --allow-large-package \
                         raises that total to {} GiB (more memory, time and database space; \
                         the {}-byte file and member bound is the storage ceiling and stays)",
                        gib(knx_productdb::PackageLimits::STANDARD.max_expanded_size),
                        gib(knx_productdb::PackageLimits::LARGE.max_expanded_size),
                        knx_productdb::MAX_PACKAGE_INPUT_BYTES,
                    );
                }
                return ExitCode::FAILURE;
            }
        }
    }

    if allow_large {
        eprintln!(
            "--allow-large-package applies to .knxprod product packages and vendor ZIPs only"
        );
        return ExitCode::FAILURE;
    }

    let outcome = match knx_etsproj::import_knxproj(Path::new(file)) {
        Ok(outcome) => outcome,
        Err(e) => {
            eprintln!("import failed for {file}: {e}");
            return ExitCode::FAILURE;
        }
    };

    // This products-only command has no project opaque store in which to
    // retain an unsupported master. Refuse before opening/migrating its DB.
    if outcome.master_metadata_error.is_some() {
        eprintln!("project master root metadata is unsupported; no product data ingested");
        return ExitCode::FAILURE;
    }

    let conn = match open_products_db(product_db.as_deref()) {
        Ok(conn) => conn,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };

    let mut ingested = 0usize;
    let mut skipped = 0usize;
    for m in &outcome.manufacturer {
        match knx_productdb::ingest_file(&conn, &m.source_path, &m.bytes) {
            Ok(knx_productdb::IngestOutcome::Ingested { .. }) => ingested += 1,
            Ok(knx_productdb::IngestOutcome::Skipped { .. }) => skipped += 1,
            Err(e) => {
                eprintln!("failed to ingest {}: {e}", m.source_path);
                return ExitCode::FAILURE;
            }
        }
    }
    if let Some(master) = outcome
        .opaque
        .iter()
        .find(|e| e.kind == knx_etsproj::opaque::OpaqueKind::MasterData)
    {
        match knx_productdb::ingest_master_data(&conn, &master.bytes) {
            Ok(findings) => {
                for diagnostic in findings.diagnostics {
                    println!(
                        "{}: {}: {}",
                        diagnostic.kind.as_str(),
                        diagnostic.xml_path,
                        diagnostic.detail
                    );
                }
            }
            Err(e) => {
                eprintln!("failed to ingest master data: {e}");
                return ExitCode::FAILURE;
            }
        }
    }

    println!("{ingested} manufacturer file(s) ingested, {skipped} already known");
    println!(
        "facts: not applicable (single-file project ingest; package facts are only measured for standalone package installs)"
    );
    ExitCode::SUCCESS
}

fn run_products_show(args: &[String]) -> ExitCode {
    let (product_db, rest) = match split_product_db_flag(args) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("{e}\n{USAGE}");
            return ExitCode::FAILURE;
        }
    };
    let Some(program_id) = rest.first() else {
        eprintln!("missing <program-id>\n{USAGE}");
        return ExitCode::FAILURE;
    };

    let conn = match open_products_db_for_reading(product_db.as_deref()) {
        Ok(conn) => conn,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };

    let programs = match knx_productdb::query::programs(&conn, None) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    let Some(program) = programs.into_iter().find(|p| &p.id == program_id) else {
        eprintln!("no such program: {program_id}");
        return ExitCode::FAILURE;
    };

    let com_objects: i64 = conn
        .query_row(
            "SELECT count(*) FROM com_object WHERE program_id = ?1",
            [program_id],
            |r| r.get(0),
        )
        .unwrap_or(0);
    let parameters: i64 = conn
        .query_row(
            "SELECT count(*) FROM parameter WHERE program_id = ?1",
            [program_id],
            |r| r.get(0),
        )
        .unwrap_or(0);

    println!("{}  {}", program.id, program.name.as_deref().unwrap_or(""));
    println!(
        "  manufacturer {}  application {} v{}  mask {}",
        program.manufacturer_id,
        program.application_number.as_deref().unwrap_or("?"),
        program.application_version.as_deref().unwrap_or("?"),
        program.mask_version.as_deref().unwrap_or("?"),
    );
    println!("  {com_objects} communication object(s), {parameters} parameter(s)");
    let metadata = [
        ("IsSecureEnabled", program.is_secure_enabled.as_deref()),
        (
            "MaxSecurityGroupKeyTableEntries",
            program.max_security_group_key_table_entries.as_deref(),
        ),
        (
            "MaxSecurityIndividualAddressEntries",
            program.max_security_individual_address_entries.as_deref(),
        ),
        (
            "MaxSecurityP2PKeyTableEntries",
            program.max_security_p2p_key_table_entries.as_deref(),
        ),
        (
            "MaxTunnelingUserEntries",
            program.max_tunneling_user_entries.as_deref(),
        ),
        ("MaxUserEntries", program.max_user_entries.as_deref()),
        ("MinEtsVersion", program.min_ets_version.as_deref()),
        ("ReplacesVersions", program.replaces_versions.as_deref()),
    ];
    if metadata.iter().any(|(_, value)| value.is_some()) {
        println!("  source catalogue metadata (uninterpreted; not runtime security support):");
        for (name, value) in metadata {
            if let Some(value) = value {
                println!("    {name}: {value}");
            }
        }
    }
    ExitCode::SUCCESS
}

fn run_products_verify(args: &[String]) -> ExitCode {
    let (product_db, _rest) = match split_product_db_flag(args) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("{e}\n{USAGE}");
            return ExitCode::FAILURE;
        }
    };
    let conn = match open_products_db_for_reading(product_db.as_deref()) {
        Ok(conn) => conn,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    let mismatches = match knx_productdb::verify(&conn) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    for m in &mismatches {
        println!(
            "{}  stored {}  actual {}",
            m.source_path, m.sha256, m.actual_sha256
        );
    }
    println!("{} mismatch(es)", mismatches.len());
    if mismatches.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// Opens the product database and splits exactly `count` positionals, or
/// prints the usage error. Shared by the PDB-11 inspection commands.
fn products_positionals(
    args: &[String],
    count: usize,
    missing: &str,
) -> Result<(knx_productdb::Connection, Vec<String>), ExitCode> {
    let (product_db, rest) = split_product_db_flag(args).map_err(|e| {
        eprintln!("{e}\n{USAGE}");
        ExitCode::FAILURE
    })?;
    if rest.len() != count {
        eprintln!("{missing}\n{USAGE}");
        return Err(ExitCode::FAILURE);
    }
    let conn = open_products_db_for_reading(product_db.as_deref()).map_err(|e| {
        eprintln!("{e}");
        ExitCode::FAILURE
    })?;
    Ok((conn, rest))
}

/// `knx products identity <table> <id>`: the winner and every recorded
/// candidate of one package-content id (ADR-0043).
fn run_products_identity(args: &[String]) -> ExitCode {
    let (conn, rest) = match products_positionals(args, 2, "expected <table> <id>") {
        Ok(v) => v,
        Err(code) => return code,
    };
    let Some(kind) = knx_productdb::IdentityKind::parse(&rest[0]) else {
        let tables: Vec<_> = knx_productdb::IdentityKind::ALL
            .iter()
            .map(|kind| kind.as_table())
            .collect();
        eprintln!(
            "unknown identity table {:?}; expected one of {}",
            rest[0],
            tables.join(", ")
        );
        return ExitCode::FAILURE;
    };
    let report = match knx_productdb::identity_candidates(&conn, kind, &rest[1]) {
        Ok(report) => report,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    println!("{} {}", kind.as_table(), report.logical_id);
    println!(
        "  winner: {}",
        report.winner.as_deref().unwrap_or("(no stored row)")
    );
    println!("  {} candidate(s)", report.candidates.len());
    for candidate in &report.candidates {
        println!(
            "    blob {}  occurrence {}  digest {}  {}  {} package(s)  {}",
            candidate.source_sha256,
            candidate.occurrence,
            &candidate.digest[..16],
            match candidate.same_as_winner {
                Some(true) => "same",
                Some(false) => "differs",
                None => "unknown",
            },
            candidate.packages.len(),
            candidate.source_path,
        );
    }
    for unmeasured in &report.unmeasured {
        println!(
            "  unmeasured blob {}: {}",
            unmeasured.source_sha256, unmeasured.reason
        );
    }
    ExitCode::SUCCESS
}

/// `knx products family <program-id>`: programs sharing its manufacturer
/// and parsed `ApplicationNumber`, with `ReplacesVersions` resolved.
fn run_products_family(args: &[String]) -> ExitCode {
    let (conn, rest) = match products_positionals(args, 1, "expected <program-id>") {
        Ok(v) => v,
        Err(code) => return code,
    };
    let family = match knx_productdb::program_family(&conn, &rest[0]) {
        Ok(Some(family)) => family,
        Ok(None) => {
            eprintln!("no such program: {}", rest[0]);
            return ExitCode::FAILURE;
        }
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    match &family.key {
        knx_productdb::FamilyKey::Number(number) => println!(
            "{}  family {} ApplicationNumber {number}: {} member(s)",
            family.program_id,
            family.manufacturer_id,
            family.members.len()
        ),
        knx_productdb::FamilyKey::Unparsed { raw, reason } => println!(
            "{}  no family: ApplicationNumber {} ({reason})",
            family.program_id,
            raw.as_deref()
                .map_or("absent".to_string(), |raw| format!("{raw:?}")),
        ),
    }
    for member in &family.members {
        let version = match (member.parsed_version, member.application_version.as_deref()) {
            (Some(version), _) => version.to_string(),
            (None, Some(raw)) => format!("{raw:?} (unparsed)"),
            (None, None) => "absent".to_string(),
        };
        println!("  {}  version {version}", member.program_id);
        match &member.replaces {
            knx_productdb::ReplacesVersions::Absent => {}
            knx_productdb::ReplacesVersions::Unparsed { raw, reason } => {
                println!("    ReplacesVersions {raw:?}: not linked ({reason})")
            }
            knx_productdb::ReplacesVersions::Parsed { raw, entries } => {
                println!("    ReplacesVersions {raw:?}");
                for (version, programs) in entries {
                    if programs.is_empty() {
                        println!("      {version}: not installed");
                    } else {
                        println!("      {version}: {}", programs.join(", "));
                    }
                }
            }
        }
    }
    ExitCode::SUCCESS
}

/// `knx products order-number <manufacturer-id> <order-number>`: every
/// winning product with exactly that order number. Never merges them.
fn run_products_order_number(args: &[String]) -> ExitCode {
    let (conn, rest) =
        match products_positionals(args, 2, "expected <manufacturer-id> <order-number>") {
            Ok(v) => v,
            Err(code) => return code,
        };
    let products = match knx_productdb::products_by_order_number(&conn, &rest[0], &rest[1]) {
        Ok(products) => products,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    println!(
        "{} product(s) with order number {:?}",
        products.len(),
        rest[1]
    );
    for product in &products {
        println!(
            "  {}  {}  hardware {}",
            product.product_id,
            product.text.as_deref().unwrap_or(""),
            product.hardware_id
        );
        println!(
            "    programs: {}",
            if product.programs.is_empty() {
                "(none)".to_string()
            } else {
                product.programs.join(", ")
            }
        );
        let schemes: Vec<_> = product.schemes.iter().map(u32::to_string).collect();
        println!(
            "    source blob {}  package scheme(s): {}",
            product.source_sha256,
            if schemes.is_empty() {
                "(no package)".to_string()
            } else {
                schemes.join(", ")
            }
        );
    }
    ExitCode::SUCCESS
}

/// `knx bus monitor` — connects to a real KNXnet/IP gateway over tunnelling
/// and prints decoded telegrams as they arrive (spec §9, Task 9).
fn run_device(args: &[String]) -> ExitCode {
    match args.first().map(String::as_str) {
        Some("download") => run_device_download(&args[1..]),
        Some("compare") => run_device_compare(&args[1..]),
        Some("diagnostics") => device_diagnostics::run(&args[1..]),
        Some("system2-validation") => device_system2_validation::run(&args[1..]),
        Some("system2-prepare") => device_system2_prepare::run(&args[1..]),
        Some("system2-project") => device_system2_project::run(&args[1..]),
        Some("byte-order-probe") => run_device_byte_order_probe(&args[1..]),
        Some("readiness") => run_device_readiness(&args[1..]),
        Some("program-address") => run_device_program_address(&args[1..]),
        Some("reset-address") => run_device_reset_address(&args[1..]),
        Some("address-by-serial") => run_device_address_by_serial(&args[1..]),
        Some("find-serial") => run_device_find_serial(&args[1..]),
        Some("service-control") => run_device_service_control(&args[1..]),
        Some("restore") => run_device_restore(&args[1..]),
        _ => {
            eprintln!("{USAGE}");
            ExitCode::FAILURE
        }
    }
}

/// `knx device download`. Order matters: address, exclusion list and
/// phrase are checked first; then the project and product database are
/// read and the plan is built; only then, and only with the phrase, does a
/// socket open.
fn run_device_download(args: &[String]) -> ExitCode {
    let parsed = match device_download::parse_download_args(args) {
        Ok(parsed) => parsed,
        Err(e) => {
            eprintln!("{e}\n{USAGE}");
            return ExitCode::FAILURE;
        }
    };
    let (target, mode) = match device_download::check_target(&parsed) {
        Ok(checked) => checked,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    if matches!(mode, device_download::Mode::Write { .. }) && parsed.activity_history.is_none() {
        eprintln!(
            "activity history is required for a confirmed download; not sent (add --activity-history <path>)"
        );
        return ExitCode::FAILURE;
    }
    // `open_and_migrate` creates a missing file; a typo must not become an
    // empty project.
    if !Path::new(&parsed.project).exists() {
        eprintln!("project not found: {}", parsed.project);
        return ExitCode::FAILURE;
    }
    if let Err(error) = check_download_history_inputs(
        parsed.activity_history.as_deref(),
        &parsed.project,
        parsed.product_db.as_deref(),
        parsed.key_file.as_deref(),
    ) {
        eprintln!("activity history/input separation refused; not sent: {error}");
        return ExitCode::FAILURE;
    }
    let activity_log = if matches!(mode, device_download::Mode::Write { .. }) {
        use knx_app::commissioning_activity::OneShotLog;
        let path = parsed
            .activity_history
            .as_ref()
            .expect("write history checked above");
        let log = match OneShotLog::for_run(path.into()) {
            Ok(log) => std::sync::Arc::new(log),
            Err(error) => {
                eprintln!("activity history unavailable; not sent: {error}");
                return ExitCode::FAILURE;
            }
        };
        if let Err(error) = log.ensure_write_available() {
            eprintln!("activity history unavailable; not sent: {error}");
            return ExitCode::FAILURE;
        }
        Some(log)
    } else {
        None
    };
    let (project, opaque) = match open_native_for_reading(Path::new(&parsed.project))
        .map_err(|e| e.to_string())
        .and_then(|conn| {
            let project = knx_store::load_project(&conn).map_err(|e| e.to_string())?;
            let opaque = knx_store::load_opaque(&conn).map_err(|e| e.to_string())?;
            Ok((project, opaque))
        }) {
        Ok(read) => read,
        Err(e) => {
            eprintln!("could not read project {}: {e}", parsed.project);
            return ExitCode::FAILURE;
        }
    };
    let project_key = match knx_app::access_key::project_access_key(&opaque) {
        Ok(key) => key,
        Err(e) => {
            eprintln!("project {}: {e}", parsed.project);
            return ExitCode::FAILURE;
        }
    };
    let operator_key = match parsed.key_file.as_deref() {
        None => None,
        Some(path) => match std::fs::read_to_string(path)
            .map_err(|e| e.to_string())
            .and_then(|text| {
                knx_app::access_key::parse_operator_key(&text).map_err(|e| e.to_string())
            }) {
            Ok(key) => Some(key),
            Err(e) => {
                eprintln!("--key-file {path}: {e}");
                return ExitCode::FAILURE;
            }
        },
    };
    let (key, source) = knx_app::access_key::choose_key(operator_key, project_key);
    use knx_app::download_scope::{ScopeRequest, ScopedPrepareError};
    let request = match (parsed.changes, parsed.partial) {
        (true, _) => ScopeRequest::Changes,
        (false, Some(parts)) => ScopeRequest::Partial(parts),
        (false, None) => ScopeRequest::Complete,
    };
    let refused = |e: &knx_app::device_download::PrepareError| {
        eprintln!(
            "no download to device {} prepared (unsupported: {}): {e}",
            target.address(),
            knx_app::project_readiness::prepare_category(e)
        );
        println!("written to the device: no");
        ExitCode::FAILURE
    };
    // Resolved from the project alone first: nothing pending needs no
    // product database and opens none.
    match knx_app::download_scope::resolve_scope(&project, target.address(), request) {
        Ok(resolved) if resolved.resolved.is_none() => {
            print!("{}", device_download::format_advice(&resolved.advice));
            println!(
                "nothing to download: the project marks no application, parameter or group \
                 address part pending; no plan was built"
            );
            println!("written to the device: no");
            return ExitCode::SUCCESS;
        }
        Ok(_) => {}
        Err(e) => return refused(&e),
    }
    let products = match open_products_db_for_reading(parsed.product_db.as_deref()) {
        Ok(conn) => conn,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    let scoped = match knx_app::download_scope::prepare_scoped_download(
        &products,
        &project,
        target.address(),
        request,
    ) {
        Ok(scoped) => scoped,
        Err(ScopedPrepareError::Prepare(e)) => return refused(&e),
        Err(ScopedPrepareError::Partial(e)) => {
            eprintln!(
                "no partial download to device {} prepared: {e}",
                target.address()
            );
            return ExitCode::FAILURE;
        }
    };
    print!("{}", device_download::format_advice(&scoped.advice));
    let Some(prepared) = scoped.prepared else {
        // Resolved above from the same project, so not expected; still no
        // write and no plan in its place.
        eprintln!("no download to device {} prepared", target.address());
        println!("written to the device: no");
        return ExitCode::FAILURE;
    };
    let keying = knx_app::access_key::download_keying(prepared.plan.mask, key, source);
    print!("{}", device_download::format_plan(&prepared, &keying));
    let evidence = match knx_app::download_support::shipped_evidence() {
        Ok(evidence) => evidence,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    let partial_parts = prepared.partial.as_ref().map(|(parts, _)| *parts);
    let level = knx_app::download_support::download_level(&prepared, &evidence);
    print!(
        "{}",
        device_download::format_support(&level, target.address())
    );

    let (gateway, confirmation) = match mode {
        device_download::Mode::Plan if parsed.changes => {
            // `--confirm` is refused beside `--changes`: the write is the
            // explicit command for the concrete scope just printed.
            println!(
                "--changes resolved to {}; to write exactly this plan, {}run:",
                device_download::rerun_scope(partial_parts),
                if device_download::rerun_needs_filling(&parsed) {
                    "fill in each '<...>' placeholder and "
                } else {
                    ""
                }
            );
            println!(
                "  {}",
                device_download::rerun_command(&parsed, target.address(), partial_parts, &level)
            );
            println!("written to the device: no (plan only)");
            return ExitCode::SUCCESS;
        }
        device_download::Mode::Plan => {
            println!(
                "written to the device: no (plan only; add --gateway and --confirm {:?} to write)",
                knx_core::commissioning::mutation::required_confirmation_phrase(
                    target.address(),
                    knx_core::WriteScope::Download
                )
            );
            return ExitCode::SUCCESS;
        }
        device_download::Mode::Write {
            gateway,
            confirmation,
        } => (gateway, confirmation),
    };
    if let Err(e) = device_download::check_acknowledgement(
        &level,
        target.address(),
        parsed.accept_untested.as_deref(),
    ) {
        eprintln!("{e}");
        println!("written to the device: no");
        return ExitCode::FAILURE;
    }
    // Prepared before anything is sent: a report that cannot be prepared
    // stops the write, as on the server (ADR-0121).
    let report = match &parsed.report {
        None => None,
        Some(path) => match knx_app::download_report::prepare_report(
            &products,
            &prepared,
            &level,
            &version_string(),
        ) {
            Ok(report) => Some((std::path::PathBuf::from(path), report)),
            Err(e) => {
                eprintln!("the download report could not be prepared; not sent: {e}");
                println!("written to the device: no");
                return ExitCode::FAILURE;
            }
        },
    };
    let backup_dir = device_download::backup_dir(&parsed);
    println!(
        "backup: what the plan overwrites is read and kept in {} before the first write",
        backup_dir.display()
    );
    let authorisation = match knx_core::WriteAuthorisation::for_hardware(
        target.address(),
        knx_core::WriteScope::Download,
        &confirmation,
    ) {
        Ok(authorisation) => authorisation,
        Err(e) => {
            eprintln!("{e}");
            println!("written to the device: no");
            return ExitCode::FAILURE;
        }
    };
    let mut activity = match activity_log
        .expect("write mode admitted history")
        .start_download(1, target.address())
    {
        Ok(activity) => activity,
        Err(error) => {
            eprintln!("activity history unavailable; not sent: {error}");
            return ExitCode::FAILURE;
        }
    };
    let runtime = match tunnel_runtime::tunnel_runtime() {
        Ok(rt) => rt,
        Err(e) => {
            eprintln!("could not start async runtime: {e}");
            return ExitCode::FAILURE;
        }
    };
    runtime.block_on(async {
        use knx_net::BusConnection;
        let tunnel = match crate::diagnostic_bundle_cli::tapped(
            knx_net::KnxNetIpClient::new().with_tunnel_transport(
                parsed
                    .tunnel_transport
                    .unwrap_or(knx_net::TunnelTransport::Udp),
            ),
            knx_app::operation_recording::OperationKind::Download,
            gateway,
        )
        .connect_tunnel(gateway)
        .await
        {
            Ok(tunnel) => tunnel,
            Err(e) => {
                eprintln!("could not connect to {gateway}: {e}");
                println!("written to the device: no");
                // The history agrees (AR18 review M6): failed, nothing written.
                if let Err(error) = activity.record_never_connected() {
                    eprintln!("activity history could not record the failed connection: {error}");
                }
                return ExitCode::FAILURE;
            }
        };
        eprintln!(
            "connected to {gateway} over {}, assigned individual address {}",
            bus_transport::transport_label(tunnel.transport()),
            tunnel.assigned_address()
        );
        let run = device_download::execute_regular_download(
            &tunnel,
            authorisation,
            keying,
            knx_net::SessionTiming::default(),
            device_download::DownloadRun {
                plan: &prepared.plan,
                backup: &device_download::BackupTarget {
                    dir: &backup_dir,
                    application: &prepared.request.program_id,
                    write_selection: prepared.write_selection,
                    partial: partial_parts,
                    taken: chrono::Local::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, false),
                },
            },
            &mut activity,
            &mut std::io::stdout(),
        )
        .await;
        let skipped = (tunnel.transport() == knx_net::TunnelTransport::Tcp)
            .then(|| tunnel.skipped_frame_count());
        bus_transport::report_skipped_frames(skipped, &mut std::io::stderr());
        let cleanup_ok = match tunnel.disconnect().await {
            Ok(()) => true,
            Err(error) => {
                eprintln!("tunnel disconnect: {error}");
                false
            }
        };
        device_download::finish_regular_download(
            &run,
            cleanup_ok,
            activity,
            report
                .as_ref()
                .map(|(path, report)| (path.as_path(), report)),
            &mut std::io::stdout(),
        )
    })
}

/// `knx device readiness`: every project device, graded as its download
/// would be. Offline.
fn run_device_readiness(args: &[String]) -> ExitCode {
    let parsed = match device_readiness::parse_readiness_args(args) {
        Ok(parsed) => parsed,
        Err(e) => {
            eprintln!("{e}\n{USAGE}");
            return ExitCode::FAILURE;
        }
    };
    if !Path::new(&parsed.project).exists() {
        eprintln!("project not found: {}", parsed.project);
        return ExitCode::FAILURE;
    }
    let project = match open_native_for_reading(Path::new(&parsed.project))
        .map_err(|e| e.to_string())
        .and_then(|conn| knx_store::load_project(&conn).map_err(|e| e.to_string()))
    {
        Ok(project) => project,
        Err(e) => {
            eprintln!("could not read project {}: {e}", parsed.project);
            return ExitCode::FAILURE;
        }
    };
    let products = match open_products_db_for_reading(parsed.product_db.as_deref()) {
        Ok(conn) => conn,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    let evidence = match knx_app::download_support::shipped_evidence() {
        Ok(evidence) => evidence,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    let rows = knx_app::project_readiness::project_readiness(&products, &project, &evidence);
    print!("{}", device_readiness::format_readiness(&rows));
    ExitCode::SUCCESS
}

/// `knx device byte-order-probe`: which octet order a device ETS programmed
/// holds its parameter values in, read only (KL-170, ADR-0119).
fn run_device_byte_order_probe(args: &[String]) -> ExitCode {
    let parsed = match device_byte_order_probe::parse_probe_args(args) {
        Ok(parsed) => parsed,
        Err(e) => {
            eprintln!("{e}\n{USAGE}");
            return ExitCode::FAILURE;
        }
    };
    let target = match parsed
        .target
        .parse::<knx_core::IndividualAddress>()
        .map_err(|e| format!("invalid device address {}: {e}", parsed.target))
        .and_then(|address| knx_core::ContactableAddress::new(address).map_err(|e| e.to_string()))
    {
        Ok(target) => target,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    if !Path::new(&parsed.project).exists() {
        eprintln!("project not found: {}", parsed.project);
        return ExitCode::FAILURE;
    }
    let project = match open_native_for_reading(Path::new(&parsed.project))
        .map_err(|e| e.to_string())
        .and_then(|conn| knx_store::load_project(&conn).map_err(|e| e.to_string()))
    {
        Ok(project) => project,
        Err(e) => {
            eprintln!("could not read project {}: {e}", parsed.project);
            return ExitCode::FAILURE;
        }
    };
    let products = match open_products_db_for_reading(parsed.product_db.as_deref()) {
        Ok(conn) => conn,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    if parsed.system2_source {
        let preview = match knx_app::device_download::prepare_system2_probe_preview(
            &products,
            &project,
            target.address(),
            &parsed.parameter_refs,
        ) {
            Ok(preview) => preview,
            Err(error) => {
                eprintln!("cannot prepare the source preview: {error}");
                return ExitCode::FAILURE;
            }
        };
        return match device_byte_order_probe::print_source_preview(&preview, &mut std::io::stdout())
        {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("could not print the source preview: {error}");
                ExitCode::FAILURE
            }
        };
    }
    let plan = match knx_app::device_download::prepare_byte_order_probe(
        &products,
        &project,
        target.address(),
    ) {
        Ok(plan) => plan,
        Err(e) => {
            eprintln!("nothing to probe for device {}: {e}", target.address());
            return ExitCode::FAILURE;
        }
    };
    if parsed.preview {
        return match device_byte_order_probe::print_preview(&plan, &mut std::io::stdout()) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("could not print the probe preview: {error}");
                ExitCode::FAILURE
            }
        };
    }
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(rt) => rt,
        Err(e) => {
            eprintln!("could not start async runtime: {e}");
            return ExitCode::FAILURE;
        }
    };
    let gateway = parsed
        .gateway
        .expect("non-preview probe requires a gateway");
    runtime.block_on(async {
        use knx_net::BusConnection;
        let tunnel = match crate::diagnostic_bundle_cli::tapped(
            knx_net::KnxNetIpClient::new().with_tunnel_transport(parsed.transport),
            knx_app::operation_recording::OperationKind::ByteOrderProbe,
            gateway,
        )
        .connect_tunnel(gateway)
        .await
        {
            Ok(tunnel) => tunnel,
            Err(e) => {
                eprintln!("could not connect to {gateway}: {e}");
                return ExitCode::FAILURE;
            }
        };
        eprintln!(
            "connected to {gateway} over {}, assigned individual address {}. probing byte order...",
            bus_transport::transport_label(tunnel.transport()),
            tunnel.assigned_address()
        );
        let probed = device_byte_order_probe::probe(
            &tunnel,
            target,
            knx_net::SessionTiming::default(),
            &plan,
            &mut std::io::stdout(),
        )
        .await;
        // Sample before consuming the tunnel, including failed reads; not final-wire totals.
        let skipped = (tunnel.transport() == knx_net::TunnelTransport::Tcp)
            .then(|| tunnel.skipped_frame_count());
        bus_transport::report_skipped_frames(skipped, &mut std::io::stderr());
        if let Err(e) = tunnel.disconnect().await {
            eprintln!("tunnel disconnect: {e}");
        }
        match probed {
            device_byte_order_probe::Probed::Read(_) => ExitCode::SUCCESS,
            device_byte_order_probe::Probed::Failed => ExitCode::FAILURE,
        }
    })
}

/// `knx device compare`: what `knx device download` would change, read
/// only. The same plan as a download (project, product file, `--partial`),
/// then a read-only session: no phrase, because nothing can be written.
fn run_device_compare(args: &[String]) -> ExitCode {
    use knx_app::commissioning_activity::OneShotLog;
    let parsed = match device_compare::parse_compare_args(args) {
        Ok(parsed) => parsed,
        Err(e) => {
            eprintln!("{e}\n{USAGE}");
            return ExitCode::FAILURE;
        }
    };
    let target = match parsed
        .target
        .parse::<knx_core::IndividualAddress>()
        .map_err(|e| format!("invalid device address {}: {e}", parsed.target))
        .and_then(|address| knx_core::ContactableAddress::new(address).map_err(|e| e.to_string()))
    {
        Ok(target) => target,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    if !Path::new(&parsed.project).exists() {
        eprintln!("project not found: {}", parsed.project);
        return ExitCode::FAILURE;
    }
    // Identity admission precedes every history/project/product store opener.
    if let Err(error) = check_download_history_inputs(
        parsed.activity_history.as_deref(),
        &parsed.project,
        parsed.product_db.as_deref(),
        None,
    ) {
        eprintln!("activity history refused; comparison not started: {error}");
        return ExitCode::FAILURE;
    }
    let log = match parsed.activity_history.as_ref() {
        None => None,
        Some(path) => {
            let log = match OneShotLog::for_run(path.into()) {
                Ok(log) => std::sync::Arc::new(log),
                Err(_) => {
                    eprintln!("activity history unavailable; comparison not started");
                    return ExitCode::FAILURE;
                }
            };
            if log.ensure_write_available().is_err() {
                eprintln!("activity history unavailable; comparison not started");
                return ExitCode::FAILURE;
            }
            Some(log)
        }
    };
    let project = match open_native_for_reading(Path::new(&parsed.project))
        .map_err(|e| e.to_string())
        .and_then(|conn| knx_store::load_project(&conn).map_err(|e| e.to_string()))
    {
        Ok(project) => project,
        Err(e) => {
            eprintln!("could not read project {}: {e}", parsed.project);
            return ExitCode::FAILURE;
        }
    };
    let products = match open_products_db_for_reading(parsed.product_db.as_deref()) {
        Ok(conn) => conn,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    // Read only: a program refused for every download (KL-006) is still
    // compared.
    let prepared = match knx_app::device_download::prepare_device_download_for_reading(
        &products,
        &project,
        target.address(),
    )
    .map_err(|e| e.to_string())
    .and_then(|prepared| match parsed.partial {
        None => Ok(prepared),
        Some(parts) => prepared.into_partial(parts).map_err(|e| e.to_string()),
    }) {
        Ok(prepared) => prepared,
        Err(e) => {
            eprintln!("nothing to compare for device {}: {e}", target.address());
            return ExitCode::FAILURE;
        }
    };
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(rt) => rt,
        Err(e) => {
            eprintln!("could not start async runtime: {e}");
            return ExitCode::FAILURE;
        }
    };
    let mut activity = log
        .as_ref()
        .map(|log| log.start("deviceCompare", Some(target.address().to_string())));
    if log
        .as_ref()
        .is_some_and(|log| log.history_state() == "unavailable")
    {
        eprintln!("activity history unavailable; comparison not started");
        return ExitCode::FAILURE;
    }
    let gateway = parsed.gateway;
    runtime.block_on(async {
        use knx_net::BusConnection;
        let tunnel = match crate::diagnostic_bundle_cli::tapped(
            knx_net::KnxNetIpClient::new().with_tunnel_transport(parsed.transport),
            knx_app::operation_recording::OperationKind::Compare,
            gateway,
        )
        .connect_tunnel(gateway)
        .await
        {
            Ok(tunnel) => tunnel,
            Err(e) => {
                if let Some(guard) = activity.take() {
                    guard.finish("failed");
                }
                eprintln!("could not connect to {gateway}: {e}");
                if log
                    .as_ref()
                    .is_some_and(|log| log.history_state() == "unavailable")
                {
                    eprintln!(
                        "activity history unavailable; comparison failure was not durably recorded"
                    );
                }
                return ExitCode::FAILURE;
            }
        };
        eprintln!(
            "connected to {gateway} over {}, assigned individual address {}. comparing read only...",
            bus_transport::transport_label(tunnel.transport()),
            tunnel.assigned_address()
        );
        let compared = device_compare::compare(
            &tunnel,
            target,
            knx_net::SessionTiming::default(),
            &prepared.plan,
            &prepared.image.segments,
            &mut std::io::stdout(),
        )
        .await;
        if let Some(guard) = activity.take() {
            // A difference is a completed observation, not a transport failure.
            guard.finish(match compared {
                device_compare::Compared::Same | device_compare::Compared::Different => "finished",
                device_compare::Compared::Failed => "failed",
            });
        }
        // Sample before consuming the tunnel, including failed reads; not final-wire totals.
        let skipped = (tunnel.transport() == knx_net::TunnelTransport::Tcp)
            .then(|| tunnel.skipped_frame_count());
        bus_transport::report_skipped_frames(skipped, &mut std::io::stderr());
        if let Err(e) = tunnel.disconnect().await {
            eprintln!("tunnel disconnect: {e}");
        }
        if log
            .as_ref()
            .is_some_and(|log| log.history_state() == "unavailable")
        {
            eprintln!("activity history unavailable; comparison result was not durably recorded");
            return ExitCode::FAILURE;
        }
        match compared {
            device_compare::Compared::Same => ExitCode::SUCCESS,
            device_compare::Compared::Different => ExitCode::from(2),
            device_compare::Compared::Failed => ExitCode::FAILURE,
        }
    })
}

/// `knx device restore`: a backup written back. The same load procedure as
/// the download it was taken for, with the backed-up octets; the same
/// phrase as a download, because it is one. It takes a backup of its own
/// first, so a restore can be undone like any download.
fn run_device_restore(args: &[String]) -> ExitCode {
    let mut file = None;
    let mut product_db = None;
    let mut key_file = None;
    let mut backup_dir = None;
    let mut gateway = None;
    let mut tunnel_transport = None;
    let mut confirm = None;
    let mut accept_untested = None;
    let mut activity_history = None;
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--tunnel-transport" {
            if let Err(error) = bus_transport::take_tunnel_transport(&mut tunnel_transport, args, i)
            {
                eprintln!("{error}\n{USAGE}");
                return ExitCode::FAILURE;
            }
            i += 2;
            continue;
        }
        let slot = match args[i].as_str() {
            "--product-db" => &mut product_db,
            "--key-file" => &mut key_file,
            "--backup-dir" => &mut backup_dir,
            "--gateway" => &mut gateway,
            "--confirm" => &mut confirm,
            "--accept-untested" => &mut accept_untested,
            "--activity-history" => &mut activity_history,
            flag if flag.starts_with("--") => {
                eprintln!("unknown flag {flag}\n{USAGE}");
                return ExitCode::FAILURE;
            }
            positional => {
                if file.replace(positional.to_owned()).is_some() {
                    eprintln!("give exactly one backup file\n{USAGE}");
                    return ExitCode::FAILURE;
                }
                i += 1;
                continue;
            }
        };
        match take_value(args, i + 1, &args[i]) {
            Ok(value) => *slot = Some(value),
            Err(e) => {
                eprintln!("{e}\n{USAGE}");
                return ExitCode::FAILURE;
            }
        }
        i += 2;
    }
    let Some(file) = file else {
        eprintln!("missing the backup file\n{USAGE}");
        return ExitCode::FAILURE;
    };
    let gateway = match gateway
        .as_deref()
        .map(bus_transport::parse_gateway)
        .transpose()
    {
        Ok(gateway) => gateway,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };
    if tunnel_transport.is_some() && confirm.is_none() {
        eprintln!("--tunnel-transport is not valid with a plan only; no tunnel is opened");
        return ExitCode::FAILURE;
    }
    if confirm.is_some() && gateway.is_none() {
        eprintln!("--confirm writes to a device and needs --gateway <host:port>");
        return ExitCode::FAILURE;
    }
    if confirm.is_some() && activity_history.is_none() {
        eprintln!(
            "activity history is required for a confirmed restore; not sent (add --activity-history <path>)"
        );
        return ExitCode::FAILURE;
    }
    // History admission must not manufacture a missing recovery input, even
    // when the caller supplied the same path for both files.
    if !Path::new(&file).exists() {
        eprintln!("backup not found: {file}");
        return ExitCode::FAILURE;
    }
    if let Err(error) = check_download_history_inputs(
        activity_history.as_deref(),
        &file,
        product_db.as_deref(),
        key_file.as_deref(),
    ) {
        eprintln!("activity history/input separation refused; not sent: {error}");
        return ExitCode::FAILURE;
    }
    let activity_log = if confirm.is_some() {
        use knx_app::commissioning_activity::OneShotLog;
        let path = activity_history
            .as_ref()
            .expect("write history checked above");
        let log = match OneShotLog::for_run(path.into()) {
            Ok(log) => std::sync::Arc::new(log),
            Err(error) => {
                eprintln!("activity history unavailable; not sent: {error}");
                return ExitCode::FAILURE;
            }
        };
        if let Err(error) = log.ensure_write_available() {
            eprintln!("activity history unavailable; not sent: {error}");
            return ExitCode::FAILURE;
        }
        Some(log)
    } else {
        None
    };
    let stored = match knx_app::device_backup::read_backup(std::path::Path::new(&file)) {
        Ok(stored) => stored,
        Err(e) => {
            eprintln!("{file}: {e}");
            return ExitCode::FAILURE;
        }
    };
    let address = stored.backup.target;
    let target = match knx_core::ContactableAddress::new(address) {
        Ok(target) => target,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    let expected = knx_core::commissioning::mutation::required_confirmation_phrase(
        address,
        knx_core::WriteScope::Download,
    );
    if let Some(given) = &confirm {
        if *given != expected {
            eprintln!(
                "not written: the confirmation for a download to device {address} must read exactly {expected:?}"
            );
            return ExitCode::FAILURE;
        }
    }
    let products = match open_products_db_for_reading(product_db.as_deref()) {
        Ok(conn) => conn,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    let plan = match knx_app::device_backup::prepare_restore(&products, &stored) {
        Ok(plan) => plan,
        Err(e) => {
            eprintln!("no restore of {file} prepared: {e}");
            return ExitCode::FAILURE;
        }
    };
    let evidence = match knx_app::download_support::shipped_evidence() {
        Ok(evidence) => evidence,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    // A restore writes the backup's own octets; the product image and its
    // inferences play no part in what is sent.
    let level = knx_app::download_support::restore_level(&products, &stored, &plan, &evidence);
    let operator_key = match key_file.as_deref() {
        None => None,
        Some(path) => match std::fs::read_to_string(path)
            .map_err(|e| e.to_string())
            .and_then(|text| {
                knx_app::access_key::parse_operator_key(&text).map_err(|e| e.to_string())
            }) {
            Ok(key) => Some(key),
            Err(e) => {
                eprintln!("--key-file {path}: {e}");
                return ExitCode::FAILURE;
            }
        },
    };
    // No project here, so no project key: the operator's or none.
    let (key, source) = knx_app::access_key::choose_key(operator_key, None);
    let keying = knx_app::access_key::download_keying(plan.mask, key, source);
    println!("== restore of device {address}: plan (nothing sent yet) ==");
    println!("backup:  {file}, taken {}", stored.taken);
    println!("program: {}", stored.application);
    print!("{}", device_download::format_support(&level, address));
    println!(
        "octets written to the device: {} (every one is read back)",
        plan.data_octets()
    );

    println!("access key: {}", keying.source);
    println!("steps: {}", plan.steps.len());
    for (index, step) in plan.steps.iter().enumerate() {
        println!("  {:2}: {step}", index + 1);
    }
    let (Some(gateway), Some(confirmation)) = (gateway, confirm) else {
        println!(
            "written to the device: no (plan only; add --gateway and --confirm {expected:?} to write)"
        );
        return ExitCode::SUCCESS;
    };
    if let Err(e) =
        device_download::check_acknowledgement(&level, address, accept_untested.as_deref())
    {
        eprintln!("{e}");
        println!("written to the device: no");
        return ExitCode::FAILURE;
    }
    let authorisation = match knx_core::WriteAuthorisation::for_hardware(
        target.address(),
        knx_core::WriteScope::Download,
        &confirmation,
    ) {
        Ok(authorisation) => authorisation,
        Err(e) => {
            eprintln!("{e}");
            println!("written to the device: no");
            return ExitCode::FAILURE;
        }
    };
    let backup_dir: std::path::PathBuf = match backup_dir {
        Some(dir) => dir.into(),
        None => std::path::Path::new(&file)
            .parent()
            .map_or_else(|| ".".into(), std::path::Path::to_path_buf),
    };
    let mut activity = match activity_log
        .expect("write mode admitted history")
        .start_download(1, target.address())
    {
        Ok(activity) => activity,
        Err(error) => {
            eprintln!("activity history unavailable; not sent: {error}");
            return ExitCode::FAILURE;
        }
    };
    let runtime = match tunnel_runtime::tunnel_runtime() {
        Ok(rt) => rt,
        Err(e) => {
            eprintln!("could not start async runtime: {e}");
            return ExitCode::FAILURE;
        }
    };
    runtime.block_on(async {
        use knx_net::BusConnection;
        let tunnel = match crate::diagnostic_bundle_cli::tapped(knx_net::KnxNetIpClient::new().with_tunnel_transport(tunnel_transport.unwrap_or(knx_net::TunnelTransport::Udp)), knx_app::operation_recording::OperationKind::Download, gateway).connect_tunnel(gateway).await {
            Ok(tunnel) => tunnel,
            Err(e) => {
                eprintln!("could not connect to {gateway}: {e}");
                println!("written to the device: no");
                // As for a download (AR18 re-check N3): failed, nothing written.
                if let Err(error) = activity.record_never_connected() {
                    eprintln!("activity history could not record the failed connection: {error}");
                }
                return ExitCode::FAILURE;
            }
        };
        eprintln!(
            "connected to {gateway} over {}, assigned individual address {}",
            bus_transport::transport_label(tunnel.transport()),
            tunnel.assigned_address()
        );
        let (result, recorded) = device_download::execute_and_record_download(
            &tunnel,
            authorisation,
            keying,
            knx_net::SessionTiming::default(),
            device_download::DownloadRun {
                plan: &plan,
                backup: &device_download::BackupTarget {
                    dir: &backup_dir,
                    application: &stored.application,
                    write_selection: stored.write_selection,
                    partial: stored.partial,
                    taken: chrono::Local::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, false),
                },
            },
            &mut activity,
            &mut std::io::stdout(),
        ).await;
        let skipped = (tunnel.transport() == knx_net::TunnelTransport::Tcp)
            .then(|| tunnel.skipped_frame_count());
        bus_transport::report_skipped_frames(skipped, &mut std::io::stderr());
        let cleanup_ok = match tunnel.disconnect().await {
            Ok(()) => true,
            Err(error) => {
                eprintln!("tunnel disconnect: {error}");
                false
            }
        };
        let cleanup_recorded = activity.record_cleanup(cleanup_ok).map_err(|error| {
            eprintln!("activity history could not record cleanup: {error}; device outcome is unchanged");
        }).is_ok();
        if matches!(result.result, knx_app::commissioning_activity::DownloadResult::Finished { written: device_download::Written::Yes, .. })
            && recorded && cleanup_ok && cleanup_recorded {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        }
    })
}

/// `knx device program-address`. The address, exclusion list and phrase
/// are checked before a socket opens; without the phrase only the steps are
/// printed.
fn run_device_program_address(args: &[String]) -> ExitCode {
    let parsed = match device_address::parse_program_address_args(args) {
        Ok(parsed) => parsed,
        Err(e) => {
            eprintln!("{e}\n{USAGE}");
            return ExitCode::FAILURE;
        }
    };
    let (target, mode) = match device_address::check(&parsed) {
        Ok(checked) => checked,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    let new_address = target.address();
    print!("{}", device_address::format_plan(new_address, parsed.wait));
    let (gateway, authorisation) = match mode {
        device_address::Mode::Plan => {
            println!(
                "address written: no (plan only; confirmed writes currently fail closed before any tunnel: no verified durable pre-write backup for the pressed device)"
            );
            return ExitCode::SUCCESS;
        }
        device_address::Mode::Program {
            gateway,
            authorisation,
        } => (gateway, authorisation),
    };
    if let Err(error) =
        knx_app::individual_address_programming_recovery::require_persistent_pre_write_recovery()
    {
        eprintln!("{error}");
        println!("address written: no");
        return ExitCode::FAILURE;
    }
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(rt) => rt,
        Err(e) => {
            eprintln!("could not start async runtime: {e}");
            return ExitCode::FAILURE;
        }
    };
    runtime.block_on(async {
        use knx_net::BusConnection;
        let tunnel = match crate::diagnostic_bundle_cli::tapped(
            knx_net::KnxNetIpClient::new(),
            knx_app::operation_recording::OperationKind::IndividualAddressProgramming,
            gateway,
        )
        .connect_tunnel(gateway)
        .await
        {
            Ok(tunnel) => tunnel,
            Err(e) => {
                eprintln!("could not connect to {gateway}: {e}");
                println!("address written: no");
                return ExitCode::FAILURE;
            }
        };
        let programmed = device_address::execute(
            &tunnel,
            new_address,
            authorisation,
            knx_net::SessionTiming::default(),
            knx_net::commissioning::programming_button_wait::ButtonWait::up_to(parsed.wait),
            &mut std::io::stdout(),
        )
        .await;
        if let Err(e) = tunnel.disconnect().await {
            eprintln!("tunnel disconnect: {e}");
        }
        if programmed {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        }
    })
}

/// `knx device reset-address`. The named devices, exclusion list and phrase
/// are checked before a socket opens; without the phrase only the steps are
/// printed.
fn run_device_reset_address(args: &[String]) -> ExitCode {
    let parsed = match device_reset_address::parse_reset_address_args(args) {
        Ok(parsed) => parsed,
        Err(e) => {
            eprintln!("{e}\n{USAGE}");
            return ExitCode::FAILURE;
        }
    };
    let (expected, mode) = match device_reset_address::check(&parsed) {
        Ok(checked) => checked,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    print!("{}", device_reset_address::format_plan(&expected));
    let (gateway, authorisation) = match mode {
        device_reset_address::Mode::Plan => {
            println!(
                "address written: no (plan only; confirmed writes currently fail closed before any tunnel: no verified durable pre-write backup for every affected device)"
            );
            return ExitCode::SUCCESS;
        }
        device_reset_address::Mode::Reset {
            gateway,
            authorisation,
        } => (gateway, authorisation),
    };
    if let Err(error) =
        knx_app::individual_address_reset_recovery::require_persistent_pre_write_recovery()
    {
        eprintln!("{error}");
        println!("address written: no");
        return ExitCode::FAILURE;
    }
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(rt) => rt,
        Err(e) => {
            eprintln!("could not start async runtime: {e}");
            return ExitCode::FAILURE;
        }
    };
    runtime.block_on(async {
        use knx_net::BusConnection;
        let tunnel = match crate::diagnostic_bundle_cli::tapped(
            knx_net::KnxNetIpClient::new(),
            knx_app::operation_recording::OperationKind::IndividualAddressReset,
            gateway,
        )
        .connect_tunnel(gateway)
        .await
        {
            Ok(tunnel) => tunnel,
            Err(e) => {
                eprintln!("could not connect to {gateway}: {e}");
                println!("address written: no");
                return ExitCode::FAILURE;
            }
        };
        let reset = device_reset_address::execute(
            &tunnel,
            &expected,
            authorisation,
            knx_net::SessionTiming::default(),
            &mut std::io::stdout(),
        )
        .await;
        if let Err(e) = tunnel.disconnect().await {
            eprintln!("tunnel disconnect: {e}");
        }
        if reset {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        }
    })
}

/// `knx device address-by-serial`. The address, exclusion list, serial
/// number and phrase are checked before a socket opens; without the phrase
/// only the steps are printed.
fn run_device_address_by_serial(args: &[String]) -> ExitCode {
    let parsed = match device_serial::parse_address_by_serial_args(args) {
        Ok(parsed) => parsed,
        Err(e) => {
            eprintln!("{e}\n{USAGE}");
            return ExitCode::FAILURE;
        }
    };
    let serial = match device_serial::resolve_serial(&parsed.source) {
        Ok(serial) => serial,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    let (target, mode) = match device_serial::check(&parsed) {
        Ok(checked) => checked,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    let new_address = target.address();
    print!("{}", device_serial::format_plan(serial, new_address));
    let (gateway, authorisation) = match mode {
        device_serial::Mode::Plan => {
            println!(
                "address written: no (plan only; serial-address writes are blocked pending a durable pre-write backup, even with --gateway and --confirm)"
            );
            return ExitCode::SUCCESS;
        }
        device_serial::Mode::Write {
            gateway,
            authorisation,
        } => (gateway, authorisation),
    };
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(rt) => rt,
        Err(e) => {
            eprintln!("could not start async runtime: {e}");
            return ExitCode::FAILURE;
        }
    };
    runtime.block_on(async {
        use knx_net::BusConnection;
        let tunnel = match crate::diagnostic_bundle_cli::tapped(
            knx_net::KnxNetIpClient::new(),
            knx_app::operation_recording::OperationKind::SerialNumberAddress,
            gateway,
        )
        .connect_tunnel(gateway)
        .await
        {
            Ok(tunnel) => tunnel,
            Err(e) => {
                eprintln!("could not connect to {gateway}: {e}");
                println!("address written: no");
                return ExitCode::FAILURE;
            }
        };
        let written = device_serial::execute(
            &tunnel,
            serial,
            authorisation,
            knx_net::SessionTiming::default(),
            &mut std::io::stdout(),
        )
        .await;
        if let Err(e) = tunnel.disconnect().await {
            eprintln!("tunnel disconnect: {e}");
        }
        if written {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        }
    })
}

/// `knx device find-serial`: MP §2.4 or `PID_SERIAL_NUMBER`, read-only.
fn run_device_find_serial(args: &[String]) -> ExitCode {
    use knx_app::commissioning_activity::OneShotLog;
    let device_serial::FindSerialArgs {
        query,
        gateway,
        transport,
        activity_history,
    } = match device_serial::parse_find_serial_args(args) {
        Ok(parsed) => parsed,
        Err(e) => {
            eprintln!("{e}\n{USAGE}");
            return ExitCode::FAILURE;
        }
    };
    let log = match activity_history {
        None => None,
        Some(path) => {
            let log = match OneShotLog::for_run(path.into()) {
                Ok(log) => std::sync::Arc::new(log),
                Err(_) => {
                    eprintln!("activity history unavailable; lookup not started");
                    return ExitCode::FAILURE;
                }
            };
            if log.ensure_write_available().is_err() {
                eprintln!("activity history unavailable; lookup not started");
                return ExitCode::FAILURE;
            }
            Some(log)
        }
    };
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(rt) => rt,
        Err(e) => {
            eprintln!("could not start async runtime: {e}");
            return ExitCode::FAILURE;
        }
    };
    // Format-2 serialLookup metadata deliberately has no address in either direction.
    let mut activity = log.as_ref().map(|log| log.start("serialLookup", None));
    if log
        .as_ref()
        .is_some_and(|log| log.history_state() == "unavailable")
    {
        eprintln!("activity history unavailable; lookup not started");
        return ExitCode::FAILURE;
    }
    runtime.block_on(async {
        use knx_net::BusConnection;
        let tunnel = match crate::diagnostic_bundle_cli::tapped(
            knx_net::KnxNetIpClient::new().with_tunnel_transport(transport),
            knx_app::operation_recording::OperationKind::SerialNumberAddress,
            gateway,
        )
        .connect_tunnel(gateway)
        .await
        {
            Ok(tunnel) => tunnel,
            Err(e) => {
                if let Some(guard) = activity.take() {
                    guard.finish("failed");
                }
                eprintln!("could not connect to {gateway}: {e}");
                if log
                    .as_ref()
                    .is_some_and(|log| log.history_state() == "unavailable")
                {
                    eprintln!(
                        "activity history unavailable; lookup failure was not durably recorded"
                    );
                }
                return ExitCode::FAILURE;
            }
        };
        eprintln!(
            "connected to {gateway} over {}, assigned individual address {}. looking up serial number/address...",
            bus_transport::transport_label(tunnel.transport()),
            tunnel.assigned_address()
        );
        let found = device_serial::find(&tunnel, &query, knx_net::SessionTiming::default()).await;
        // Sample before consuming the tunnel; skips during disconnect are not included.
        let skipped = (tunnel.transport() == knx_net::TunnelTransport::Tcp)
            .then(|| tunnel.skipped_frame_count());
        bus_transport::report_skipped_frames(skipped, &mut std::io::stderr());
        if let Some(guard) = activity.take() {
            guard.finish(if found.is_ok() { "finished" } else { "failed" });
        }
        let history_ok = !log
            .as_ref()
            .is_some_and(|log| log.history_state() == "unavailable");
        if !history_ok {
            eprintln!("activity history unavailable; lookup result was not durably recorded");
        }
        if let Err(e) = tunnel.disconnect().await {
            eprintln!("tunnel disconnect: {e}");
        }
        match found {
            Ok(Some(line)) => {
                println!("{line}");
                if history_ok {
                    ExitCode::SUCCESS
                } else {
                    ExitCode::FAILURE
                }
            }
            Ok(None) => {
                println!("no answer (MP §2.4: no device with that serial number on this network)");
                ExitCode::FAILURE
            }
            Err(e) => {
                eprintln!("{e}");
                ExitCode::FAILURE
            }
        }
    })
}

/// `knx device service-control`: `PID_SERVICE_CONTROL` bit 2 (ADR-0051).
/// Reading needs only `--gateway`; changing needs `--enable`/`--disable`
/// and the scope's own phrase, checked before a socket opens.
fn run_device_service_control(args: &[String]) -> ExitCode {
    use knx_app::commissioning_activity::{OneShotLog, WriteOutcome};
    let parsed = match device_service_control::parse_args(args) {
        Ok(parsed) => parsed,
        Err(e) => {
            eprintln!("{e}\n{USAGE}");
            return ExitCode::FAILURE;
        }
    };
    let (target, mode) = match device_service_control::check(&parsed) {
        Ok(checked) => checked,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    let address = target.address();
    let backup_dir =
        std::path::PathBuf::from(parsed.backup_dir.as_deref().unwrap_or("device-backups"));
    let key = match parsed.key_file.as_deref() {
        None => None,
        Some(path) => match std::fs::read_to_string(path)
            .map_err(|e| e.to_string())
            .and_then(|text| {
                knx_app::access_key::parse_operator_key(&text).map_err(|e| e.to_string())
            }) {
            Ok(key) => Some(key),
            Err(e) => {
                eprintln!("--key-file {path}: {e}");
                return ExitCode::FAILURE;
            }
        },
    };
    let plan = knx_core::commissioning::authorisation::AuthorisationPlan::from_operator_key(key);
    let gateway = match &mode {
        device_service_control::Mode::Plan { enable } => {
            print!("{}", device_service_control::format_plan(address, *enable));
            return ExitCode::SUCCESS;
        }
        device_service_control::Mode::Read { gateway }
        | device_service_control::Mode::Write { gateway, .. } => *gateway,
    };
    let writing = matches!(mode, device_service_control::Mode::Write { .. });
    let activity_log = match parsed.activity_history.as_deref() {
        Some(path) => match OneShotLog::for_run(std::path::PathBuf::from(path)) {
            Ok(log) => Some(std::sync::Arc::new(log)),
            Err(_) => {
                eprintln!("activity history is unavailable; not sent");
                return ExitCode::FAILURE;
            }
        },
        None if writing => {
            eprintln!(
                "activity history is required for a confirmed write; use --activity-history <path>; not sent"
            );
            return ExitCode::FAILURE;
        }
        None => None,
    };
    if !writing
        && activity_log
            .as_ref()
            .is_some_and(|log| log.ensure_write_available().is_err())
    {
        eprintln!("activity history unavailable; read not started");
        return ExitCode::FAILURE;
    }
    let mut write_activity = if writing {
        match activity_log
            .as_ref()
            .expect("explicit write history")
            .start_write("serviceControlWrite", Some(address.to_string()))
        {
            Ok(guard) => Some(guard),
            Err(_) => {
                eprintln!("activity history is unavailable; not sent");
                return ExitCode::FAILURE;
            }
        }
    } else {
        None
    };
    let mut read_activity = if !writing {
        activity_log
            .as_ref()
            .map(|log| log.start("serviceControlRead", Some(address.to_string())))
    } else {
        None
    };
    if !writing
        && activity_log
            .as_ref()
            .is_some_and(|log| log.history_state() == "unavailable")
    {
        eprintln!("activity history unavailable; read not started");
        return ExitCode::FAILURE;
    }
    let runtime = match tunnel_runtime::tunnel_runtime() {
        Ok(rt) => rt,
        Err(e) => {
            if let Some(guard) = write_activity.take() {
                guard.finish(WriteOutcome::NotSent);
            }
            if let Some(guard) = read_activity.take() {
                guard.finish("failed");
            }
            eprintln!("could not start async runtime: {e}");
            return ExitCode::FAILURE;
        }
    };
    runtime.block_on(async {
        use knx_net::BusConnection;
        let tunnel = match crate::diagnostic_bundle_cli::tapped(
            knx_net::KnxNetIpClient::new().with_tunnel_transport(
                parsed
                    .tunnel_transport
                    .unwrap_or(knx_net::TunnelTransport::Udp),
            ),
            knx_app::operation_recording::OperationKind::ServiceControl,
            gateway,
        )
        .connect_tunnel(gateway)
        .await
        {
            Ok(tunnel) => tunnel,
            Err(e) => {
                if let Some(guard) = write_activity.take() {
                    guard.finish(WriteOutcome::NotSent);
                }
                if let Some(guard) = read_activity.take() {
                    guard.finish("failed");
                }
                eprintln!("could not connect to {gateway}: {e}");
                return ExitCode::FAILURE;
            }
        };
        eprintln!(
            "connected to {gateway} over {}, assigned individual address {}",
            bus_transport::transport_label(tunnel.transport()),
            tunnel.assigned_address()
        );
        let timing = knx_net::SessionTiming::default();
        let mut out = std::io::stdout();
        let ok = match mode {
            device_service_control::Mode::Read { .. } => {
                device_service_control::read(&tunnel, address, plan, timing, &mut out).await
            }
            device_service_control::Mode::Write {
                enable,
                authorisation,
                ..
            } => {
                device_service_control::execute(
                    &tunnel,
                    plan,
                    timing,
                    authorisation,
                    enable,
                    device_service_control::RecoveryAndHistory {
                        backup_dir: &backup_dir,
                        activity: write_activity.as_ref().expect("admitted write"),
                    },
                    &mut out,
                )
                .await
            }
            device_service_control::Mode::Plan { .. } => unreachable!("returned above"),
        };
        if let Some(guard) = write_activity.take() {
            let outcome = match (ok, guard.send_possible()) {
                (true, true) => WriteOutcome::Verified,
                (true, false) => WriteOutcome::NoChange,
                (false, true) => WriteOutcome::EffectUnverified,
                (false, false) => WriteOutcome::NotSent,
            };
            guard.finish(outcome);
        }
        if let Some(guard) = read_activity.take() {
            guard.finish(if ok { "finished" } else { "failed" });
        }
        let skipped = (tunnel.transport() == knx_net::TunnelTransport::Tcp)
            .then(|| tunnel.skipped_frame_count());
        bus_transport::report_skipped_frames(skipped, &mut std::io::stderr());
        let cleanup_ok = match tunnel.disconnect().await {
            Ok(()) => true,
            Err(e) => {
                eprintln!("tunnel disconnect: {e}");
                false
            }
        };
        let recording_ok = activity_log
            .as_ref()
            .is_none_or(|log| log.history_state() != "unavailable");
        if !recording_ok {
            eprintln!(
                "activity history recording failed; device result and cleanup remain separate"
            );
        }
        if ok && cleanup_ok && (recording_ok || !writing) {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        }
    })
}

fn run_bus(args: &[String]) -> ExitCode {
    match args.first().map(String::as_str) {
        Some("discover") => run_bus_discover(&args[1..]),
        Some("monitor") => run_bus_monitor(&args[1..]),
        Some("write") => run_bus_write(&args[1..]),
        Some("route-monitor") => run_bus_route_monitor(&args[1..]),
        Some("route-send") => run_bus_route_send(&args[1..]),
        Some("scan") => run_bus_scan(&args[1..]),
        _ => {
            eprintln!("{USAGE}");
            ExitCode::FAILURE
        }
    }
}

/// `knx bus discover` — multicasts a `SEARCH_REQUEST` and prints every
/// gateway that answers within the spec's 10s window. Takes no arguments;
/// that's the point (no `--gateway` to already know).
fn run_bus_discover(args: &[String]) -> ExitCode {
    if !args.is_empty() {
        eprintln!("knx bus discover takes no arguments\n{USAGE}");
        return ExitCode::FAILURE;
    }
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(rt) => rt,
        Err(e) => {
            eprintln!("could not start async runtime: {e}");
            return ExitCode::FAILURE;
        }
    };
    runtime.block_on(run_bus_discover_async())
}

/// Printed on stderr whenever `discover()` comes back empty. An empty
/// result and a broken deployment look identical otherwise (GAP_ANALYSIS_ETS.md
/// row E5): discovery only works if `SEARCH_REQUEST`'s multicast datagram
/// actually leaves the machine, which it does not on Docker's default
/// bridge network (see the Dockerfile and README for `--network host`).
/// Written unconditionally, not gated on a "looks like a container" check
/// — there is no such check that would not also misfire on an ordinary
/// host with a firewalled or wrong-interface multicast route, and an empty
/// result there deserves the same hint.
///
/// The firewall half is measured, not guessed (RESEARCH §20.1, 2026-09-29):
/// the gateway answered to the requester's port, and the host's stateful
/// firewall dropped it, because a unicast reply from the gateway's address
/// matches no tracked connection to the multicast group. Core §7.4 says
/// the server answers "to the given HPAI using its discovery endpoint",
/// i.e. from its own address, UDP source port 3671.
const DISCOVER_EMPTY_HINT: &str = "hint: KNXnet/IP discovery depends on IP multicast \
reaching this network segment; an empty result can mean no gateway answered, or that \
the SEARCH_REQUEST never got out — a common cause is running inside a container \
(e.g. Docker's default bridge network) without host networking. A host firewall can \
also drop the gateways' answers: they are unicast from UDP port 3671 and match no \
connection the firewall tracks for the multicast request; allow incoming UDP from \
source port 3671 on the local network, or enter the gateway address by hand \
(--gateway <host:3671>)";

async fn run_bus_discover_async() -> ExitCode {
    use knx_net::BusConnection;
    let client = knx_net::KnxNetIpClient::new();
    match client.discover().await {
        Ok(gateways) if gateways.is_empty() => {
            println!("no gateways responded");
            eprintln!("{DISCOVER_EMPTY_HINT}");
            ExitCode::SUCCESS
        }
        Ok(gateways) => {
            for g in gateways {
                let tag = if g.supports_tunnelling {
                    " [tunnelling]"
                } else {
                    ""
                };
                println!(
                    "{}  {}  {}{}",
                    g.individual_address, g.friendly_name, g.control_endpoint, tag
                );
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("discovery failed: {e}");
            ExitCode::FAILURE
        }
    }
}

struct BusMonitorArgs {
    endpoint: bus_transport::BusEndpoint,
    project: Option<String>,
    /// `--control`: append each telegram's priority, hop count and repeat
    /// flag (KNOWN_LIMITATIONS §147). Off by default, so the line stays
    /// what it was (spec E4-D8).
    control: bool,
}

fn parse_bus_monitor_args(args: &[String]) -> Result<BusMonitorArgs, String> {
    let mut endpoint = bus_transport::EndpointArgs::default();
    let mut project = None;
    let mut control = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--gateway" | "--serial" | "--source" | "--tunnel-transport" => {
                endpoint.take(args, i)?;
                i += 2;
            }
            "--project" => {
                project = Some(take_value(args, i + 1, "--project")?);
                i += 2;
            }
            "--control" => {
                control = true;
                i += 1;
            }
            other => return Err(format!("unrecognized argument: {other}")),
        }
    }
    Ok(BusMonitorArgs {
        endpoint: endpoint.finish()?,
        project,
        control,
    })
}

fn run_bus_monitor(args: &[String]) -> ExitCode {
    let parsed = match parse_bus_monitor_args(args) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("{e}\n{USAGE}");
            return ExitCode::FAILURE;
        }
    };
    let Ok(view) = load_optional_project_bus_view(parsed.project.as_deref()) else {
        return ExitCode::FAILURE;
    };
    let style = bus_address_style(view.as_ref());
    // `None` (not `Some(empty map)`) for the DPTs means "no --project", so
    // `format_telegram` can tell "nothing resolved" from "resolution was
    // never attempted" and stay byte-identical to today's output when the
    // caller passed no `--project` at all (spec E4-D8).
    let (ga_names, ga_dpts) = match view {
        Some(view) => (view.names, Some(view.dpts)),
        None => (std::collections::HashMap::new(), None),
    };

    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(rt) => rt,
        Err(e) => {
            eprintln!("could not start async runtime: {e}");
            return ExitCode::FAILURE;
        }
    };

    runtime.block_on(run_bus_monitor_async(
        parsed.endpoint,
        style,
        ga_names,
        ga_dpts,
        parsed.control,
    ))
}

async fn run_bus_monitor_async(
    endpoint: bus_transport::BusEndpoint,
    style: knx_core::GroupAddressStyle,
    ga_names: std::collections::HashMap<u16, String>,
    ga_dpts: Option<std::collections::HashMap<u16, knx_core::GroupAddressDpt>>,
    show_control: bool,
) -> ExitCode {
    let tunnel = match endpoint.connect(knx_net::TpuartMode::BusMonitor).await {
        Ok(t) => t,
        Err(e) => {
            eprintln!("could not connect to {endpoint}: {e}");
            return ExitCode::FAILURE;
        }
    };
    // Registered before the ready line below: a signal sent once "Ctrl-C to stop" is printed is
    // always seen. Before this point a Ctrl-C keeps its default effect and ends the process.
    let mut interrupt = match bus_transport::Interrupt::register() {
        Ok(interrupt) => interrupt,
        Err(e) => {
            eprintln!("could not listen for Ctrl-C: {e}");
            return ExitCode::FAILURE;
        }
    };
    if matches!(endpoint, bus_transport::BusEndpoint::Serial { .. }) {
        eprintln!("passive TP-UART bus monitor: no data requests or ACK commands");
        eprintln!("connected to {endpoint}, caller-supplied source {} (not assigned in passive mode). Ctrl-C to stop.", tunnel.assigned_address());
    } else if tunnel.ip_transport() == Some(knx_net::TunnelTransport::Tcp) {
        eprintln!(
            "connected to {endpoint} over TCP, assigned individual address {}. Ctrl-C to stop.",
            tunnel.assigned_address()
        );
    } else {
        eprintln!(
            "connected to {endpoint}, assigned individual address {}. Ctrl-C to stop.",
            tunnel.assigned_address()
        );
    }
    let mut telegrams = tunnel.subscribe();
    loop {
        tokio::select! {
            _ = interrupt.recv() => {
                eprintln!("disconnecting...");
                // Sampled now: frames skipped while the disconnect runs are not counted.
                bus_transport::report_skipped_frames(tunnel.skipped_frames(), &mut std::io::stderr());
                return bus_transport::monitor_cleanup_outcome(
                    matches!(endpoint, bus_transport::BusEndpoint::Serial { .. }),
                    tunnel.disconnect().await,
                    &mut std::io::stderr(),
                );
            }
            received = telegrams.recv() => match received {
                Ok(knx_net::TunnelEvent::Telegram(telegram)) => {
                    let line = format_telegram(&telegram, style, &ga_names, ga_dpts.as_ref());
                    if show_control {
                        println!("{line}{}", format_control(&telegram));
                    } else {
                        println!("{line}");
                    }
                }
                Ok(knx_net::TunnelEvent::Closed) => {
                    eprintln!("{}", tunnel.closure_message());
                    if matches!(endpoint, bus_transport::BusEndpoint::Serial { .. }) {
                        return ExitCode::FAILURE;
                    }
                    break;
                }
                Err(tokio::sync::broadcast::error::RecvError::Lagged(n)) => {
                    eprintln!("warning: {n} telegram(s) dropped (receiver too slow)");
                }
                Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
            },
        }
    }
    bus_transport::report_skipped_frames(tunnel.skipped_frames(), &mut std::io::stderr());
    ExitCode::SUCCESS
}

struct BusWriteArgs {
    endpoint: bus_transport::BusEndpoint,
    project: Option<String>,
    dpt: Option<String>,
    input_format: Option<knx_core::DptInputFormat>,
    dry_run: bool,
    group_address: String,
    value: String,
}

fn parse_bus_write_args(args: &[String]) -> Result<BusWriteArgs, String> {
    let mut endpoint = bus_transport::EndpointArgs::default();
    let mut project = None;
    let mut dpt = None;
    let mut input_format = None;
    let mut dry_run = false;
    let mut positional = Vec::new();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--gateway" | "--serial" | "--source" | "--tunnel-transport" => {
                endpoint.take(args, i)?;
                i += 2;
            }
            "--project" => {
                project = Some(take_value(args, i + 1, "--project")?);
                i += 2;
            }
            "--dpt" => {
                dpt = Some(take_value(args, i + 1, "--dpt")?);
                i += 2;
            }
            "--input-format" => {
                let value = take_value(args, i + 1, "--input-format")?;
                input_format = Some(knx_core::DptInputFormat::parse_name(&value).ok_or_else(
                    || {
                        format!(
                            "unknown input format {value:?}; expected canonical, decimal, hexadecimal, binary, or text"
                        )
                    },
                )?);
                i += 2;
            }
            "--dry-run" => {
                dry_run = true;
                i += 1;
            }
            other => {
                positional.push(other.to_string());
                i += 1;
            }
        }
    }
    let [group_address, value] = &positional[..] else {
        return Err("expected exactly one group address and one value".to_string());
    };
    Ok(BusWriteArgs {
        endpoint: endpoint.finish()?,
        project,
        dpt,
        input_format,
        dry_run,
        group_address: group_address.clone(),
        value: value.clone(),
    })
}

/// Parses a `GroupValueWrite` payload as raw wire bytes, with no DPT
/// interpretation: `0`/`1` is a 6-bit inline value (e.g. DPT-1), anything
/// else is read as a hex byte string (optionally `0x`-prefixed, e.g.
/// `2a99`). This used to be `bus write`'s only value grammar; spec E4-D7
/// keeps it as the explicit fallback for when the caller gives neither
/// `--dpt` nor `--project` (see `resolve_write_value`) — not because raw
/// values stopped mattering, but because a bus without a loaded project or
/// a known DPT has nothing more informative to parse against.
fn parse_group_value(s: &str) -> Result<knx_net::GroupValue, String> {
    match s {
        "0" => Ok(knx_net::GroupValue::Short(0)),
        "1" => Ok(knx_net::GroupValue::Short(1)),
        hex => {
            let hex = hex.strip_prefix("0x").unwrap_or(hex);
            if hex.is_empty() || !hex.is_ascii() || hex.len() % 2 != 0 {
                return Err(format!(
                    "value must be 0, 1, or an even-length hex byte string, got {s}"
                ));
            }
            (0..hex.len())
                .step_by(2)
                .map(|i| {
                    u8::from_str_radix(&hex[i..i + 2], 16)
                        .map_err(|_| format!("invalid hex value: {s}"))
                })
                .collect::<Result<Vec<u8>, String>>()
                .map(knx_net::GroupValue::Bytes)
        }
    }
}

/// Picks the encode path per spec E4-D7 and returns the label the
/// `--dry-run` line and any error should show alongside the payload: the
/// `DptRef` actually used, or `"raw"` for the unchanged fallback. Never
/// falls back silently — a `None`/`Conflict` resolution is an error that
/// names what was found and tells the user to pass `--dpt`, because
/// reinterpreting the user's value as raw would be exactly the kind of
/// guess CLAUDE.md and spec E4-D5 forbid.
fn resolve_write_value(
    parsed: &BusWriteArgs,
    ga: knx_core::GroupAddress,
    view: Option<&ProjectBusView>,
) -> Result<(String, knx_net::GroupValue), String> {
    if let Some(dpt_str) = &parsed.dpt {
        let dpt = knx_core::DptRef::parse(dpt_str).map_err(|e| e.to_string())?;
        knx_core::validate_group_write_dpt(dpt).map_err(|e| e.to_string())?;
        let value = match parsed.input_format {
            Some(format) => knx_core::encode(dpt, &parsed.value, format),
            None => knx_core::encode_inferred_format(dpt, &parsed.value),
        }
        .map_err(|e| e.to_string())?;
        return Ok((dpt.to_string(), value));
    }
    if let Some(view) = view {
        let formatted = ga.format(view.style);
        return match view.dpts.get(&ga.raw()) {
            None => Err(format!(
                "no datapoint type resolved for group address {formatted}; pass --dpt"
            )),
            Some(knx_core::GroupAddressDpt::Conflict(dpts)) => {
                let names = dpts
                    .iter()
                    .map(|d| d.to_string())
                    .collect::<Vec<_>>()
                    .join(", ");
                Err(format!(
                    "group address {formatted} has conflicting datapoint types ({names}); pass --dpt"
                ))
            }
            Some(knx_core::GroupAddressDpt::Single(dpt)) => {
                knx_core::validate_group_write_dpt(*dpt).map_err(|e| e.to_string())?;
                let value = match parsed.input_format {
                    Some(format) => knx_core::encode(*dpt, &parsed.value, format),
                    None => knx_core::encode_inferred_format(*dpt, &parsed.value),
                }
                .map_err(|e| e.to_string())?;
                Ok((dpt.to_string(), value))
            }
            // `resolve_project_group_address_dpts` never stores `None` — a missing key
            // means the same thing, and is handled above.
            Some(knx_core::GroupAddressDpt::None) => Err(format!(
                "no datapoint type resolved for group address {formatted}; pass --dpt"
            )),
        };
    }
    if parsed.input_format.is_some() {
        return Err("--input-format requires --dpt or --project".to_string());
    }
    let value = parse_group_value(&parsed.value)?;
    Ok(("raw".to_string(), value))
}

fn run_bus_write(args: &[String]) -> ExitCode {
    let parsed = match parse_bus_write_args(args) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("{e}\n{USAGE}");
            return ExitCode::FAILURE;
        }
    };
    // Everything — project, address, DPT, value — is parsed and validated
    // here, before a socket is ever opened in any path. A given project is
    // read even next to `--dpt`: its style decides how the address is read.
    let Ok(view) = load_optional_project_bus_view(parsed.project.as_deref()) else {
        return ExitCode::FAILURE;
    };
    let style = bus_address_style(view.as_ref());
    let group_address = match knx_core::GroupAddress::parse(&parsed.group_address, style) {
        Ok(ga) => ga,
        Err(e) => {
            eprintln!("invalid group address {}: {e}", parsed.group_address);
            return ExitCode::FAILURE;
        }
    };
    let (dpt_label, value) = match resolve_write_value(&parsed, group_address, view.as_ref()) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };

    if let Err(error) = parsed.endpoint.validate_write(
        knx_net::Destination::Group(group_address),
        knx_net::ApplicationService::GroupValueWrite(value.clone()),
    ) {
        eprintln!("{error}");
        return ExitCode::FAILURE;
    }

    if parsed.dry_run {
        println!(
            "{} {dpt_label} {} -> {}",
            group_address.format(style),
            parsed.value,
            format_group_value_payload(&value),
        );
        return ExitCode::SUCCESS;
    }

    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(rt) => rt,
        Err(e) => {
            eprintln!("could not start async runtime: {e}");
            return ExitCode::FAILURE;
        }
    };
    runtime.block_on(run_bus_write_async(
        parsed.endpoint,
        style,
        group_address,
        value,
    ))
}

async fn run_bus_write_async(
    endpoint: bus_transport::BusEndpoint,
    style: knx_core::GroupAddressStyle,
    group_address: knx_core::GroupAddress,
    value: knx_net::GroupValue,
) -> ExitCode {
    use knx_net::{ApplicationService, Destination};
    let tunnel = match endpoint.connect(knx_net::TpuartMode::Active).await {
        Ok(t) => t,
        Err(e) => {
            eprintln!("could not connect to {endpoint}: {e}");
            return ExitCode::FAILURE;
        }
    };
    let result = tunnel
        .send(
            Destination::Group(group_address),
            ApplicationService::GroupValueWrite(value),
        )
        .await;
    bus_transport::write_outcome(
        matches!(endpoint, bus_transport::BusEndpoint::Serial { .. }),
        tunnel.ip_transport() == Some(knx_net::TunnelTransport::Tcp),
        result,
        tunnel.disconnect().await,
        &group_address.format(style),
        &mut std::io::stdout(),
        &mut std::io::stderr(),
    )
}

struct BusRouteMonitorArgs {
    source_address: String,
    project: Option<String>,
    multicast_group: Option<String>,
}

fn parse_bus_route_monitor_args(args: &[String]) -> Result<BusRouteMonitorArgs, String> {
    let mut source_address = None;
    let mut project = None;
    let mut multicast_group = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--source-address" => {
                source_address = Some(take_value(args, i + 1, "--source-address")?);
                i += 2;
            }
            "--project" => {
                project = Some(take_value(args, i + 1, "--project")?);
                i += 2;
            }
            "--multicast-group" => {
                multicast_group = Some(take_value(args, i + 1, "--multicast-group")?);
                i += 2;
            }
            other => return Err(format!("unrecognized argument: {other}")),
        }
    }
    Ok(BusRouteMonitorArgs {
        source_address: source_address.ok_or_else(|| "--source-address is required".to_string())?,
        project,
        multicast_group,
    })
}

fn run_bus_route_monitor(args: &[String]) -> ExitCode {
    let parsed = match parse_bus_route_monitor_args(args) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("{e}\n{USAGE}");
            return ExitCode::FAILURE;
        }
    };
    let own_address: knx_core::IndividualAddress = match parsed.source_address.parse() {
        Ok(a) => a,
        Err(_) => {
            eprintln!("--source-address must be area.line.device, e.g. 1.1.1");
            return ExitCode::FAILURE;
        }
    };
    let Ok(view) = load_optional_project_bus_view(parsed.project.as_deref()) else {
        return ExitCode::FAILURE;
    };
    let style = bus_address_style(view.as_ref());
    let ga_names = view.map(|view| view.names).unwrap_or_default();
    let multicast_group: Option<std::net::Ipv4Addr> = match &parsed.multicast_group {
        Some(addr) => match addr.parse() {
            Ok(a) => Some(a),
            Err(_) => {
                eprintln!("--multicast-group must be an IPv4 address, e.g. 239.0.2.1");
                return ExitCode::FAILURE;
            }
        },
        None => None,
    };

    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(rt) => rt,
        Err(e) => {
            eprintln!("could not start async runtime: {e}");
            return ExitCode::FAILURE;
        }
    };
    runtime.block_on(run_bus_route_monitor_async(
        own_address,
        style,
        ga_names,
        multicast_group,
    ))
}

async fn run_bus_route_monitor_async(
    own_address: knx_core::IndividualAddress,
    style: knx_core::GroupAddressStyle,
    ga_names: std::collections::HashMap<u16, String>,
    multicast_group: Option<std::net::Ipv4Addr>,
) -> ExitCode {
    use knx_net::BusConnection;
    let client = knx_net::KnxNetIpClient::new();
    let routing = match multicast_group {
        Some(group) => client.connect_routing_to_group(own_address, group).await,
        None => client.connect_routing(own_address).await,
    };
    let routing = match routing {
        Ok(r) => r,
        Err(e) => {
            eprintln!("could not join the routing multicast group: {e}");
            return ExitCode::FAILURE;
        }
    };
    eprintln!("joined routing multicast as {own_address}. Ctrl-C to stop.");
    let mut telegrams = routing.subscribe();
    loop {
        tokio::select! {
            _ = tokio::signal::ctrl_c() => break,
            received = telegrams.recv() => match received {
                // `route-monitor` does not resolve DPTs (out of scope for
                // T29, spec E4-D7/D8 name only `monitor`/`write`) — `None`
                // keeps its output exactly what it was before this task.
                Ok(telegram) => println!("{}", format_telegram(&telegram, style, &ga_names, None)),
                Err(tokio::sync::broadcast::error::RecvError::Lagged(n)) => {
                    eprintln!("warning: {n} telegram(s) dropped (receiver too slow)");
                }
                Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
            },
        }
    }
    ExitCode::SUCCESS
}

struct BusRouteSendArgs {
    source_address: String,
    group_address: String,
    value: String,
    multicast_group: Option<String>,
}

fn parse_bus_route_send_args(args: &[String]) -> Result<BusRouteSendArgs, String> {
    let mut source_address = None;
    let mut multicast_group = None;
    let mut positional = Vec::new();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--source-address" => {
                source_address = Some(take_value(args, i + 1, "--source-address")?);
                i += 2;
            }
            "--multicast-group" => {
                multicast_group = Some(take_value(args, i + 1, "--multicast-group")?);
                i += 2;
            }
            other => {
                positional.push(other.to_string());
                i += 1;
            }
        }
    }
    // Check source_address first to provide clear error messaging
    let source_address =
        source_address.ok_or_else(|| "--source-address is required".to_string())?;
    let [group_address, value] = &positional[..] else {
        return Err("expected exactly one group address and one value".to_string());
    };
    Ok(BusRouteSendArgs {
        source_address,
        group_address: group_address.clone(),
        value: value.clone(),
        multicast_group,
    })
}

fn run_bus_route_send(args: &[String]) -> ExitCode {
    let parsed = match parse_bus_route_send_args(args) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("{e}\n{USAGE}");
            return ExitCode::FAILURE;
        }
    };
    let own_address: knx_core::IndividualAddress = match parsed.source_address.parse() {
        Ok(a) => a,
        Err(_) => {
            eprintln!("--source-address must be area.line.device, e.g. 1.1.1");
            return ExitCode::FAILURE;
        }
    };
    let group_address = match knx_core::GroupAddress::parse(
        &parsed.group_address,
        knx_core::GroupAddressStyle::ThreeLevel,
    ) {
        Ok(ga) => ga,
        Err(e) => {
            eprintln!("invalid group address {}: {e}", parsed.group_address);
            return ExitCode::FAILURE;
        }
    };
    let value = match parse_group_value(&parsed.value) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    let multicast_group: Option<std::net::Ipv4Addr> = match &parsed.multicast_group {
        Some(addr) => match addr.parse() {
            Ok(a) => Some(a),
            Err(_) => {
                eprintln!("--multicast-group must be an IPv4 address, e.g. 239.0.2.1");
                return ExitCode::FAILURE;
            }
        },
        None => None,
    };

    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(rt) => rt,
        Err(e) => {
            eprintln!("could not start async runtime: {e}");
            return ExitCode::FAILURE;
        }
    };
    runtime.block_on(run_bus_route_send_async(
        own_address,
        group_address,
        value,
        multicast_group,
    ))
}

async fn run_bus_route_send_async(
    own_address: knx_core::IndividualAddress,
    group_address: knx_core::GroupAddress,
    value: knx_net::GroupValue,
    multicast_group: Option<std::net::Ipv4Addr>,
) -> ExitCode {
    use knx_net::{ApplicationService, BusConnection, Destination};
    let client = knx_net::KnxNetIpClient::new();
    let routing = match multicast_group {
        Some(group) => client.connect_routing_to_group(own_address, group).await,
        None => client.connect_routing(own_address).await,
    };
    let routing = match routing {
        Ok(r) => r,
        Err(e) => {
            eprintln!("could not join the routing multicast group: {e}");
            return ExitCode::FAILURE;
        }
    };
    // Routing is unconfirmed (Routing v01.05.02 AS §5.1) — "sent", not
    // "wrote", since there's no ACK to confirm delivery, unlike tunnelling.
    match routing
        .send(
            Destination::Group(group_address),
            ApplicationService::GroupValueWrite(value),
        )
        .await
    {
        Ok(()) => {
            println!(
                "sent to {}",
                group_address.format(knx_core::GroupAddressStyle::ThreeLevel)
            );
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("send failed: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run_bus_scan(args: &[String]) -> ExitCode {
    let parsed = match scan::parse_scan_args(args) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("{e}\n{USAGE}");
            return ExitCode::FAILURE;
        }
    };
    // Plan and policy are fully built — including the malformed-`--exclude`
    // and cross-line `--range` checks — before a socket is ever opened.
    // `parse_scan_args` already guaranteed exactly one of `--line` and
    // `--device`; `--device` probes that one address, `--line` sweeps a
    // line (optionally narrowed by `--range`).
    let built = match (&parsed.line, &parsed.device) {
        (Some(line), None) => scan::build_scan_plan(line, parsed.range.as_deref(), &parsed.exclude),
        (None, Some(device)) => scan::build_single_device_plan(device, &parsed.exclude),
        _ => unreachable!("parse_scan_args enforces exactly one of --line / --device"),
    };
    let (plan, range, excluded) = match built {
        Ok(v) => v,
        Err(e) => {
            eprintln!("{e}\n{USAGE}");
            return ExitCode::FAILURE;
        }
    };
    // `--dry-run` prints the plan's shape and stops here, before a probe
    // policy, a project file or a tokio runtime — let alone a socket —
    // ever exist. Modelled on `knx bus write --dry-run`.
    if parsed.dry_run {
        println!("{}", scan::format_dry_run(&plan, &excluded));
        return ExitCode::SUCCESS;
    }
    let policy =
        match scan::build_probe_policy(parsed.timeout_ms.as_deref(), parsed.pause_ms.as_deref()) {
            Ok(p) => p,
            Err(e) => {
                eprintln!("{e}\n{USAGE}");
                return ExitCode::FAILURE;
            }
        };
    let project_addresses = match &parsed.project {
        Some(path) => match load_project_individual_addresses(Path::new(path)) {
            Ok(addrs) => Some(addrs),
            Err(e) => {
                eprintln!("could not load project {path}: {e}");
                return ExitCode::FAILURE;
            }
        },
        None => None,
    };
    let excluded_count = excluded.iter().filter(|a| range.contains(**a)).count();

    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(rt) => rt,
        Err(e) => {
            eprintln!("could not start async runtime: {e}");
            return ExitCode::FAILURE;
        }
    };
    let report = ScanReport {
        policy,
        range,
        excluded,
        excluded_count,
        project_addresses,
    };
    match parsed.endpoint {
        bus_transport::BusEndpoint::Gateway { gateway, transport } => {
            runtime.block_on(run_bus_scan_async(gateway, transport, plan, report))
        }
        endpoint @ bus_transport::BusEndpoint::Serial { .. } => {
            runtime.block_on(run_bus_scan_serial(endpoint, plan, report))
        }
    }
}

/// What `knx bus scan` needs after the probes: policy, plan bounds and the optional project.
struct ScanReport {
    policy: knx_net::ProbePolicy,
    range: scan::ScannedRange,
    excluded: std::collections::HashSet<knx_core::IndividualAddress>,
    excluded_count: usize,
    project_addresses: Option<Vec<knx_core::IndividualAddress>>,
}

/// Runs [`knx_net::scan_line`] over any scan transport, printing each outcome as it arrives.
/// Per-address round trip is [`scan::round_trip`] applied to the wall-clock gap between
/// successive `progress` calls; see that function for what it derives.
async fn probe_and_print(
    link: &impl knx_net::ScanTransport,
    plan: &knx_core::scan::ScanPlan,
    policy: &knx_net::ProbePolicy,
) -> (
    Result<Vec<(knx_core::IndividualAddress, knx_net::ProbeOutcome)>, knx_net::ScanError>,
    std::time::Duration,
) {
    let start = std::time::Instant::now();
    let mut last_instant = start;
    let mut last_outcome: Option<knx_net::ProbeOutcome> = None;
    let pause = policy.inter_probe_pause();
    let result = knx_net::scan_line(link, plan, policy, |addr, outcome| {
        let now = std::time::Instant::now();
        let elapsed = now.duration_since(last_instant);
        let round_trip = scan::round_trip(elapsed, pause, last_outcome);
        println!("{}", scan::format_probe_line(addr, outcome, round_trip));
        last_instant = now;
        last_outcome = Some(outcome);
    })
    .await;
    (result, start.elapsed())
}

/// Prints the summary and optional project comparison; `ok` is false after a transport failure.
fn finish_bus_scan(
    results: &[(knx_core::IndividualAddress, knx_net::ProbeOutcome)],
    ok: bool,
    elapsed: std::time::Duration,
    report: &ScanReport,
) -> ExitCode {
    let summary = scan::summarize(results, report.excluded_count);
    println!(
        "{}",
        scan::format_summary(&summary, elapsed, &report.policy)
    );
    if let Some(project_addresses) = &report.project_addresses {
        let comparison =
            scan::compare_with_project(&report.range, results, &report.excluded, project_addresses);
        println!("{}", scan::format_project_comparison(&comparison));
    }
    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// `knx bus scan --serial`: opens the TP-UART in Active mode (a scan needs the transceiver to
/// acknowledge the replies addressed to `--source`), runs the same read-only `scan_line` and
/// disconnects on success, on every error and on Ctrl-C, because a serial disconnect also
/// resets the transceiver's auto-ACK state (SIGTERM/SIGKILL are not handled). Only `ScanTransport` is used; no write path is reachable.
async fn run_bus_scan_serial(
    endpoint: bus_transport::BusEndpoint,
    plan: knx_core::scan::ScanPlan,
    report: ScanReport,
) -> ExitCode {
    if let Err(e) = plan.verify() {
        eprintln!("scan plan is not safe to run: {e}");
        return ExitCode::FAILURE;
    }
    let mut interrupt = match bus_transport::Interrupt::register() {
        Ok(i) => i,
        Err(e) => {
            eprintln!("could not install the Ctrl-C handler: {e}");
            return ExitCode::FAILURE;
        }
    };
    let client = match endpoint.connect(knx_net::TpuartMode::Active).await {
        Ok(bus_transport::BusLink::Serial(client)) => client,
        Ok(bus_transport::BusLink::Ip(_)) => unreachable!("a serial endpoint opens a TP-UART"),
        Err(e) => {
            eprintln!("could not open {endpoint}: {e}");
            return ExitCode::FAILURE;
        }
    };
    eprintln!(
        "opened {endpoint} as {}. scanning {} candidate address(es)...",
        client.assigned_address(),
        plan.addresses().len()
    );
    let scanned = tokio::select! {
        r = probe_and_print(&client, &plan, &report.policy) => Some(r),
        () = interrupt.recv() => None,
    };
    let cleanup = client.disconnect().await;
    let Some((scan_result, elapsed)) = scanned else {
        eprintln!("interrupted: scan stopped");
        if let Err(e) = cleanup {
            eprintln!("disconnect: {e}; auto-ACK state unknown");
        }
        return ExitCode::FAILURE;
    };
    let mut cleanup_ok = true;
    if let Err(e) = cleanup {
        eprintln!("disconnect: {e}; auto-ACK state unknown");
        cleanup_ok = false;
    }
    match scan_result {
        Ok(results) => {
            if scan::all_vacant(&results) {
                eprintln!("{}", scan::SERIAL_ALL_VACANT_WARNING);
            }
            finish_bus_scan(&results, cleanup_ok, elapsed, &report)
        }
        Err(knx_net::ScanError::Transport { source, completed }) => {
            eprintln!(
                "scan transport failed after {} address(es): {source}",
                completed.len()
            );
            finish_bus_scan(&completed, false, elapsed, &report)
        }
        Err(knx_net::ScanError::Plan(e)) => {
            eprintln!("scan plan is not safe to run: {e}");
            ExitCode::FAILURE
        }
    }
}

/// Opens a tunnel, runs [`probe_and_print`], then prints a summary and (with `--project`)
/// a comparison.
async fn run_bus_scan_async(
    gateway: std::net::SocketAddrV4,
    transport: knx_net::TunnelTransport,
    plan: knx_core::scan::ScanPlan,
    report: ScanReport,
) -> ExitCode {
    use knx_net::BusConnection;
    let client = crate::diagnostic_bundle_cli::tapped(
        knx_net::KnxNetIpClient::new().with_tunnel_transport(transport),
        knx_app::operation_recording::OperationKind::LineScan,
        gateway,
    );
    let tunnel = match client.connect_tunnel(gateway).await {
        Ok(t) => t,
        Err(e) => {
            eprintln!("could not connect to {gateway}: {e}");
            return ExitCode::FAILURE;
        }
    };
    eprintln!(
        "connected to {gateway} over {}, assigned individual address {}. scanning {} candidate address(es)...",
        bus_transport::transport_label(tunnel.transport()),
        tunnel.assigned_address(),
        plan.addresses().len()
    );

    let (scan_result, elapsed_total) = probe_and_print(&tunnel, &plan, &report.policy).await;

    // Sample before consuming the tunnel; skips during disconnect are not included.
    let skipped =
        (tunnel.transport() == knx_net::TunnelTransport::Tcp).then(|| tunnel.skipped_frame_count());
    bus_transport::report_skipped_frames(skipped, &mut std::io::stderr());

    let (results, scan_ok) = match scan_result {
        Ok(results) => (results, true),
        Err(knx_net::ScanError::Transport { source, completed }) => {
            eprintln!(
                "scan transport failed after {} address(es): {source}",
                completed.len()
            );
            (completed, false)
        }
        Err(knx_net::ScanError::Plan(e)) => {
            eprintln!("scan plan is not safe to run: {e}");
            if let Err(e) = tunnel.disconnect().await {
                eprintln!("disconnect: {e}");
            }
            return ExitCode::FAILURE;
        }
    };

    if let Err(e) = tunnel.disconnect().await {
        eprintln!("disconnect: {e}");
    }

    finish_bus_scan(&results, scan_ok, elapsed_total, &report)
}

/// Loads every device's individual address from a stored project, for
/// `bus scan --project`'s comparison only. Read-only: the comparison is
/// printed, never written back into the project (this task discovers, it
/// does not reconcile).
///
/// Checks the path exists before calling `open_and_migrate`, which does
/// not: given a path that does not exist, it happily creates a fresh,
/// empty, freshly-migrated database and hands back a connection to it —
/// exactly the right behaviour for `import`/`ga-import`'s "just show me
/// the store" case, and exactly the wrong one here, where a typo'd
/// `--project` path would otherwise silently compare the scan against an
/// empty project instead of failing loudly.
fn load_project_individual_addresses(
    path: &Path,
) -> Result<Vec<knx_core::IndividualAddress>, String> {
    if !path.exists() {
        return Err(format!(
            "{} does not exist (refusing to create an empty project to compare against)",
            path.display()
        ));
    }
    let conn = open_native_for_reading(path).map_err(|e| e.to_string())?;
    let project = knx_store::project::load_project(&conn).map_err(|e| e.to_string())?;
    Ok(project.devices.iter().filter_map(|d| d.address).collect())
}

/// What a bus command's `--project` contributes, read from the store once
/// so nothing touches the project again per telegram (spec E4-D8).
struct ProjectBusView {
    /// The project's own group-address style: destinations are parsed and
    /// printed in it (AR14, KNOWN_LIMITATIONS §29).
    style: knx_core::GroupAddressStyle,
    /// Raw address -> display name; several installations' distinct names
    /// are all listed (`knx_core::resolve_project_group_address_names`).
    names: std::collections::HashMap<u16, String>,
    /// Raw address -> resolved DPT; a missing key means "no DPT resolved"
    /// (`knx_core::resolve_project_group_address_dpts`).
    dpts: std::collections::HashMap<u16, knx_core::GroupAddressDpt>,
}

/// Loads [`ProjectBusView`] from a stored project. Any failure to open or
/// read a *given* path is reported, never swallowed.
fn load_project_bus_view(path: &Path) -> Result<ProjectBusView, String> {
    let conn = open_native_for_reading(path).map_err(|e| e.to_string())?;
    let project = knx_store::project::load_project(&conn).map_err(|e| e.to_string())?;
    Ok(ProjectBusView {
        style: project.info.group_address_style,
        names: knx_core::resolve_project_group_address_names(&project),
        dpts: knx_core::resolve_project_group_address_dpts(&project),
    })
}

/// Loads `--project` when given; reports a failure on stderr.
fn load_optional_project_bus_view(project: Option<&str>) -> Result<Option<ProjectBusView>, ()> {
    match project {
        None => Ok(None),
        Some(path) => load_project_bus_view(Path::new(path))
            .map(Some)
            .map_err(|e| eprintln!("could not load project {path}: {e}")),
    }
}

/// The style a bus command parses and prints group addresses in: the
/// project's own, or three-level when no `--project` was given.
fn bus_address_style(view: Option<&ProjectBusView>) -> knx_core::GroupAddressStyle {
    view.map_or(knx_core::GroupAddressStyle::ThreeLevel, |view| view.style)
}

/// Renders a raw `GroupValue` the way it always has been rendered — a
/// six-bit inline value visibly distinct from one or more octets — so a
/// payload the codec could not (or was never asked to) turn into an
/// engineering value still prints something a human can read off the bus.
/// Shared between the monitor's undecoded fallback and `bus write
/// --dry-run`'s preview line.
fn format_group_value_payload(v: &knx_net::GroupValue) -> String {
    match v {
        knx_net::GroupValue::Short(bits) => format!("{bits:#04x} (6-bit)"),
        knx_net::GroupValue::Bytes(bytes) => format!("{bytes:02x?}"),
    }
}

/// What `format_telegram` knows about a telegram's destination DPT, folded
/// down from the `Option<&HashMap<..>>` / `Option<&GroupAddressDpt>` double
/// lookup into one match. `NotApplicable` covers both "no `--project` was
/// given at all" (the monitor must stay byte-identical to today, spec
/// E4-D8) and "this destination is not a group address" — a DPT is a group
/// address concept, so an individually-addressed telegram is never
/// annotated even if a project happens to be loaded.
enum DptAnnotation<'a> {
    NotApplicable,
    None,
    Single(&'a knx_core::DptRef),
    Conflict(&'a [knx_core::DptRef]),
}

/// `bus monitor --control`'s suffix: the Ctrl1/Ctrl2 fields a telegram
/// arrived with (KNOWN_LIMITATIONS §147; EMI_IMI v01.04.02 AS §4.1.5.3.2).
/// "repeated" only on an `L_Data.ind`, where R = 0 says the frame is a
/// repetition on the medium (§4.1.5.3.5); on other message kinds the bit
/// means something else and is not shown.
fn format_control(telegram: &knx_net::LDataFrame) -> String {
    use knx_core::commissioning::group_object_table::TransmissionPriority;
    let control = telegram.effective_control();
    let priority = match control.priority {
        TransmissionPriority::System => "system",
        TransmissionPriority::Urgent => "urgent",
        TransmissionPriority::Normal => "normal",
        TransmissionPriority::Low => "low",
    };
    let repeated = matches!(telegram.kind, knx_net::LDataMessageKind::Indication) && control.repeat;
    format!(
        " [priority {priority}, hop count {}{}]",
        control.hop_count,
        if repeated { ", repeated" } else { "" }
    )
}

fn format_telegram(
    telegram: &knx_net::LDataFrame,
    style: knx_core::GroupAddressStyle,
    ga_names: &std::collections::HashMap<u16, String>,
    ga_dpts: Option<&std::collections::HashMap<u16, knx_core::GroupAddressDpt>>,
) -> String {
    use knx_net::Destination;
    let dest = match telegram.destination {
        Destination::Group(ga) => {
            let formatted = ga.format(style);
            match ga_names.get(&ga.raw()) {
                Some(name) => format!("{formatted} ({name})"),
                None => formatted,
            }
        }
        Destination::Individual(ia) => ia.to_string(),
        Destination::SystemBroadcast => "system broadcast".to_string(),
    };
    let dpt = match (ga_dpts, telegram.destination) {
        (Some(map), Destination::Group(ga)) => match map.get(&ga.raw()) {
            None => DptAnnotation::None,
            Some(knx_core::GroupAddressDpt::None) => DptAnnotation::None,
            Some(knx_core::GroupAddressDpt::Single(dpt)) => DptAnnotation::Single(dpt),
            Some(knx_core::GroupAddressDpt::Conflict(dpts)) => DptAnnotation::Conflict(dpts),
        },
        _ => DptAnnotation::NotApplicable,
    };
    format!(
        "{} -> {dest}: {}",
        telegram.source,
        format_service(&telegram.service, &telegram.transport, dpt)
    )
}

fn format_service(
    service: &knx_net::ApplicationService,
    transport: &knx_net::Tpci,
    dpt: DptAnnotation,
) -> String {
    use knx_net::ApplicationService;
    match service {
        ApplicationService::GroupValueRead => "GroupValueRead".to_string(),
        ApplicationService::GroupValueResponse(v) => {
            format!("GroupValueResponse {}", format_decoded_value(v, dpt))
        }
        ApplicationService::GroupValueWrite(v) => {
            format!("GroupValueWrite {}", format_decoded_value(v, dpt))
        }
        ApplicationService::DeviceDescriptorRead { descriptor_type } => {
            format!("DeviceDescriptorRead type={descriptor_type}")
        }
        ApplicationService::DeviceDescriptorResponse {
            descriptor_type,
            data,
        } => {
            format!("DeviceDescriptorResponse type={descriptor_type} data={data:02x?}")
        }
        // The four control PDUs all carry `NoApplicationPdu` — rendering
        // the `Tpci` instead of the fixed string is the only way to tell
        // a `T_Connect` apart from a `T_Disconnect`/`T_ACK`/`T_NAK` in the
        // monitor (task-2 review finding 6).
        ApplicationService::NoApplicationPdu => format_tpci(transport),
        ApplicationService::Other { apci, data } => {
            format!("APCI {apci:#06x} data {data:02x?}")
        }
        // T30's management services (commissioning spec §6.6). Rendered
        // from the service's own `variant_name`/`payload_summary` rather
        // than fifteen near-identical `format!`s — but still listed one by
        // one instead of a catch-all, so a sixteenth service is a compile
        // error here and not a silently unlabelled monitor row.
        service @ (ApplicationService::IndividualAddressWrite { .. }
        | ApplicationService::IndividualAddressRead
        | ApplicationService::IndividualAddressResponse
        | ApplicationService::IndividualAddressSerialNumberRead { .. }
        | ApplicationService::IndividualAddressSerialNumberResponse { .. }
        | ApplicationService::IndividualAddressSerialNumberWrite { .. }
        | ApplicationService::FunctionPropertyCommand { .. }
        | ApplicationService::FunctionPropertyStateRead { .. }
        | ApplicationService::FunctionPropertyStateResponse { .. }
        | ApplicationService::DomainAddressWrite { .. }
        | ApplicationService::DomainAddressRead
        | ApplicationService::DomainAddressResponse { .. }
        | ApplicationService::DomainAddressSerialNumberRead { .. }
        | ApplicationService::DomainAddressSerialNumberResponse { .. }
        | ApplicationService::DomainAddressSerialNumberWrite { .. }
        | ApplicationService::MemoryRead { .. }
        | ApplicationService::MemoryResponse { .. }
        | ApplicationService::MemoryWrite { .. }
        | ApplicationService::UserMemoryRead { .. }
        | ApplicationService::UserMemoryResponse { .. }
        | ApplicationService::UserMemoryWrite { .. }
        | ApplicationService::MemoryExtendedRead { .. }
        | ApplicationService::MemoryExtendedReadResponse { .. }
        | ApplicationService::MemoryExtendedWrite { .. }
        | ApplicationService::MemoryExtendedWriteResponse { .. }
        | ApplicationService::Restart { .. }
        | ApplicationService::AuthorizeRequest { .. }
        | ApplicationService::AuthorizeResponse { .. }
        | ApplicationService::PropertyDescriptionRead { .. }
        | ApplicationService::PropertyDescriptionResponse { .. }
        | ApplicationService::PropertyValueRead { .. }
        | ApplicationService::PropertyValueResponse { .. }
        | ApplicationService::PropertyValueWrite { .. }) => match service.payload_summary() {
            Some(payload) => format!("{} {payload}", service.variant_name()),
            None => service.variant_name().to_string(),
        },
    }
}

/// Renders a `Tpci` for the monitor — only reached for `NoApplicationPdu`
/// rows today, but total over the enum so a future data-shaped caller
/// gets a sensible string too, not a compile error waiting to happen.
fn format_tpci(transport: &knx_net::Tpci) -> String {
    use knx_net::Tpci;
    match transport {
        Tpci::UnnumberedData => "UnnumberedData".to_string(),
        Tpci::NumberedData { seq } => format!("NumberedData seq={seq}"),
        Tpci::Connect => "T_Connect".to_string(),
        Tpci::Disconnect => "T_Disconnect".to_string(),
        Tpci::Ack { seq } => format!("T_ACK seq={seq}"),
        Tpci::Nak { seq } => format!("T_NAK seq={seq}"),
        Tpci::Unknown(octet) => format!("Unknown TPCI {octet:#04x}"),
    }
}

/// Renders one `GroupValueWrite`/`GroupValueResponse` payload: decoded
/// (`<DPST-m-s> <value>`) where `dpt` names exactly one type and decoding
/// succeeds, the raw payload plus a stated reason otherwise (spec E4-D8) —
/// never a silent fallback, because a monitor that goes quiet on what it
/// cannot decode hides more than it shows (RESEARCH §6.1: 38% of group
/// addresses resolve to no DPT at all).
fn format_decoded_value(v: &knx_net::GroupValue, dpt: DptAnnotation) -> String {
    let raw = format_group_value_payload(v);
    match dpt {
        DptAnnotation::NotApplicable => raw,
        DptAnnotation::None => format!("{raw} (no DPT resolved)"),
        DptAnnotation::Single(dpt_ref) => match knx_core::decode(*dpt_ref, v) {
            Ok(value) => format!("{dpt_ref} {}", value.format(*dpt_ref)),
            Err(e) => format!("{raw} ({e})"),
        },
        DptAnnotation::Conflict(dpts) => {
            let names = dpts
                .iter()
                .map(|d| d.to_string())
                .collect::<Vec<_>>()
                .join(", ");
            format!("{raw} (conflicting DPTs: {names})")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        bus_transport, format_control, format_telegram, format_version_line, load_project_bus_view,
        load_project_individual_addresses, parse_bus_monitor_args, parse_bus_route_monitor_args,
        parse_bus_route_send_args, parse_bus_write_args, parse_doc_export_args,
        DISCOVER_EMPTY_HINT,
    };
    use std::path::Path;

    /// No socket involved — this only checks the static hint text, so it
    /// runs the same in a sandbox as on a real machine (unlike `discover()`
    /// itself, which needs a multicast-capable network).
    fn monitor_frame(
        kind: knx_net::LDataMessageKind,
        control: Option<knx_net::FrameControl>,
    ) -> knx_net::LDataFrame {
        knx_net::LDataFrame {
            kind,
            source: knx_core::IndividualAddress::new(1, 1, 9).unwrap(),
            destination: knx_net::Destination::Group(knx_core::GroupAddress::from_raw(1)),
            transport: knx_net::Tpci::UnnumberedData,
            service: knx_net::ApplicationService::GroupValueRead,
            control,
        }
    }

    /// KNOWN_LIMITATIONS §147 on the CLI: the suffix names what the frame
    /// carried, "repeated" only where the R bit means that.
    #[test]
    fn control_suffix_names_priority_hop_count_and_repetition() {
        use knx_core::commissioning::group_object_table::TransmissionPriority;
        let sent = knx_net::FrameControl {
            priority: TransmissionPriority::Urgent,
            repeat: true,
            ack_request: true,
            hop_count: 3,
        };
        assert_eq!(
            format_control(&monitor_frame(
                knx_net::LDataMessageKind::Indication,
                Some(sent)
            )),
            " [priority urgent, hop count 3, repeated]"
        );
        assert_eq!(
            format_control(&monitor_frame(knx_net::LDataMessageKind::Indication, None)),
            " [priority low, hop count 6]"
        );
        assert_eq!(
            format_control(&monitor_frame(
                knx_net::LDataMessageKind::Confirmation { error: false },
                Some(sent)
            )),
            " [priority urgent, hop count 3]"
        );
        for (priority, name) in [
            (TransmissionPriority::System, "system"),
            (TransmissionPriority::Normal, "normal"),
        ] {
            let control = knx_net::FrameControl {
                priority,
                repeat: false,
                ack_request: false,
                hop_count: 7,
            };
            assert_eq!(
                format_control(&monitor_frame(
                    knx_net::LDataMessageKind::Indication,
                    Some(control)
                )),
                format!(" [priority {name}, hop count 7]")
            );
        }
    }

    /// AR14 / KNOWN_LIMITATIONS §29: the monitor line prints the
    /// destination in the project's style, with every installation's name.
    #[test]
    fn monitor_line_uses_the_project_style_and_all_names() {
        use knx_core::GroupAddressStyle;
        let frame = monitor_frame(knx_net::LDataMessageKind::Indication, None);
        let names = std::collections::HashMap::from([(1u16, "Home | Garage".to_string())]);
        for (style, shown) in [
            (GroupAddressStyle::ThreeLevel, "0/0/1"),
            (GroupAddressStyle::TwoLevel, "0/1"),
            (GroupAddressStyle::Free, "1"),
        ] {
            assert_eq!(
                format_telegram(&frame, style, &names, None),
                format!("1.1.9 -> {shown} (Home | Garage): GroupValueRead")
            );
        }
    }

    #[test]
    fn monitor_control_is_off_unless_asked_for() {
        let args = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let plain = parse_bus_monitor_args(&args(&["--gateway", "192.0.2.1:3671"])).unwrap();
        assert!(!plain.control);
        let asked =
            parse_bus_monitor_args(&args(&["--control", "--gateway", "192.0.2.1:3671"])).unwrap();
        assert!(asked.control);
        assert_eq!(asked.endpoint.to_string(), "192.0.2.1:3671");
    }

    #[test]
    fn monitor_and_write_parse_an_explicit_tunnel_transport_and_default_to_udp() {
        use knx_net::TunnelTransport;
        let args = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let transport = |endpoint: &bus_transport::BusEndpoint| match endpoint {
            bus_transport::BusEndpoint::Gateway { transport, .. } => *transport,
            bus_transport::BusEndpoint::Serial { .. } => panic!("expected a gateway"),
        };
        let gateway = ["--gateway", "192.0.2.1:3671"];
        let plain = parse_bus_monitor_args(&args(&gateway)).unwrap();
        assert_eq!(transport(&plain.endpoint), TunnelTransport::Udp);
        let tcp = parse_bus_monitor_args(&args(&[
            "--tunnel-transport",
            "tcp",
            "--control",
            gateway[0],
            gateway[1],
        ]))
        .unwrap();
        assert_eq!(transport(&tcp.endpoint), TunnelTransport::Tcp);
        assert!(tcp.control);
        let write = parse_bus_write_args(&args(&[
            gateway[0],
            gateway[1],
            "--tunnel-transport",
            "tcp",
            "--dry-run",
            "1/1/1",
            "1",
        ]))
        .unwrap();
        assert_eq!(transport(&write.endpoint), TunnelTransport::Tcp);
        assert!(write.dry_run);
        let default_write =
            parse_bus_write_args(&args(&[gateway[0], gateway[1], "1/1/1", "1"])).unwrap();
        assert_eq!(transport(&default_write.endpoint), TunnelTransport::Udp);
        // Refused before any I/O, for both commands.
        for bad in [
            vec!["--tunnel-transport", "tcp", "--tunnel-transport", "tcp"],
            vec!["--tunnel-transport", "TCP"],
            vec!["--tunnel-transport", "tls"],
            vec![
                "--tunnel-transport",
                "tcp",
                "--serial",
                "missing",
                "--source",
                "1.1.1",
            ],
            vec![
                "--tunnel-transport",
                "udp",
                "--serial",
                "missing",
                "--source",
                "1.1.1",
            ],
        ] {
            let mut monitor = gateway.to_vec();
            monitor.extend(&bad);
            let mut write = monitor.clone();
            write.extend(["1/1/1", "1"]);
            assert!(parse_bus_monitor_args(&args(&monitor)).is_err(), "{bad:?}");
            assert!(parse_bus_write_args(&args(&write)).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn discover_empty_hint_names_multicast_and_container_networking() {
        assert!(DISCOVER_EMPTY_HINT.contains("multicast"));
        assert!(DISCOVER_EMPTY_HINT.contains("container"));
        assert!(DISCOVER_EMPTY_HINT.contains("host networking"));
    }

    /// Measured 2026-09-29 (RESEARCH §20.1): the gateway answered, and the
    /// host's own stateful firewall dropped the answer, because a unicast
    /// reply from the gateway's address matches no tracked connection to
    /// the multicast group. The hint has to name that cause too.
    #[test]
    fn discover_empty_hint_names_a_firewall_dropping_the_answer() {
        assert!(DISCOVER_EMPTY_HINT.contains("firewall"));
        assert!(DISCOVER_EMPTY_HINT.contains("UDP port"));
        assert!(DISCOVER_EMPTY_HINT.contains("3671"));
    }

    #[test]
    fn version_line_carries_the_commit_as_build_metadata_when_known() {
        assert_eq!(
            format_version_line("knx", "0.1.0-alpha.1", Some("4cde085")),
            "knx 0.1.0-alpha.1+g4cde085"
        );
    }

    #[test]
    fn version_line_degrades_to_the_manifest_version_without_git() {
        assert_eq!(
            format_version_line("knx", "0.1.0-alpha.1", None),
            "knx 0.1.0-alpha.1"
        );
    }

    /// A project with two devices — one at `1.1.5`, one with no
    /// individual address at all — saved and reloaded through the real
    /// `knx-store` schema, not a hand-built `Vec`. Backs both
    /// `load_project_individual_addresses` tests below.
    fn save_fixture_project(path: &Path) {
        use knx_core::{
            string_table::Language, CommissioningState, CompletionStatus, DeviceId, DeviceInstance,
            IndividualAddress, Installation, InstallationId, Project, SourceRef, Topology,
        };
        let mut project = Project::new(Language("en".into()));
        project.installations.push(Installation {
            id: InstallationId(0),
            name: "I".into(),
            default_line: None,
            multicast_address: None,
            completion: CompletionStatus::FinishedDesign,
            topology: Topology {
                areas: vec![],
                lines: vec![],
                unassigned: vec![DeviceId(1), DeviceId(2)],
            },
            buildings: vec![],
            group_ranges: vec![],
            group_addresses: vec![],
            parameters: vec![],
        });
        project.devices.insert(DeviceInstance {
            id: DeviceId(1),
            source: SourceRef {
                path: "d1".into(),
                ets_id: "d1".into(),
            },
            name: "Addressed Device".into(),
            description: None,
            address: Some(IndividualAddress::new(1, 1, 5).unwrap()),
            product_ref: "P".into(),
            program_ref: "H".into(),
            commissioning: CommissioningState::default(),
            visibility_calculated: true,
            com_objects: vec![],
            binary_data: vec![],
        });
        project.devices.insert(DeviceInstance {
            id: DeviceId(2),
            source: SourceRef {
                path: "d2".into(),
                ets_id: "d2".into(),
            },
            name: "Unaddressed Device".into(),
            description: None,
            address: None,
            product_ref: "P".into(),
            program_ref: "H".into(),
            commissioning: CommissioningState::default(),
            visibility_calculated: true,
            com_objects: vec![],
            binary_data: vec![],
        });
        let conn = knx_store::open_and_migrate(path).expect("open/migrate fixture store");
        knx_store::save_project(&conn, &project).expect("save fixture project");
    }

    #[test]
    fn load_project_individual_addresses_round_trips_through_a_saved_project() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("fixture.knxdb");
        save_fixture_project(&path);

        let addresses = load_project_individual_addresses(&path).unwrap();
        assert_eq!(
            addresses,
            vec![knx_core::IndividualAddress::new(1, 1, 5).unwrap()]
        );
    }

    /// KL-157: the `--project` readers of the bus commands (monitor, write,
    /// route-monitor, scan comparison) read an older store through an
    /// in-memory upgrade. The file, its working history and its retained
    /// opaque entries stay byte-identical and no sidecar is left behind.
    #[test]
    fn bus_project_readers_leave_an_older_store_untouched() {
        let fixture: &[u8] = include_bytes!(
            "../../../crates/knx-store/tests/fixtures/native13-before-notes-working.sqlite"
        );
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("older.knxdb");
        std::fs::write(&path, fixture).unwrap();

        load_project_bus_view(&path).expect("bus view of an older store");
        load_project_individual_addresses(&path).expect("addresses of an older store");

        assert_eq!(std::fs::read(&path).unwrap(), fixture);
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    /// KL-157 guard: `ga-import` is the one CLI command that writes a native
    /// store back, so it alone may open one for writing (and thereby upgrade
    /// an older file). Every reader goes through `open_native_for_reading`.
    #[test]
    fn only_ga_import_opens_a_native_store_for_writing() {
        let source = include_str!("main.rs");
        let writable_open = concat!("open_existing", "_and_migrate(");
        assert_eq!(source.matches(writable_open).count(), 1);
        let ga_import = &source[source.find("fn run_ga_import(").unwrap()..];
        let ga_import = &ga_import[..ga_import.find("\nfn ").unwrap()];
        assert!(ga_import.contains(writable_open));
    }

    #[test]
    fn load_project_individual_addresses_refuses_a_path_that_does_not_exist() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("does-not-exist.knxdb");

        let err = load_project_individual_addresses(&path).unwrap_err();
        assert!(err.contains("does not exist"));
        assert!(
            !path.exists(),
            "must refuse before open_and_migrate can create an empty database"
        );
    }

    /// E6: omitting `--multicast-group` from `route-monitor` must parse to
    /// `None` — the caller's cue to keep joining the standard group, today's
    /// behaviour byte for byte.
    #[test]
    fn route_monitor_args_without_multicast_group_parses_to_none() {
        let args = ["--source-address".to_string(), "1.1.1".to_string()];
        let parsed = parse_bus_route_monitor_args(&args).unwrap();
        assert_eq!(parsed.multicast_group, None);
    }

    #[test]
    fn route_monitor_args_parses_a_given_multicast_group() {
        let args = [
            "--source-address".to_string(),
            "1.1.1".to_string(),
            "--multicast-group".to_string(),
            "239.0.2.1".to_string(),
        ];
        let parsed = parse_bus_route_monitor_args(&args).unwrap();
        assert_eq!(parsed.multicast_group, Some("239.0.2.1".to_string()));
    }

    fn strings(args: &[&str]) -> Vec<String> {
        args.iter().map(|a| a.to_string()).collect()
    }

    #[test]
    fn doc_export_args_default_to_english_and_map_each_spelling() {
        use knx_report::ReportLanguage::{English, German};
        let parsed = parse_doc_export_args(&strings(&["s", "o"])).unwrap();
        assert_eq!(parsed.language, English);
        for (value, expected) in [
            ("en", English),
            ("en-US", English),
            ("de", German),
            ("de-DE", German),
        ] {
            let parsed = parse_doc_export_args(&strings(&["--language", value, "s", "o"])).unwrap();
            assert_eq!((parsed.store.as_str(), parsed.output.as_str()), ("s", "o"));
            assert_eq!(parsed.language, expected, "{value}");
            let parsed = parse_doc_export_args(&strings(&["s", "o", "--language", value])).unwrap();
            assert_eq!(parsed.language, expected, "{value}");
        }
    }

    #[test]
    fn doc_export_args_refuse_unsupported_missing_and_duplicate_language() {
        for bad in ["fr", "DE", "en-us", "de_DE", ""] {
            let error = parse_doc_export_args(&strings(&["s", "o", "--language", bad])).err();
            assert_eq!(error, Some(format!("unsupported report language: {bad}")));
        }
        for args in [
            &["s", "o", "--language"][..],
            &["--language", "--language", "de", "s", "o"][..],
        ] {
            let error = parse_doc_export_args(&strings(args)).err();
            assert_eq!(error, Some("--language needs a value".to_string()));
        }
        let error = parse_doc_export_args(&strings(&[
            "--language",
            "en",
            "s",
            "o",
            "--language",
            "de",
        ]));
        assert_eq!(
            error.err(),
            Some("--language given more than once".to_string())
        );
    }

    /// Same cue, same default, for `route-send`.
    #[test]
    fn route_send_args_without_multicast_group_parses_to_none() {
        let args = [
            "--source-address".to_string(),
            "1.1.1".to_string(),
            "1/2/3".to_string(),
            "1".to_string(),
        ];
        let parsed = parse_bus_route_send_args(&args).unwrap();
        assert_eq!(parsed.multicast_group, None);
    }

    #[test]
    fn route_send_args_parses_a_given_multicast_group() {
        let args = [
            "--source-address".to_string(),
            "1.1.1".to_string(),
            "--multicast-group".to_string(),
            "239.0.2.1".to_string(),
            "1/2/3".to_string(),
            "1".to_string(),
        ];
        let parsed = parse_bus_route_send_args(&args).unwrap();
        assert_eq!(parsed.multicast_group, Some("239.0.2.1".to_string()));
        assert_eq!(parsed.group_address, "1/2/3");
        assert_eq!(parsed.value, "1");
    }
}

/// Source-contract proof, not CLI end-to-end: the three commands that persist
/// between tunnel frames must take their runtime from `tunnel_runtime()`.
#[cfg(test)]
mod tunnel_runtime_callsites {
    const SOURCE: &str = include_str!("main.rs");

    /// The text of `fn <name>(` up to the next top-level `fn`.
    fn body(name: &str) -> &'static str {
        let head = format!("\nfn {name}(");
        let start = SOURCE
            .find(&head)
            .unwrap_or_else(|| panic!("{name} not found"));
        let rest = &SOURCE[start + 1..];
        let end = rest.find("\nfn ").unwrap_or(rest.len());
        &rest[..end]
    }

    #[test]
    fn durable_tunnel_commands_use_the_tunnel_runtime() {
        for name in [
            "run_device_download",
            "run_device_restore",
            "run_device_service_control",
        ] {
            let text = body(name);
            assert_eq!(
                text.matches("tunnel_runtime::tunnel_runtime()").count(),
                1,
                "{name} must build its runtime with tunnel_runtime()"
            );
            assert!(
                !text.contains("new_current_thread"),
                "{name} must not fall back to a current-thread runtime"
            );
        }
    }
}
