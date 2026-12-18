# PRG-01 N5 invisible-parameter token — public-source census

Date: 2026-12-18
Status: docs-only research record. No experiment, VM, bus, hardware or implementation authority, and no implementation approval.
Baseline: `origin/main` `3585c353f` (independent review of the PRG-01 differential record).

Related: [N5 matrix/runbook](2026-12-04-prg01-download-invisible-investigation-plan.md), [N5 review](2026-12-18-prg01-n5-review.md) (open question 2 and its recommended docs-only step), [differential observations](2026-12-17-prg01-invisible-parameter-differential-observations.md), independent [census review](2026-12-18-prg01-token-census-review.md) (APPROVE WITH COMMENTS, docs only).

## Question

The 18 December N5 review left open whether a lawfully ETS-importable product with an explicit `None`, explicit `DefaultValue`, or an absent `DownloadInvisibleParameters` option exists, and named a public-source census as the docs-only step that can run before any owner Go. This note answers the narrow, public-source part: which token values actually occur in public KNX application-program XMLs, and whether those sources are real ETS products or synthetic test fixtures.

This is **not** lawful-access proof and says nothing about ETS or device behaviour.

## Method

- GitHub code search (`gh search code`) on 18 December 2026 for `DownloadInvisibleParameters="Background"`, `="None"`, `="DefaultValue"`, the generic `DownloadInvisibleParameters=`, and `DownloadInvisibleParameters language:XML`; every hit whose path ended in `.xml` or `.knxprod` was listed. `--limit 100` per query; counts include non-XML hits (docs, code, tests).
- Each XML candidate was fetched from `raw.githubusercontent.com` at the repository's default branch on 18 December 2026 (`main`, `master` or `v1` as applicable) and pinned to the commit HEAD observed for that fetch, listed in the table and the Reproduce section; byte size and SHA-256 computed locally.
- OpenKNX release ZIPs were downloaded from GitHub Releases, the application XML read from the archive in memory, and the `<Options>` element and `DownloadInvisibleParameters` attribute counted per `<ApplicationProgram>`.
- Schema: the third-party namespace-20 mirror `knx.xsd` at `Blizzard26/knxTools` `b8bd908f485596c7e142bb4e21347430e0ad16b7` (SHA-256 `7147f18b1fca75ee23858a8693b748f9b4edaeeede35e87ccd398592e2d4b2c3`), the same pin as evidence E2. Line 2049 declares `DownloadInvisibleParameters` `use="optional" default="DefaultValue"`; line 1997 declares the enclosing `Options` element `minOccurs="0"`.
- One public ETS project export found by the search (a personal project export, M-0064) was excluded: its path carries private project data and is not needed for the token question.

## Real product XMLs: only explicit `Background`

| Token | Repository (license) | Commit pin | Application XML | Bytes | SHA-256 |
|---|---|---|---|---:|---|
| `Background` | `selfbus/software-arm-incubation` (GPL-3.0) | `c7faa218c6cd` | `misc/MultiSensorAktor/KnxProd/M-013A/M-013A_A-0001-0B-8861.xml` | 287468 | `a71c483f4f370f4a913d7c8c4ce2ad479a6f9d1fb5544c17bc7539a3064f7436` |
| `Background` | `dslab-epfl/svshi` (MIT) | `61abce5f7712` | `src/simulator-knx/docs/catalog/catalogproject_sensors/M-0083/M-0083_A-004C-11-9CF7.xml` | 328650 | `40b7a6adec58891e31b6ecb9d70ab9fe8e183a8454d8aaf567ce59eaeef35c61` |
| `Background` | `dslab-epfl/svshi` (MIT) | `61abce5f7712` | `src/core/res/ets_project_test/M-0002/M-0002_A-4306-22-273D-O0007.xml` | 2412 | `0d3c0222ea1816551c3b563aa056833c02e2187a22e38fa8c19017303be2f543` |
| `Background` | `dslab-epfl/svshi` (MIT) | `61abce5f7712` | `src/core/res/ets_project_test/M-0002/M-0002_A-A0DA-20-5F9A.xml` | 110163 | `04fe720b1618371dcbdc1f762697f2c29acedc5d426be4a3ab9c663e30032908` |
| `Background` | `dslab-epfl/svshi` (MIT) | `61abce5f7712` | `src/core/res/ets_project_test/M-0009/M-0009_A-2053-11-E3A4-O0048.xml` | 101660 | `5ef8a1efb3d2ce11c00b689c39059be95ca2b8280df9ac80434333d2fe6d6fd2` |
| `Background` | `tuxedo0801/KnxProjParser` (GPL-3.0) | `d6e45c0a0a5f` | `src/test/resources/ETS-Samples/ETS5.0.8-KnxProjParser-ExampleProject/M-0083/M-0083_A-0032-10-ADE6-O00C5.xml` | 28611 | `20528fa284b96969afd7bcf02db834d67d65fc93a4cc7b28037106af406ab45f` |
| `Background` | `tuxedo0801/KnxProjParser` (GPL-3.0) | `d6e45c0a0a5f` | `src/test/resources/ETS-Samples/ETS5.5.1-KnxProjParser-ExampleProject/M-0083/M-0083_A-0032-10-7995-O00C5.xml` | 28610 | `a27867ef0ea3a2beb26de4ea217bdada48eb2226b4bbb2c3c9fe2872d3514b25` |
| `Background` | `metaneutrons/knx-rs` (GPL-3.0) | `51c6c9127ebd` | `knx-rs-prod/tests/fixtures/gira_small_app.xml` | 18870 | `931bd6503771fcaaa40924917faeb9abc734fcbb7777695ee88b8fb5ec6f9b10` |
| `Background` | `metaneutrons/knx-rs` (GPL-3.0) | `51c6c9127ebd` | `knx-rs-prod/tests/fixtures/gira_medium_app.xml` | 153370 | `d2f55257c66da649ca49eadef713ffa7873970857385d612d2f86fc75b38591b` |

`isisdaude/simulator-knx` carries a byte-identical mirror of the `dslab-epfl/svshi` M-0083 file (328650 bytes, SHA-256 `40b7a6adec58891e…`); counted once.

## Public OpenKNX releases: attribute absent, schema default applies

OpenKNX publishes complete ETS application XMLs inside its release ZIPs (`Build-knxprod.ps1` packages them into a `.knxprod`). Four releases checked:

| Product release | Release ZIP bytes | ZIP SHA-256 | Application XML | XML bytes | ApplicationProgram | `<Options>` element | `DownloadInvisibleParameters` | XML SHA-256 |
|---|---:|---|---|---:|---|---|---|---|
| OAM-LogicModule 3.5.2-Release | 4911410 | `3d223e9f65368af71b27a90e29138510196c8f5a620ec15b17e8db46e4cec9cb` | `data/LogicModule.xml` | 51078988 | `M-00FA_A-A030-35-0000` | **absent** | absent | `2a887c36e892c4588861ca67942e92f4deb9b064d3ec256ad4b8a65478eb0152` |
| OAM-RaumController v5.5.1 | 16028709 | `f1b9f979932c82223557ef778ac22f7ca99320634e827d894e24b8fd3ea54f44` | `data/RaumController.xml` | 75763660 | `M-00FA_A-A012-55-0000` | present | absent | `2c15c70cdfe1ee9fb79a6973e60a08f1da9cb994e6229efd0156b7cf011f6c08` |
| OAM-UP1-8xSensor v1.0.0 | 1960848 | `d90690157147717aed368b15276269c90bbd43c4111f686e8a2ad7e0802193f7` | `data/UP1-8xSensor.xml` | 24521287 | `M-00FA_A-A102-10-0000` | present | absent | `e1ead043f3f0e2b161f140fee96520df935176287d53334c535f0f3a06f077cd` |
| OAM-IP-Router 0.7.0 | 2386091 | `000157754dce20c1a19c47d0c20248dfe0225477e4eabbbbb1c811db524e375f` | `data/IP-Router.xml` | 137669 | `M-00FA_A-A11F-07-0000` | present | absent | `b958386404cf11fba32a8ad5a3e804e9a0ccfa2d09f760e5dacdaec6eb2e082a` |

Namespaces: http://knx.org/xml/project/20. The XML with no `<Options>` element at all is still schema-valid (`minOccurs="0"`); where `<Options>` is present without the attribute, the attribute default `DefaultValue` applies.

## Explicit `None` / `DefaultValue` occur only in synthetic fixtures

| Token | Repository | File | Nature |
|---|---|---|---|
| `None` | `tmbo/bussard` | `crates/bussard-product/tests/fixtures/{initial_value,allocators,choose_activity}.app.xml` | test fixtures; the file header states "Fabricated ... no vendor data" |
| `DefaultValue` | `XKNX/xknx-editor` | `packages/prod/tests/fixtures/download_invisible_application.xml` | test fixture (`CreatedBy="test"`, `ToolVersion="1"`) |
| `Background` | `tmbo/bussard` | `tests-support/synthetic-products/syn-legacy-patch-always/xml/M-00FA/M-00FA_A-2714-10-0000.xml`, `.../syn-param-calculation/xml/M-00FA/M-00FA_A-270B-10-0000.xml` | synthetic products under `tests-support/` |

No public **real** product XML with explicit `None` or explicit `DefaultValue` appeared in any of the searches.

## What this does and does not establish

- Establishes (public sources only, pinned by hash): real public product XMLs use explicit `Background`; public open-source OpenKNX releases omit the attribute (one omits `<Options>` too), so their schema default is `DefaultValue`; explicit `None` and explicit `DefaultValue` were found only in synthetic fixtures.
- Does not establish lawfulness: third-party copies of vendor programs and ETS sample projects in public repositories do not satisfy eligibility checks 1–6 of the N5 plan. OpenKNX releases are GPL-3.0/AGPL-3.0 open-source projects and the strongest public candidate for the `absent` cell, but eligibility remains an owner decision.
- Does not establish behaviour: no VM, ETS, bus, hardware or simulator run was performed; no transfer, retention or omission claim is made; the N5 cells (`None`, `DefaultValue`, `absent`, other placements, physical axis) stay open.
- Coverage limit: GitHub code search indexes text files on default branches, not `.knxprod` ZIP binaries; release-distributed products were therefore sampled (four OpenKNX releases), not enumerated.

## Effect on PRG-01

Open question 2 of the N5 review is answered to the extent public sources allow: no explicit `None`/`DefaultValue` real product candidate exists publicly, while the `absent` cell has publicly retrievable open-source candidate products. Closing that gap does not unblock any cell; an owner Go naming cell, product, ETS build and scope is still required before any execution record, and no KNXBench behaviour change follows.

## Reproduce

```sh
gh search code 'DownloadInvisibleParameters="Background"' --limit 100 --json repository,path
gh search code 'DownloadInvisibleParameters="None"' --limit 100 --json repository,path
gh search code 'DownloadInvisibleParameters="DefaultValue"' --limit 100 --json repository,path
gh search code 'DownloadInvisibleParameters=' --limit 100 --json repository,path
curl -sL https://github.com/OpenKNX/OAM-LogicModule/releases/download/3.5.2-Release/LogicModule-Release-3.5.2.zip
curl -sL https://raw.githubusercontent.com/selfbus/software-arm-incubation/<pin>/misc/MultiSensorAktor/KnxProd/M-013A/M-013A_A-0001-0B-8861.xml
curl -sL https://raw.githubusercontent.com/Blizzard26/knxTools/b8bd908f485596c7e142bb4e21347430e0ad16b7/src/main/resources/knx.xsd
```

Repository pins used: `OpenKNX/OAM-LogicModule` `e6edd1685d05f5046a0df710d4504331e51cf561`, `OpenKNX/OAM-RaumController` `8c92fbfc428a3be2da93db102d7a1fdf810a82ab`, `OpenKNX/OAM-UP1-8xSensor` `7128ac22c4b42da087e70cb68a3efdeb85157216`, `OpenKNX/OAM-IP-Router` `0afcd38349e9865de3229f388e173d7de051bb58`, `selfbus/software-arm-incubation` `c7faa218c6cd5f33829f58561860723d3b6cd330`, `dslab-epfl/svshi` `61abce5f771222ca51920235383284192f1513ab`, `tuxedo0801/KnxProjParser` `d6e45c0a0a5fef967f86ae71dc3abf9ec6f5797b`, `metaneutrons/knx-rs` `51c6c9127ebd4587b1e341d2474217a326a68d76`.
