← Previous: [Settings, themes and languages](09-settings-and-appearance.md) · [Manual index](../README.md)

# The command line

**Goal:** import, inspect, compare and report from a terminal using explicit commands.
**Prerequisites:** the `knx` binary from a source build; practice files and an output
directory you control. Bus commands additionally need authorised hardware access.
**Expected result:** a file or report plus a meaningful exit code.
**Watch out:** inspect paths before running commands; a bus write is not a dry run,
and an import that returns a project can still report errors through its exit code.

KNXBench ships a headless binary called `knx`. It is not a cut-down version of the
application — it runs the same domain code — and it exists partly so that importing,
exporting and comparing projects can happen in a script or a CI job with no display
attached.

Run it with no arguments and it prints its own usage. Run `knx --version` (or `-V`) and
it prints its version, for example:

```text
knx 0.1.0-alpha.4+g6a9204a4
```

If you built from source, the binary is at `target/debug/knx` or `target/release/knx`;
`cargo run -p knx-cli --` works too. See
[Building from source](../development/02-building-from-source.md).

## Before you go near the bus commands

Six subcommands live under `knx bus`, and **every one of them puts traffic on a real
KNX installation**. They are listed together near the end of this chapter, under a
heading that says so. `knx device download` writes to a device; it has its own section
at the very end. Everything before those headings touches files only.

## Exit codes

| Code | Meaning |
| --- | --- |
| `0` | Success. For `import` and `ga-import`, warnings still count as success |
| `1` | Failure: bad arguments, an I/O problem, a transport problem, or no usable data |
| `2` | `import` and `ga-import`: a project was produced, but the report contains errors |

Exit code `2` is the interesting one. For `import` and `ga-import` it means KNXBench got
a project out of your file but had to record things it could not use — a dangling
reference, a duplicate id. In CI that is the difference between "no project" and "a
project with known holes in it", and neither should be mistaken for a clean run. Two
commands use their own codes and say so in `knx --help`: `knx diff --exit-code` (0
equal, 1 different, 2 failure) and `knx device compare` (0 the device holds the plan, 2
it differs, 1 not compared). No `bus` command returns `2`.

## Working with projects

<a id="monitor-export"></a>
### `knx monitor-export` — offline monitoring snapshot (source builds since 21 October 2026)

```bash
knx monitor-export house.knxdb house-monitoring.zip --no-product-db
knx monitor-export house.knxdb house-monitoring-de.zip --installation 0 --language de --product-db products.sqlite
```

Creates a **new** ZIP containing plain `project.json`, its hash-bound
`export-report.json` and `README.txt`. Existing destinations, including symbolic
links, are refused rather than overwritten. This command reads recoverable native
working state consistently; it does not see edits held only in another running
process. Native/project and catalogue readers do not migrate the user's files.

**File-reader boundary:** both inputs must be quiescent standalone SQLite files
in rollback-journal layout, without `-wal`, `-shm` or `-journal` entries. WAL mode
is refused even after a checkpoint removes the sidecars. Dangling catalogue links
are errors, not an absent optional catalogue. Do not delete sidecars to bypass a
refusal: close the owning application normally or use a safely consolidated copy.
The exporter never recovers, checkpoints or changes journal mode for you. It does
not coordinate with a concurrent external writer. For an already-open project,
use the UI export, which reads the current live snapshot instead of reopening the
native file. [Technical scope](../../research/2026-10-20-monitor-export-input-layout.md).

The single installation is selected automatically; with several installations,
`--installation` is required. `--language` selects text resolution language, not
address notation; the project's GA style is retained. `--no-product-db` and
`--product-db` are mutually exclusive. Missing product metadata is disclosed,
never a reason to invent a manufacturer or default object flag.

The output is deliberately `monitoring-sparse-v1`, not a complete external schema,
ETS project or native backup. Unknown security/flag fields and unaddressed-device
omissions appear in the report. Success prints exact entity counts and issue rows;
issues do not mean the original project was changed. Exit `1` means refusal or an
I/O failure. A directory-sync failure **after** publication is explicitly reported
as a complete ZIP published with unconfirmed durability, not as no file written.

No bus, network, manufacturer reinstall or receiver service is involved. Treat
names, room labels and addresses as private. See the
[monitoring workflow and exclusions](08-reports-and-diff.md#monitoring-export).
Available in source builds containing `4eee65d8` or newer, with
[internal acceptance complete](../../history/implementation/JOURNAL_2026-10_to_2026-11.md#monitoring-snapshot-export--source-delivery).
A new tagged release and receiving-tool compatibility are not implied.

### `knx import` — read an ETS project

```bash
knx import house.knxproj --store house.knxdb --report-json import-report.json
```

Reads a `.knxproj` ETS project archive and writes KNXBench's own `.knxdb` SQLite
project file.

| Flag | Effect |
| --- | --- |
| `--store <path.knxdb>` | Where to write the project file. An existing file is refused and left untouched. The file is written only after the import succeeded; a failed import leaves no file behind |
| `--replace` | With `--store`: overwrite the project in an existing file |
| `--report-json <path.json>` | Write the full import report as JSON |
| `--product-db <path>` | Use this product database instead of the default one |
| `--no-product-db` | Do not touch a product database at all |
| `--password-stdin` | Read the project password from the first line of standard input (ETS4/ETS5 password-protected projects) |

A password-protected project needs `--password-stdin`, for example
`knx import house.knxproj --store house.knxdb --password-stdin < pw.txt`, or
type it after starting the command. There is deliberately no `--password
<value>` flag: anything on a command line is visible to other programs on the
same machine. Only ETS4/ETS5 (ZipCrypto) protection can be opened; an ETS6
(AES) protected project is refused by name. The import report then notes that
the project's password protection is not kept.

It prints a summary:

```text
imported house.knxproj
  38 devices
  212 group addresses
  641 communication objects
  3 unsupported feature(s), 12 opaque entries stored
  0 error(s), 1 unknown construct(s) — see the report for detail
  2 warning(s) — see the report for detail
```

"Opaque entries stored" is KNXBench keeping data it does not yet understand rather
than dropping it. The counts of unsupported features, unknown constructs, errors and
warnings are the ones worth reading; `--report-json` gives you the detail behind them.

### `knx export` — removed on 2026-09-20

There was a `knx export <store.knxdb> <out.knxproj>` subcommand. It is gone, along with
the `.knxproj` writer behind it — see
[ADR-0028](../../adr/0028-no-knxproj-export.md). A script that calls it now fails with
an unknown-subcommand error rather than quietly producing nothing, which is the better
of the two ways to find out. `knx ga-export` and `knx doc-export` below are unaffected;
neither writes an ETS format.

### `knx ga-export` — group addresses to CSV

```bash
knx ga-export house.knxdb group-addresses.csv
```

Prints the output path, a warning count, and each warning on its own line:

```text
exported group addresses to group-addresses.csv
  0 warning(s)
```

### `knx ga-import` — group addresses from CSV

```bash
knx ga-import house.knxdb group-addresses.csv --dry-run
```

Reads KNXBench's group-address CSV back into a project, or imports one of the
eight fixed [name/address column profiles](../../contracts/group-address-csv-profiles.md).
Those profiles are address-only: range rows and `Security=Auto` are explicitly
reported as not imported; other security values reject the whole file. Descriptions
are applied, and a datapoint type becomes the declared type of an address the import
creates; for an existing address it must match the project.
The profiles' header rows match ETS6 6.4.1's group-address CSV exports, with `,`, `;`
or tab as separator. The file is read as UTF-8 unless you pass
`--encoding windows-1252`; nothing is guessed. ETS6 wrote its export in Windows-1252
on the observed system:

```bash
knx ga-import house.knxdb ets-export.csv --encoding windows-1252 --dry-run
```

A blank `Description` cell leaves an existing description unchanged. Add
`--clear-blank-descriptions` to remove descriptions instead: the run then prints a
confirmation token and the descriptions it would remove, and writes only when you
repeat it with `--confirm <token>` and the same options. A file without a
`Description` column is refused with this flag.

`--dry-run` parses, plans and reports without writing anything.

The output always ends with a line saying whether the project file was written, which
is the one line worth checking in a script:

```text
imported group-addresses.csv
  212 row(s) read, 4 created, 9 updated, 0 readdressed, 0 deleted, 199 unchanged
store written: yes
```

That last line is one of `store written: yes`, `no (rejected)`, `no (dry run)`,
`no (error)`, `no (nothing to do)`, `no (destructive confirmation required)` or
`no (stale confirmation)`. Ignored columns and per-row problems are printed above it.

An explicit CSV `readdress` or `delete` never writes on its first invocation. The
preview lists every operation and affected communication-object id/direction and prints a token:

```text
confirmation token: <opaque token>
store written: no (destructive confirmation required)
```

Review the plan, then repeat the exact command with `--confirm <opaque token>`. The token
binds the CSV bytes, the chosen `--encoding` and the loaded project content; changing any
of them invalidates it, so you must preview again. KNXBench performs the comparison and save under the same SQLite
write lock, so another writer cannot slip between them. This protects scripted use from
approving yesterday's plan against today's project — the spreadsheet equivalent of
checking the label before flipping the breaker.

### `knx doc-export` — the HTML document

```bash
knx doc-export house.knxdb house-documentation.html
knx doc-export house.knxdb haus-dokumentation.html --language de
```

Writes the self-contained HTML project documentation described in
[Documentation export and project comparison](08-reports-and-diff.md), then prints the
path, a warning count and each warning.

Since Alpha 18, `--language` takes `en`, `en-US`, `de` or `de-DE`, the same spellings as the web
export, and may stand anywhere among the arguments. Without it the report is English.
It picks the built-in report wording, the HTML `lang` attribute and the language asked of
the product database. It does not translate your project, and nothing is guessed from the
environment. Any other value, a missing value or a repeated `--language` prints the usage
and exits 1 before the store is opened, leaving an existing output file untouched.

### `knx diff` — compare two projects

```bash
knx diff house-before.knxdb house-after.knxdb
```

Compares two projects — `.knxdb` or `.knxproj`, in any mix — and prints a tree of
differences using `+` for added, `-` for removed, `~` for changed and `?` for ambiguous.
When nothing differs it prints `no differences found`. With `--exit-code` it exits `1`
when the projects differ (ambiguity included) and `2` when an argument, input, import or
store fails, so a script can tell the two apart. The result format is described in
[Documentation export and project comparison](08-reports-and-diff.md).

<a id="device-configuration-modules-and-stored-exports"></a>

### `knx devconf` — device configuration modules and stored exports (since Alpha 23)

```bash
knx devconf check <module.devconf.json> [--json]
knx devconf validate <module.devconf.json> <document.json> [--json]
knx devconf export <module.devconf.json> <document.json> --export <id> --output <file>
knx devconf export-stored <project.knxdb> --device <id> --module <module.devconf.json> --export <id> --output <file>
```

A module package is a data file that describes a device's own configuration document.
`check`, `validate` and `export` work on files only. `export-stored` reads one saved
project **read-only** and writes the configuration document stored for the device, as the
module's export, to `--output`:

- The stored profile's module id, version and checksum must match the module you name; there
  is no fallback to another version, and a mismatch writes nothing.
- The project is never migrated or written. An older project is upgraded only in a memory
  copy; SQLite may still maintain its usual companion files while the project is read.
- An output that is the project, the module or a database side file of the project is refused
  before anything is read.
- Exit codes: `0` success; `1` invalid document, module mismatch or refused export; `2`
  unusable input (for example an unknown device, a device without a stored profile, an
  unknown export or an unsafe output path).
- No bus, device or download is involved. Behaviour against a project being written at the
  same moment, or a path swapped mid-run, is untested.

[Contract](../../contracts/device-configuration-modules.md#cli) ·
[Configuration tab](05-devices-and-products.md#device-configuration-since-alpha-23).

## Working with product databases

These subcommands manage the shared product database — manufacturer data, products
and application programs. All of them accept `--product-db <path>` to point at a
specific database instead of the default one. The four most used are described below;
`identity`, `family`, `order-number` and `coverage` are listed in `knx --help` with one
paragraph each (`coverage` reports, per application program, whether a download is
verified on hardware, untested or unsupported — offline, without any connection). See
[Products and product databases](../knx-basics/05-products-and-product-databases.md).

### `knx products list`

```bash
knx products list --manufacturer M-0083
```

Prints each manufacturer, then each of its application programs indented below:

```text
M-0083  Example Manufacturer
  M-0083_A-1234-1-0000  Switch actuator 8x  application 1234 v1.0  mask 07B0
```

Without `--manufacturer` it lists everything, which on a full database is a long
scroll.

### `knx products ingest`

```bash
knx products ingest catalogue.knxprod
```

Adds product data to the database. It accepts a `.knxproj` project (ingesting the
manufacturer data embedded in it), a `.knxprod` product package, or *(since Alpha 14)*
a manufacturer's ZIP download that holds one or more `.knxprod` packages:

```bash
knx products ingest Vendor_Download.zip
```

A ZIP like that installs every package inside it together, each exactly as it is in
the ZIP, or none of them if one is refused (the message names the package). Manuals
and other files in the ZIP are listed as `not installed: <path> (<size> bytes, sha256
…)` and are not stored; keep the download.

For a `.knxprod` package it prints one line covering the scheme, member count, unknown
constructs, conflicts, captured translations and dropped duplicate datapoint types.

In source builds after Alpha 14 the default bounds admit every product package measured
so far, complete manufacturer bundles included: the package file and each file inside it
may hold up to 1,000,000,000 bytes (the most the product database can store as one value),
and the whole package may expand to 4 GiB
([ADR-0142](../../adr/0142-file-size-limits-follow-the-storage-ceiling.md)). For a package
that expands even further, `--allow-large-package` raises the total to 16 GiB. In Alpha 14
and earlier, one file inside the package may hold at most 64 MiB and the package may
expand to at most 256 MiB; there the option raises these bounds to 256 MiB and 4 GiB, and
the package file itself must stay at or below 256 MiB:

```bash
knx products ingest Siemens_HVAC_All_PDB.knxprod --allow-large-package
```

The option also works for a manufacturer ZIP whose package inside is that large; the
packages inside one ZIP share one budget (4 GiB, or 16 GiB with the option).

Expect the largest bundles to take minutes, about a gigabyte of memory and several
gigabytes of database space (a 1.7 GiB package: about two minutes, 0.7 GiB of memory,
4.5 GB of database). The option exists only on the command line; the catalog browser
keeps the default bounds. For
a `.knxproj` it prints:

```text
4 manufacturer file(s) ingested, 1 already known
```

> **Note**
>
> The usage text also lists `file.vd2`. A `.vd2` file is recognized and then refused —
> legacy `.vd2` product data is not supported, and the installer says so rather than
> half-importing it. See [Known issues](../known-issues.md).

### `knx products inspect-distribution` — read a manufacturer distribution without installing it

Some manufacturers, such as OpenKNX, publish product XML or a release ZIP
instead of a signed `.knxprod`. Such a file cannot be installed, but since Alpha 19
you can see what it declares:

```bash
knx products inspect-distribution RaumController-Release-5.5.1.zip > report.json
```

The command takes exactly one file and an optional `--output-format json|html`
(before or after the file; JSON is the default). It prints one report on
stdout and changes nothing: no product database, no files, no scripts run. The
report lists sections, catalogue items, hardware, applications, the raw
fallback value of every parameter reference, declared scripts, calculations,
validations, button handlers and Assign (listed, never run), number values
and Union members that are not plainly inside their declared bounds (outside,
missing, empty, invalid, unbounded, unresolved type or too long to check; a
Union member also when its width is explicitly zero), every Union summary, and
counts of all checked values per application, kind and outcome (listed as
candidates, never corrected), unknown elements and attributes, and an
exact source reference for each row. It always says `"complete": false`
and lists what was not checked. A source that cannot be inspected gives a JSON
error with a `reason` on stderr; a wrong invocation prints the usage text. Both
exit non-zero. `--output-format html` writes an offline view of the same report
to stdout: bounded rows of escaped text and derived PNG previews only, no
scripts, links or downloads. See the [contract](../../contracts/distribution-inspection.md).

### `knx products update` — check a newer product file before installing it

Got a newer `.knxprod` from a manufacturer's download page? Preview first:

```bash
knx products update Dimmer_V17.knxprod
```

The JSON lists each application program in the file as `new`, `newVersion`
(with the versions you already have) or `alreadyInstalled`. Nothing is
written. To install, repeat the command with `--confirm <token>` using the
`token` from the preview. KNXBench first saves a backup of your product
database next to it and prints the matching `knx products restore` command.
If anything changed in between, the token no longer fits and you preview
again. Your projects keep using the exact program versions they were built
with; a new version is added beside the old one. The web runs the same check for
every `.knxprod` you install (in Alpha 10 and 11 as **Update with preview…**)
([Devices and products](05-devices-and-products.md#updating-with-a-preview-since-alpha-10)).

### `knx products restore` — go back to a backup

```bash
knx products restore ~/.local/share/knx/products.sqlite.backup-1760263200-1a2b3c4d5e6f.sqlite
```

Only a valid KNXBench product database is accepted.

### `knx products inspect-legacy`

```bash
knx products inspect-legacy EIBMARKT.VD3 --password-stdin
```

Reads a legacy EX-IM product database (`.vd3`, `.vd4`, `.vd5`) or project
export (`.pr5`) and shows what is inside: the container, the table list and
every product with its order number, application program and mask version.
Content-based inspection also reads the observed `.vd1` EX-IM form; source
builds after Alpha 15 name `.vd1` in the CLI usage. This is **inspection only**,
not a claim of VD1 import support. **It imports nothing** and creates no file;
`knx products import-legacy` below imports the named `.vd3`–`.vd5` forms.

These files are usually password-protected. Type the password on standard
input with `--password-stdin`, or name a file whose first line holds it with
`--password-file <path>`. A password given on the command line is refused,
because other users of the machine could read it from the process list.
KNXBench ships no password for these files and never guesses one.

### `knx products import-legacy`

```bash
knx products import-legacy EIBMARKT.VD3 --password-stdin --remember
```

Imports every application program of a `.vd3`, `.vd4` or `.vd5` for offline
use and prints what it published. The password options are the same as for
`inspect-legacy`. Without one, the remembered password is tried.
`--remember` keeps the given password, but only after it opened the file.

### `knx products legacy-password`

```bash
knx products legacy-password set --password-stdin
knx products legacy-password status
knx products legacy-password forget
```

Manages the one remembered legacy password,
`$XDG_CONFIG_HOME/knx/legacy-vd-password` (usually
`~/.config/knx/legacy-vd-password`), a plain file with mode 0600. The
password is never printed. A file that others may read is refused. The web
app's server uses the same file.

### `knx products show`

```bash
knx products show M-0083_A-1234-1-0000
```

Prints one program's identity and its size:

```text
M-0083_A-1234-1-0000  Switch actuator 8x
  manufacturer M-0083  application 1234 v1.0  mask 07B0
  24 communication object(s), 118 parameter(s)
```

### `knx products verify`

```bash
knx products verify
```

Re-hashes every ingested source file and reports any whose content no longer matches
what was recorded. It prints one line per mismatch, then a count:

```text
0 mismatch(es)
```

A mismatch exits with `1`, so this works as an integrity check in a scheduled job.

## Talking to a bus

> **Warning**
>
> Every command in this section sends KNX traffic to the installation your interface is
> connected to. `knx bus write` and `knx bus route-send` operate real equipment: lights,
> blinds, valves, heating. `knx bus scan` sends management frames to every address in
> the range you give it. Know what is connected, and who is in the building, before you
> run any of them.
>
> The addresses in the examples below are placeholders. `192.0.2.1` is a documentation
> address from a reserved range and belongs to no real network; `1/2/3` and `1.1.0` are
> generic. Substitute your own knowingly — never by copy and paste.

None of the `knx bus` commands writes anything into a device. Writing to a device is
reserved for the `knx device` commands below, each with its own confirmation:
`knx device download` writes a project device's configuration (verified on five device
programs so far), and address programming is currently refused before any connection. See the
boundary section in [Bus monitor and KNXnet/IP](07-bus-and-interfaces.md) for the full
statement and the guard rails behind it.

### `knx bus discover` — find interfaces

```bash
knx bus discover
```

Sends a multicast search and prints every KNXnet/IP interface that answers:

```text
15.15.0  KNX IP Interface  192.0.2.1:3671  [tunnelling]
```

An empty result prints `no gateways responded` and a hint to standard error, because
the usual cause is a network that does not carry your multicast — running inside a
container on Docker's default bridge, for instance. It still exits `0`: "nobody
answered" is an answer.

Discovery reads only. It changes nothing.

### `knx bus monitor` — watch telegrams over tunneling

```bash
knx bus monitor --gateway 192.0.2.1:3671 --project house.knxdb
```

Opens a tunneling connection and prints every telegram until you press Ctrl-C. It first
reports the connection and the individual address the interface assigned it, on
standard error:

```text
connected to 192.0.2.1:3671, assigned individual address 15.15.250. Ctrl-C to stop.
```

Then one line per telegram, source first:

```text
1.1.4 -> 1/2/3 (Kitchen ceiling light): GroupValueWrite 1
```

With `--project`, each destination is printed in the project's group-address style
(three-level, two-level or free), annotated with its name from the project, and the
value is decoded against that address's resolved datapoint type. If several
installations name the same address differently, all names are shown, separated by
` | `. Without `--project`, addresses are three-level and payloads raw. Dropped
telegrams are reported rather than hidden.

`--control` appends the priority and hop count each telegram travelled with, and marks
a telegram the medium repeated:

```text
1.1.4 -> 1/2/3 (Kitchen ceiling light): GroupValueWrite 1 [priority normal, hop count 6]
```

Without `--control` the line is exactly as above. The web monitor's JSON carries the
same fields as `control` (`priority`, `repeated`, `hopCount`); the table does not show
them yet.

Monitoring reads only.

### `knx bus write` — send a group value over tunneling

**This operates real equipment.** Try `--dry-run` first; it encodes the value and
prints exactly what would be sent, without opening any connection:

```bash
knx bus write --gateway 192.0.2.1:3671 --dpt DPST-1-1 --dry-run 1/2/3 1
```

```text
1/2/3 DPST-1-1 1 -> 0x01 (6-bit)
```

| Flag | Effect |
| --- | --- |
| `--gateway <host:port>` | The KNXnet/IP interface to connect to |
| `--project <path.knxdb>` | Resolve the DPT from the address's linked communication objects |
| `--dpt <DPST-m-s>` | Encode the value as this datapoint type explicitly |
| `--dry-run` | Encode and print; open no connection, send nothing |

With neither `--project` nor `--dpt`, the value falls back to raw `0`, `1` or hex.
With `--project`, type the group address in that project's style (for example `2049`
in a free-style project); without it, three-level. Everything — project, address,
datapoint type, value — is parsed and validated before a socket is opened, so a typo
fails without touching the network.

Without `--dry-run` the default UDP command connects, sends a group-value write,
disconnects and prints `wrote to 1/2/3`. Its tunnelling ACK is not physical device
confirmation; a transport failure is reported rather than assumed away.

<a id="optional-tcp-source-candidate-8-november-2026"></a>

### Optional TCP (since Alpha 20)

For `bus monitor` and `bus write`, `--tunnel-transport tcp` explicitly selects
plain TCP; `udp` is the default. It never falls back to UDP after a refusal.
The flag is invalid with `--serial` and is not a transport selector for device
programming, server/Web scans, discovery or routing. A separate 10 November
source successor adds the same explicit flag to CLI `bus scan` (below), accepted
on main `ac9b23814`; it is not part of the released Alpha 20 slice.
[Acceptance and limits](../../status/2026-11-10-cli-tcp-scans.md).

```bash
knx bus monitor --gateway 192.0.2.1:3671 --tunnel-transport tcp
knx bus write --gateway 192.0.2.1:3671 --tunnel-transport tcp --dpt DPST-1-1 --dry-run 1/2/3 1
```

The monitor identifies actual TCP and reports skipped-frame counts separately
from buffered telegram drops. A real TCP write reports that the socket accepted
the frame, **not that a KNX device received or executed it**. TCP has no
TUNNELLING_ACK; it does retain connection heartbeat monitoring. No automatic
reconnect or replay is performed. Plain TCP is not KNX IP Secure.

The [bounded contract](../../contracts/tcp-tunnelling.md) passed independent review
and the selected software package gate ([record](../../status/2026-11-08-optional-tcp-tunnelling.md)).
It ships in Alpha 20; real-gateway interoperability is not claimed.
The examples remain subject to the installation-access warning above.


### USB/serial TP-UART (Linux)

The same `monitor` and `write` commands accept `--serial <serial-device>` instead
of `--gateway`. This path is for a **Busware TUL with transparent USB-serial
firmware**, not its MCP/console firmware, KNX USB/HID or an arbitrary USB-to-UART
cable. It uses raw 19,200 baud, 8E1 and standard TP1 frames. Extended or corrupt
frames terminate the connection explicitly; physical adapter compatibility is not
yet verified. The bridge must preserve the NCN5130 9-bit UART/error contract
(eight data bits plus even parity); selecting 8E1 on USB alone does not prove
that, and NCN5130 8-bit/SPI mode is not admitted.
[Protocol evidence and limits](../../status/2026-11-04-usb-tpuart.md).

Choose the device path explicitly, preferably a stable `/dev/serial/by-id/` path,
and choose a local individual address that no other bus participant uses.
`--source` is mandatory for serial; it is a local interface identity, not a device
to program. Serial and gateway flags are mutually exclusive. The monitor uses
passive bus-monitor mode and does not set this address or send bus ACKs:

```bash
knx bus monitor --serial <serial-device> --source 1.1.250 --control
```

`--project` retains the same group names, address style and DPT decoding. Ctrl-C
attempts a bounded transceiver reset before closing the port. Opening or closing
a tty can affect driver modem lines even though KNXBench does not explicitly
switch DTR/RTS. Ensure no other program owns the port; serial group membership
and permissions are administered on the host, not bypassed by the application.

For a group write, first encode without opening any port:

```bash
knx bus write --serial <serial-device> --source 1.1.250 --dpt DPST-1-1 --dry-run 1/2/3 1
```

**Removing `--dry-run` operates real equipment.** Active mode sets the local
interface address and enables hardware auto-ACK for that individual address
**and all group telegrams**. The command awaits positive link confirmation;
that does not prove application execution. Negative/uncertain delivery closes
the link and is not automatically retried. A reset failure during cleanup leaves
the adapter's acknowledgement state unverified. The command exits nonzero even
when delivery was confirmed; do not automatically resend the value or treat it
as a clean close.

Only Linux CLI monitor/write and the infrastructure library select this transport.
The server, browser monitor, status-bar selector and device-management CLI routes
remain IP-only. Software tests use synthetic streams and created PTYs, not an
adapter or installation. USB enumeration and firmware console output are not
physical receive/transmit acceptance.

### `knx bus route-monitor` — watch telegrams over routing

```bash
knx bus route-monitor --source-address 1.1.250 --project house.knxdb
```

Joins the KNX routing multicast group and prints telegrams in the same format as
`knx bus monitor`, including the project's address style and names. On Linux it
receives only the group it joined, not other groups joined elsewhere on the same
machine. `--source-address` is the individual address this machine uses on
the bus; pick one that no device owns. `--multicast-group <addr>` joins a different
IPv4 multicast address; omitted, it joins the standard `224.0.23.12`. The port is fixed
at `3671` either way.

Routing monitoring reads only.

### `knx bus route-send` — send a group value over routing

**This operates real equipment, and nothing confirms it.**

```bash
knx bus route-send --source-address 1.1.250 1/2/3 1
```

Sends one group-value write to the routing multicast group and prints `sent to 1/2/3`.
Note the wording: *sent*, not *wrote*. Routing is unconfirmed — the command can only
tell you the packet left this machine, not that any device received or acted on it. It
takes the same `--multicast-group` flag as `route-monitor`, and the value is raw `0`,
`1` or hex. There is no `--dry-run` here.

### `knx bus scan` — find which addresses are occupied

**This sends management frames.** A line scan probes every candidate address in
the range you give it; `--device` probes exactly one.

```bash
knx bus scan --gateway 192.0.2.1:3671 --line 1.1 --dry-run
knx bus scan --gateway 192.0.2.1:3671 --device 1.1.5 --dry-run
```

Probes each candidate address and reports what answered. Start with `--dry-run`,
which prints the candidate count, the first and last candidate and the excluded
list, then exits without opening a connection, also with `--tunnel-transport tcp`.
Transport selection works with both selectors and does not enable `--serial`.
Invalid, duplicate or missing transport values refuse before I/O. A real scan
names the actual transport on stderr; a TCP socket accepting a probe is not
proof that a device answered. Only the existing descriptor/confirmation rules
determine occupancy; timeout, exclusions and project comparison are unchanged.

| Flag | Effect |
| --- | --- |
| `--gateway <host:port>` | The unicast IPv4 interface and nonzero port to connect through |
| `--tunnel-transport <udp|tcp>` | UDP by default; explicit TCP never falls back to UDP (10 November source successor, software-accepted on main `ac9b23814`) |
| `--line <area.line>` | Which line to scan. Give either this or `--device`, never both |
| `--device <area.line.device>` | Probe exactly this one device. Device `0` is refused — it is the line coupler's own address |
| `--range <first>-<last>` | Two full addresses on the `--line` given; the first may not be device `0` |
| `--exclude <addr>[,<addr>...]` | Never probe these. May be given repeatedly; every occurrence accumulates |
| `--timeout-ms <n>` | How long to wait for an answer per address |
| `--pause-ms <n>` | How long to wait between probes |
| `--project <path.knxdb>` | Print a comparison against the project |
| `--dry-run` | Print the plan and exit |

Each address probed prints as it resolves:

```text
1.1.4  occupied (mask 0x07b0)  84ms
1.1.5  vacant  6012ms
```

The outcome labels are `occupied`, `occupied-silent`, `busy`, `vacant`,
`indeterminate` and `self` — and they are deliberately not merged. "Occupied-silent"
means a device is there but did not return a descriptor; "indeterminate" means the scan
does not know, and says so rather than guessing `vacant`. A summary follows, naming the
policy actually used:

```text
24 probed: 11 occupied, 0 occupied-silent, 0 busy, 12 vacant, 0 indeterminate, 1 self, 0 excluded; elapsed 41230ms; policy: timeout=6000ms confirmations=1 pause=100ms
```

With `--project`, the command additionally prints a comparison: addresses the bus
answered that the project does not list, addresses the project lists that did not
answer, and — kept separate on purpose — project devices sitting on addresses that
`--exclude` removed from the scan, which never got the chance to answer at all. The
comparison is printed and never written back into the project.

A malformed `--exclude` address aborts the command before a single frame is sent.
KNXBench also compiles in a list of addresses that can never be probed regardless of
what you type; they are not generated into the candidate list in the first place.

## Writing to a device

### `knx device download` — download a project device's configuration *to the device*

**This rewrites a device's application, tables and parameters.** "Download" in KNXBench
always means *from KNXBench to the device, over the bus*; saving a project to a file is
never called a download (see the [glossary](../../GLOSSARY.md)).

```bash
knx device download 1.1.67 --project house.knxdb
```

Without `--confirm` the command only prints the plan and opens no connection: the
project device at that address, its application program, mask and manufacturer, each
memory segment with the octets that will be written and the octets the device keeps
(its own individual address), and every step of the product's load procedure:

```text
== download to device 1.1.67: plan (nothing sent yet) ==
device:  Push button 2-fold Plus (project device 1)
program: M-0083_A-0027-15-0BAC
mask 0701h, manufacturer 0083h
configuration: 3 parameter values, 1 group links
segments (octets the device keeps itself are not written):
  M-0083_A-0027-15-0BAC_AS-4000 at 4000h: 513 octets, 511 written, 2 kept
  ...
octets written to the device: 1416 (every one is read back)
steps: 25
   1: connect; check mask and manufacturer
  ...
written to the device: no (plan only; add --gateway and --confirm "I confirm download to 1.1.67" to write)
```

| Flag | Effect |
| --- | --- |
| `--project <path.knxdb>` | The saved project the configuration comes from (required) |
| `--product-db <path>` | The product database holding the device's application program |
| `--gateway <host:port>` | The KNXnet/IP interface to write through |
| `--confirm "<phrase>"` | Write. The phrase must read exactly `I confirm download to <address>` |
| `--report <file>` | With a write: save a tester's report of the run there (see below) |
| `--changes` | Plan only the scope the project marks pending (see below); never writes |

Every plan also prints what the device's programming flags advise. Those flags are
the project's belief (imported from ETS or set by earlier KNXBench writes and marks),
not something read from the device. `--changes` plans exactly that scope: the complete
download when the application program is marked pending, otherwise a partial download
of the pending parameters and/or group addresses, otherwise nothing at all (no plan is
built, and the product database is not opened). It then prints the explicit command
that writes the same plan, as one POSIX shell command line with paths and other
user-provided values in single quotes: the same `--project`, `--product-db`, `--key-file`,
`--activity-history`, `--backup-dir` and `--gateway` you gave, the `--partial` value
if the plan is partial, the `--confirm` phrase and, for an untested application,
`--accept-untested`. A gateway or activity history you did not give appears as a
quoted placeholder (`'<gateway host:port>'`, `'<activity history file>'`); replace
it before running the command. The quoting is for POSIX shells, not for Windows.
`--changes` itself refuses `--confirm`, so a write always names a scope you have read.
A pending individual address or medium
configuration is listed on its own line: no download writes either.

The checks run in this order, and each stops the command before the next: the address
is parsed and checked against the list of addresses KNXBench never contacts; the phrase
is compared with the one for *this* address; the project and product database are read
and the plan is built (a missing project file is an error, never a new empty one); only
then is a connection opened. The configuration is taken from the project and nothing
is filled in: a device without an address or program, two devices on the same address,
contradictory values or a link on an object the parameters do not activate are refused
by name.

While writing, every step and every data block sent to the device is printed as it
happens, with the running octet count; a block is printed only after it was read back
unchanged. The command ends with one of three lines, and exits `0` only for the first:

- `written to the device: yes, … octets, every one read back`
- `written to the device: no` — it stopped before the first write
- `written to the device: partially (stopped in step …)` — the device may not run until
  a complete download

A failed run first prints a `diagnostic:` line: what KNXBench saw (a timeout, a refused
write, a lost connection, an identity mismatch), the step it relates to, the octets read
back unchanged and whether the restart was sent. The bus activity history and the
`--report` file keep the same payload-free diagnostic; `knx device restore` records it
in the history too. It says where the run ended, not why a device failed
([contract](../../contracts/download-failure-diagnostic.md)).

A download that wrote everything but whose closing restart the device did not
acknowledge still ends `yes`, followed by `restart: NOT confirmed` and what to do about
it. Some devices never acknowledge that restart
([known limitations §136](../../KNOWN_LIMITATIONS.md#136-mask-0701h-bim-m112-devices-cannot-receive-an-application-download)).

Only memory downloads to products whose load procedure KNXBench can plan are supported;
anything else is refused while planning, before a connection opens.

A plan can carry `WARNING` lines, printed before the segments. They do not stop the
write; they say what you should know first. Today there is one:
`base-image-low-octet-first`. The program declares big-endian (or nothing, which
means the same), so KNXBench writes multi-octet values high octet first, but the
program's own default image holds them low octet first. Nobody knows yet which order
those devices really read, so after such a download check that times, thresholds and
other multi-octet values behave as set
([known limitations §170](../../KNOWN_LIMITATIONS.md#170-little-endian-parameter-byte-order-is-refused-for-download-images)).
If you can, report what you saw: it settles the question for that program.

#### Helping to verify a device

Five application programs are *verified* so far; everything else is *untested*,
which only means nobody has told us it works. If you download a device anyway, you can
change that for everyone who has the same device:

1. Download as usual and add `--report report.json` (plus `--accept-untested …` for
   an untested program). The report is written after the run, completed or stopped.
2. Check the device: does it do what you configured? Switch it, wait for its timers,
   look at its status messages. If the plan showed a `WARNING`, check exactly those
   values (times, thresholds, brightness levels).
3. Send the report: the command prints a link to the **Download report** issue form
   with the program, version and outcome filled in; attach `report.json` there. Or
   mail it to **issue@knxbench.com**; that is not published.

The report holds the parameter values that were written, but no project or device
name and no address. Texts you typed into parameters are part of those values, so look
at it before posting it publicly. A maintainer checks each report before the program is
marked verified in a later build
([how reports are reviewed](../../contracts/download-verification-reports.md)).

### Other device commands

`knx --help` documents these, each with its safety notes; they share the download's
rules (plan first, a device-specific phrase, a backup before any write):

| Command | What it does |
| --- | --- |
| `knx device readiness` | Offline: for every project device, whether a download is verified, untested, unsupported, excluded or has no address. Sends nothing |
| `knx device compare` | Read only: reads what a download would write and lists every difference from the project |
| `knx device diagnostics` | Read only: exports descriptor, manufacturer ID and hardware type of one project device (`--device <area.line.device>`, or the internal `--device-id`) to a new local ZIP; previews unless `--confirm-read`; `--simulate` needs no interface; `--profile system2-declared-segments-v1` adds the memory ranges the application declares (see below; [contract](../../contracts/device-diagnostic-export.md)) |
| `knx device byte-order-probe` | Read only: for a device ETS programmed, says whether it holds its multi-octet parameter values high or low octet first (see below) |
| `knx device restore` | Plans by default; confirmed execution writes the backed-up regions through the same load procedure, after backing up the current state. Since Alpha 19 it additionally requires a bindable six-octet serial captured before the original mutation and matching live answers before any write, including the restore's own backup observation. Formats 1/2 remain readable but cannot restore, including partial backups. Format 3 with unavailable, all-zero or all-FF serial evidence also refuses. Existing application/procedure/load-state gates remain; no serial is inferred and there is no bypass. This is bounded memory replay, not whole-device recovery or physical-identity proof ([compatibility and limits](../../contracts/regular-restore-exemplar-binding.md)) |
| `knx device find-serial` | Read only: which address has a serial number, or which serial number a device has |
| `knx device service-control` | Reads, and after a backup changes, the Individual Address Write Enable bit |
| `knx device reset-address`, `knx device address-by-serial` | Plan only today: confirmed writes are refused before a tunnel opens, like `program-address` below |

<a id="service-control-download-and-restore-transport-13-november-2026-source-successor"></a>

#### Service-control, download and restore transport (since Alpha 22)

Since Alpha 22, the CLI accepts optional
`--tunnel-transport udp|tcp` on `device service-control` (read or confirmed
write), ordinary `device download`, and `device restore`. Omission stays UDP;
TCP is experimental, never silently retried over UDP, reconnected or replayed.
For example, the existing read can select TCP without gaining write authority:

```bash
knx device service-control 1.1.67 --gateway 192.0.2.1:3671 --tunnel-transport tcp
```

For a confirmed write, add the option to the existing command **without changing
its exact device-specific confirmation, untested acknowledgement, history,
backup or key requirements**. A restore still requires its captured serial and
matching live observations. This is transport selection, not permission to write
or proof of device execution. First inspect the plan without the option:
explicit transport selection is refused in plan-only modes, including
`download --changes`. The separately dated System-2 successors below extend
only their named consumers; other programming commands do not gain this option.

Missing, repeated or invalid values refuse before effects. Explicit gateways
must be unicast IPv4 with nonzero port, including in plans; gateway validation
precedes input, key and history I/O. Stderr names the opened transport and
assigned address. Positive skipped TCP frames are disclosed once after success
or failure, sampled before disconnect; they are not lost-telegram or final-wire
totals. Zero is silent. The [scoped record](../../status/2026-11-13-cli-tcp-write-consumers.md)
distinguishes complete synthetic TCP operations from UDP handshake-only controls
from the separately recorded independent acceptance. Ships in Alpha 22; no
hardware interoperability claim.

<a id="system-2-project-observation-transport-13-november-2026-source-candidate"></a>

#### System-2 project observation transport (since Alpha 22)

```bash
knx device system2-project --project house.knxdb --device-id 1 --product-db products.sqlite \
  --operation-id obs-1 --source-mode retained-sources --gateway 192.0.2.1:3671 \
  --observe-confirm "I confirm read-only System-2 observation to 1.2.52" \
  --output prepared-private.json --tunnel-transport tcp
```

Since Alpha 22, the CLI accepts optional `--tunnel-transport udp|tcp`
on the read-only observation of `device system2-project`. Omission stays UDP;
explicit TCP never falls back to UDP, reconnects or replays. The option is refused
in the offline preview (no gateway, so no tunnel), and missing, repeated or invalid
values and an invalid gateway are refused before any project or product file is
read. The exact confirmation phrase, source-freshness check, exclusive gateway
lease and no-overwrite output rules are unchanged; the observation only reads.
The separate validation successor below covers execution/recovery. Stderr names the opened transport and
assigned address; positive skipped TCP frames are disclosed once, sampled before
disconnect, also on failure. They are not lost-telegram totals. See the
[scoped record](../../status/2026-11-13-cli-tcp-system2-observation.md); independent
acceptance is recorded separately. Ships in Alpha 22; no hardware claim.

<a id="system-2-validation-execution-and-recovery-transport-13-november-2026-source-candidate"></a>

#### System-2 validation execution and recovery transport (since Alpha 22)

Since Alpha 22, the CLI accepts `--tunnel-transport udp|tcp` on
the socket-backed **execution and recovery** of `device system2-validation`.
Append the option to the existing consent-gated command after inspecting its
offline preview **without** the option. Omission stays UDP with the existing
patient UDP ACK policy. Explicit TCP has no UDP ACK/retry policy, fallback,
reconnect or automatic replay. Preview and `--simulate` refuse explicit
transport before input/history/output I/O; invalid gateways are also refused
early. Gateways must be unicast IPv4 with a nonzero port.

All exact target/plan/hypothesis/download/release/recovery phrases, fresh
project/device/product/source admission, immutable actual-state backup before
any mutation (including setup), durable operation records and no-overwrite
rules remain mandatory. Recovery uses the original retained operation, not a
new backup or project defaults. Transport selection neither admits a synthetic
bundle on hardware nor guarantees physical recovery. Ordinary stderr names the
opened transport/assigned address and positive TCP skipped-frame counts sampled
before disconnect, including on errors and with recording disabled. Zero is
silent; absent evidence is not a measured zero. Counts are frames, not lost
telegrams or final-wire totals.

The [dedicated record](../../status/2026-11-13-cli-tcp-system2-validation.md)
separates focused loopback evidence from independent review, integrated acceptance,
publication and hardware interoperability. Ships in Alpha 22; no hardware claim.

<a id="read-only-device-comparison-13-november-2026-source-successor"></a>

#### Read-only device comparison (since Alpha 22)

```bash
knx device compare 1.1.67 --project house.knxdb --product-db products.sqlite --gateway 192.0.2.1:3671 --tunnel-transport tcp
```

Since Alpha 22, comparison accepts
`--tunnel-transport udp|tcp`; omission remains UDP. Explicit TCP never falls back
to UDP, reconnects or replays the comparison. Invalid, missing or repeated values
refuse before project, product database or optional history I/O. This is only a
transport choice for `device compare`, not permission to program or restore.

The command retains the download plan and optional `--partial` selection. It
checks identity, reads the planned memory regions and load states, sends no access
key or Verify Mode write, and cannot write. A read-protected device is refused,
not compared as empty. Exit **0** means the device holds all planned octets;
**2** means a completed comparison found differences; **1** means not compared.
`--activity-history <path>` remains optional metadata: a completed difference is
`finished`, while a failed read is `failed`. Omission stays unjournaled.

Stderr identifies the opened transport and assigned individual address. Positive
TCP skipped-frame counts are reported once without requiring a diagnostic bundle,
including after a failed read. They are sampled **before disconnect**, not final
wire totals or counts of lost telegrams; zero is silent. These source-build
regressions establish complete synthetic TCP comparisons and default/explicit UDP
**handshake selection only** (deliberately refused before acquisition), not
real-gateway interoperability or hardware acceptance. Ships in Alpha 22.
[Verification and limits](../../status/2026-11-13-cli-tcp-compare.md).

### `knx device diagnostics` — transport selection

Since Alpha 22,
`knx device diagnostics` accepts `--tunnel-transport udp|tcp` for both the generic
identity export and the declared-memory profile below. Omission remains UDP;
explicit TCP never falls back to UDP. Without `--confirm-read`, a TCP preview
names the selected transport but opens no connection. `--simulate` refuses the
transport option because it needs no gateway. A live run prints the transport it
actually opened and its assigned individual address on stderr; positive TCP
skipped-frame counts are sampled before disconnect and reported once, including
when a read stops early. These software tests do not establish real-gateway
interoperability ([scope and evidence](../../status/2026-11-13-cli-tcp-diagnostics.md)).

### `knx device diagnostics --profile system2-declared-segments-v1` — declared memory, read only

```bash
knx device diagnostics --profile system2-declared-segments-v1 --project house.knxdb \
  --device 1.1.67 --product-db products.sqlite --gateway 192.0.2.1:3671 --output up258.zip
```

`--device` takes the device's individual address. With either selector, the
address must uniquely identify one device across the whole project, including
all installations. If no device has the requested address, or several share
it, diagnostics stops before any network contact or archive creation. For
duplicates it lists internal ids and names only to identify the conflicting
project devices: `--device-id <id>` does **not** bypass the uniqueness requirement.
Resolve the duplicate project address assignments before retrying.

For a System-2 device (today: an application with exactly one product load
procedure, such as the Siemens UP 258D12) this reads the memory ranges the
application's own load procedure declares, so its ETS-programmed state can be
compared offline. The ranges come only from the product database; nothing is
typed in. Without `--confirm-read` the command only prints the plan: the ranges
with sizes and total octets, the identity the device must show first (mask,
manufacturer, hardware type) and that nothing will be written. No network
connection is made for the preview. Add `--confirm-read` to read; `--simulate`
instead of `--gateway` runs the same plan against the built-in simulator.

Memory is read only after the device shows exactly the expected identity;
otherwise the ZIP records why and holds no memory. Unread or refused octets are
listed as such, never as zeros. The ranges are source-declared candidate
locations, not proven runtime addresses. The ZIP is **not a backup and not a
restore basis**, and it contains device configuration: keep it private. The
web export still offers only the identity profile.
([ADR-0143](../../adr/0143-declared-segment-memory-evidence-profile.md))

### `knx device byte-order-probe` — help settle a little-endian device

```bash
knx device byte-order-probe 1.1.12 --project house.knxdb --gateway 192.0.2.1:3671
```

Some application programs declare `ParameterByteOrder="LittleEndian"`. No published
source says exactly how such a program lays out its values. KNXBench writes
whole-octet numbers of memory programs low octet first, as ETS 6.4 does, and refuses
every other shape; those downloads are still *untested*
([known limitations §170](../../KNOWN_LIMITATIONS.md#170-little-endian-parameter-byte-order-is-refused-for-download-images)).
A device that ETS has already programmed can confirm it, and this command asks it,
**without writing anything**:

- It plans the device exactly like a download, from the project's values, and reads
  only the octets of its multi-octet number parameters plus some one-octet
  parameters as controls (at most 4096 octets). No access key, no write path, no
  load state touched.
- For every multi-octet field it prints the project value, what the device holds and
  whether that is **high octet first**, **low octet first** or **neither**. The
  one-octet controls say whether the device holds this project's values at all.
- Every parameter it does not read is listed with the reason (a text, a value that
  reads the same both ways, a field across an octet boundary, …).

It only means something for a device that ETS last programmed **with this project's
values**: many "neither" fields or disagreeing controls mean the device holds a
different configuration. The answer changes nothing KNXBench writes; it is evidence
for lifting the limitation, so please share the output (it contains your device's
parameter values) with the KNXBench maintainers if you are happy to. Exit 0: read and
reported; 1: not probed (wrong device, read-protected memory, nothing to read).

On source builds after 11 November 2026, `--tunnel-transport tcp` reads over
KNXnet/IP TCP tunnelling instead of the default UDP; there is no fallback to UDP.
The command prints which transport it opened and, over TCP, how many unknown
frames it skipped. Preview mode refuses the option because it opens no connection.

#### Preview first, without contacting a device

On source builds after Alpha 14, add `--preview` to inspect planned fields
without a gateway connection. The gateway is optional in this mode.

For System-2 source comparisons, preview requires an explicit selection:

```sh
knx device byte-order-probe <area.line.device> --project <project.knxdb> \
  --product-db <products.sqlite> --preview --system2-source \
  --parameter-ref <parameter-reference> --parameter-ref <control-reference>
```

Select one to eight references from that device's application. Output shows
project values, source-declared candidate addresses and possible byte orders;
it does **not** show bytes read from the device. Warnings and omitted fields
remain visible. System-2 selection cannot run without `--preview`, and does not
enable reading, programming or backup/restore for an unsupported device.
See the [exact comparison contract](../../contracts/system2-source-probe-preview.md).

### `knx device program-address` — give a device its individual address

**This changes a device's individual address and restarts it.** It is not a download:
it writes one thing, the address, to whichever device is in programming mode.

**Current safety gate (2026-10-01):** the plan-only form below remains
read-only. Even with the correct `--confirm`, this build refuses before
opening a tunnel because it has no verified durable pre-write recovery for
the button-selected device. Do not press a device's programming button
expecting this command to write it. The confirmed example and output below
describe retained simulator behavior, not an available live path.

```bash
knx device program-address 1.1.30
knx device program-address 1.1.30 --gateway 192.0.2.1:3671 \
    --confirm "I confirm individual-address programming to 1.1.30"
```

Without `--confirm` it prints the steps and opens no connection. Once
device-specific recovery is implemented, a confirmed command would ask the
bus about every two seconds which devices are in programming mode:

```text
== program individual address 1.1.30: waiting for a programming button ==
  [round 1] no device is in programming mode — press the programming button on the device to address
  [round 4] 2 devices are in programming mode (1.1.5, 1.1.9) — release all but one
  [round 6] 1 device is in programming mode (1.1.5)
  found 1.1.5 in programming mode; programming 1.1.30
== program individual address 1.1.30: finished ==
1.1.30 was free before
address written: yes, 1.1.5 -> 1.1.30; the device answered at 1.1.30
restart: acknowledged
```

Some devices never acknowledge the closing restart, and restart anyway (a real MDT push
button does). The last line then reads `restart: NOT confirmed (…)`. The address itself is
confirmed: the device answered at it before the restart was sent. If its programming LED is
still on, press the button once to end programming mode.

Then it runs the four steps of the KNX procedure (MP §2.3): it checks that no *other*
device already has the new address and stops if one does; counts again; writes the
address; connects to the device at its new address, reads it back and restarts it, which
ends programming mode. A device that already has the address is not written again.

| Flag | Effect |
| --- | --- |
| `--wait <seconds>` | How long to wait for exactly one pressed button (default 120, at most 600). Waiting only reads |
| `--gateway <host:port>` | The KNXnet/IP interface to use |
| `--confirm "<phrase>"` | Requests programming only after durable recovery exists; currently refused before a tunnel. The phrase must name the exact address and also covers the closing restart |

When available in a future recovery-ready version, it exits `0` only when the
device answered at its new address. The last line then says
whether the address changed: `address written: no` when it gave up, found the address
taken, or lost the button before writing; and `address written: yes, but NOT confirmed`
when the write went out but the device did not answer at the new address afterwards.
In that last case, read the device before doing anything else; recovery is another
programming-mode session.

[Manual index](../README.md) · Next: [Web and Docker deployment](11-web-and-docker.md) →
