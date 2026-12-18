# PRG-01 N5: ETS differential download observations — hidden parameters (17 December 2026)

Date: 17 December 2026. Baseline: `origin/main` `4306fe1a0`. Protocol:
[investigation matrix and experiment runbook](2026-12-04-prg01-download-invisible-investigation-plan.md).
Evidence: raw captures, project exports, logs and derived byte maps stay
private with the campaign owner; artifact IDs and content hashes are below.
Simulator only — no bus, no hardware.

## Method

ETS 6.4.1 Demo (build 8718) on a Windows 11 analysis VM downloaded two product
programs to KNXBench's own simulator (`knx-net` example `simulator_gateway`,
0700h extended memory, `--memory-fill FF`, fresh simulator state per run) over
the recorded KNXnet/IP connection. Each matrix cell is a three-run differential:

| Run | Project state |
| --- | --- |
| R0 | Visible control: the selector reveals H; the project holds current C for H and V |
| R1 | H hidden by its visibility selector; the project keeps H's stored C |
| R2 | Unchanged repeat of R1 with a fresh simulator |

Every run was saved, exported (`.knxproj`) and downloaded. Written bytes were
derived from the complete capture of `A_Memory_Write_Ext` (APCI 0x1FB) frames;
the parser reproduces R0's byte map exactly. Retention of hidden C in the
project export was verified by diffing the exports.

Harness deviations (all in the simulator example and its campaign worktree; no
product code): ETS writes PID_PROGRAM_VERSION (13) to the application program
object, and the simulator answered "Empty response" unless that object index was
configured. A scratch-only, uncommitted flag `--application-program-object N`
supplied object 4 for Cheops S and objects 4 and 5 for the Split Unit Gateway
(its PeiProgram uses object 5). Gateway attempt 1 also failed on hardware type
`000000000000` versus the required `00000000A0C1`. Failed attempts are kept as
evidence; only the clean runs are compared below.

## Cell I-N — explicit `DownloadInvisibleParameters="None"`

Product: manufacturer `M-0048`, Cheops S, application program
`M-0048_A-7315-11-6882` (ApplicationProgram, ApplicationNumber 29461, version
17, mask `MV-07B0`, 333 parameters), simulated line 1.1. Application XML token:
`DownloadInvisibleParameters="None"`.

| Role | Parameter | Location (RS-04-00000 offset → absolute) | Default D | Template T | Current C (R0) |
| --- | --- | --- | --- | --- | --- |
| H, hidden parameter | `P-313` `RTR_PWM_2.Stufe Heizen` (PWM period, min, legal 3..30) | 108 → 0x806c, bit offset 0, 8 bit | 5 | 0x00 | 17 (0x11) |
| Selector, reveals H while PWM | `P-102` `RTR_Art der Stellgröße 2. St. Heizen` | 103, bit 7 → 0x8067 | 0 (Prozent) | — | 1 (PWM) |
| V, visible control | `P-129` `DR_zykl. Senden der Ventilposition` | 172 → 0x80ac | 0 | 0x00 | 20 (0x14) |

- R0: 39 frames, 1629 bytes in ten ranges; 0x806c = 0x11 and 0x80ac = 0x14 —
  both current values were written.
- R1 (selector P-102 → Prozent): export diff shows only P-102's
  `ParameterInstanceRef` gone (default 0 omitted by ETS); P-313 `Value=17` is
  still present and the other instances are unchanged.
  Download: same 39 frames, 1629 bytes, same ten ranges; exactly four bytes
  differ — 0x806c 0x11 → 0x00 (= T; not C 17, not D 5, not fill 0xFF),
  0x8067 0x01 → 0x00 (selector), 0x806b 0x00 → 0x40 and 0x7055 0x00 → 0x07
  (dependent parameters changed by the selector, not H). V 0x80ac stays 0x14.
- R2 (unchanged repeat): same 39 frames, 1629 bytes; byte map identical to R1
  (0 differing bytes).

Result: **T** — the H slot stays in the written image and receives the template
byte, not the retained current value C.

## Cell I-B — explicit `DownloadInvisibleParameters="Background"`

Product: manufacturer `M-0007`, Split Unit Gateway/1.1a, application program
`M-0007_A-A0C1-11-8DB7-O0002` (ApplicationProgram, ApplicationNumber 41153,
version 17, mask `MV-07B0`, 418 parameters) with PeiProgram
`M-0007_A-A0C2-11-F315-O0002` (41154, version 17), simulated line 1.1.
Application XML token: `DownloadInvisibleParameters="Background"`.

| Role | Parameter | Location (RS-04-00000 offset → absolute) | Default D | Template T | Current C (R0) |
| --- | --- | --- | --- | --- | --- |
| H, hidden parameter | `P-13` `delay_switch_time` (Ausschaltverzögerung Ein/Aus, min, legal 1..255) | 2059 → 0x880b, bit offset 0, 8 bit | 10 | 0x14 | 53 (0x35) |
| Selector, reveals H while P-12 = Ja | `P-12` `delay_switch_no_yes` | 2058, bit 0 → 0x880a | 0 (Nein) | — | 1 (Ja) |
| V, visible control | `P-3` `send_delay` (Sendeverzögerung, s, legal 2..255) | 2048 → 0x8800 | 2 | 0x02 | 36 (0x24) |

- R0: 1146 frames, 19 212 bytes in ten ranges; 0x880b = 0x35, 0x8800 = 0x24,
  0x880a = 0x01.
- R1 (selector P-12 → Nein): export keeps P-13 = 53, the P-12 reference is
  gone, the other instances are unchanged.
  Download: 1146 frames, 19 212 bytes, same ten ranges; exactly three bytes
  differ — 0x880b 0x35 → 0x14 (= T 20; not C 53, not D 10, not fill 0xFF),
  0x880a 0x01 → 0x00 (selector) and 0x701c 0x1b → 0x00 (dependent parameter,
  not H). V 0x8800 stays 0x24.
- R2 (unchanged repeat): identical to R1 (0 differing bytes).

Result: **T** — the H slot stays in the written image and receives the template
byte, not the retained current value C.

## Result fields

| Cell | Token | H | C | D | T | Observed at H | Hypothesis | Transfer axis | Physical axis |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| I-N | `None` | P-313 | 17 | 5 | 0x00 | 0x00 (T) | T | template transferred, address written | not run |
| I-B | `Background` | P-13 | 53 | 10 | 0x14 | 0x14 (T) | T | template transferred, address written | not run |

In both cells C, D, T and the fill pattern 0xFF are pairwise distinct, so the
observed byte discriminates them. The visible control keeps C, the selector
byte follows the new selection, and the repeat download transfers an identical
image (no state or checksum skip).

## Scope of these claims

- Transfers only: this ETS build (6.4.1, build 8718), the two named product
  programs, their placement and segment base (0x8000), and these
  configurations. Other products, placements, routes and ETS builds are not
  covered.
- Not established: `DefaultValue` and absent tokens, any ETS read-back of P,
  physical retention across unload/allocation/restart (no hardware used), a
  token-level rule, and whether T is read from the product template data or
  computed (it equals the template byte in the application XML).
- In both cells ETS still writes H's address in the download image; "writes no
  invisible parameter" must be read as "does not transfer hidden C", not as
  "omits the address".
- No KNXBench behaviour change follows from this record. A later
  `None`/`DefaultValue`/absent selection contract needs its own independent
  review (see the plan's permitted conclusions).

## Evidence manifest (private originals, content hashes)

| Artifact ID | Bytes | sha256 |
| --- | --- | --- |
| `exports/r0.knxproj` (Cheops S R0) | 407 807 | `cbaa872f2a01a19e3955e3309aab159c6c273690e4a427e8e026501bfdc1379d` |
| `exports/r1.knxproj` (Cheops S R1) | 407 813 | `03443be8482986de1d861ce87ccd29e0d89a827c40dbc70ab0abf80921f065e2` |
| `exports/gwbg-r0.knxproj` (Gateway R0) | 408 443 | `a89289079229ae635d83a77a8f3fab99bfc6cd7794f339d70c3574746898e285` |
| `exports/gwbg-r1.knxproj` (Gateway R1) | 413 292 | `ab4291146fa41da727888b9c81dc318d980c8dda8b5085c08c40f977f342abe6` |
| `cheops-none-R0/run.capture` | 251 112 | `6422a9ec1cd2b733fa879333247011286e46fa07c541f645a234962560feedd9` |
| `cheops-none-R1/run.capture` | 243 692 | `f0c4d29717512ec2197182c8122847a18f2688adc2581ed9971840b73572995b` |
| `cheops-none-R2/run.capture` | 243 692 | `9423abc90b62f35644e8814f7d7b2a319e0a2c7f7666f9781b47ef70ace99224` |
| `splitunit-bg-R0/run.capture` | 2 234 280 | `8549e83bb543c61909a37cf4b4330355f27871463f520c27286b882843855686` |
| `splitunit-bg-R1/run.capture` | 2 233 906 | `942c61c80c28997312d43847a1ec82c0f2a673c6311817f957a43f9f854b6768` |
| `splitunit-bg-R2/run.capture` | 2 232 422 | `ceb4be4accbb712617e6d13588a9793d8f90069670bd01fdb77d5500c22b39dc` |
| `simulator_gateway` (campaign build, scratch flag) | — | `a1ae42648533db8e281aaaf055e6d12d3372806066d26e4d53d85cc15d3ee343` |

Derived byte maps: `cheops-none-R0/written-bytes.json` sha256
`69f4f5bd0e8b13790c58d86e84be6cdb356dff2749986fb2b4766daafc8af047`,
`cheops-none-R1` and `-R2`
`56eb6762f9d7c42f931c99559b7a406ba4c7607c49e66dae97b8ed34476399ba` (identical),
`splitunit-bg-R0`
`0e655535f9afecff6af497454273456c180e98c38331dec202e929f962f1e2bd`,
`splitunit-bg-R1` and `-R2`
`a738ed1dcbf788772ccfea9776d413164d368f8aac7c970c98d1b0ebea76d132`
(identical). The failed attempts (`cheops-none-R0-attempt1`,
`splitunit-bg-R0-attempt1/2`), the simulator flag diff and the ETS6 logs remain
in the private evidence package.
