# Home Assistant KNX: entity YAML, keyrings and project data

**2026-12-14 · WP-56 · Research only.** “Verified” means checked against public documentation or tagged source, not a running Home Assistant installation. Source baseline: [Home Assistant Core 2026.12.2][manifest], which pins xknx 4.1.1, xknxproject 3.12.0 and knx-frontend 2026.12.3.95500. No Home Assistant configuration test or bus test was run.

## Entity configuration in YAML

**Verified.** With the KNX integration set up, an operator can configure entities in the KNX panel or put platform lists under `knx:` in `configuration.yaml`, inline or through YAML includes. `name` sets the initial entity name; it is not a group-address label in the KNX panel’s project data. For fields that take passive addresses, the first address in a list is the active send/read address and the remainder listen for updates. `address` is typically the command/write address; `state_address` (or `*_state_address`) receives state and is the target of state reads when enabled. Addresses can use three-level, two-level or free notation. [HA: Basic configuration][basic] · [Group addresses][ga] · [Common options][common] · [Project data][project-doc]

**Verified — YAML platform inventory.** This table lists the decisive address/type fields, not every optional field or validation rule. Field-level authority: [HA YAML schemas][schema] · [HA integration guide][basic].

| Platforms | Address and type contract |
| --- | --- |
| `binary_sensor`, `sensor` | Required `state_address`. `sensor` also requires `type` (numeric or string transcoder); `binary_sensor` uses a one-bit payload with no generic `type` field. |
| `switch`, `date`, `datetime`, `time` | Required `address`, optional `state_address`; the platform selects the payload format, not a generic `type` field. |
| `number` | Required `address` and numeric `type`, optional `state_address`. Some DPTs also require explicit bounds the transcoder does not supply. |
| `text`, `notify` | Required `address`, string `type` defaults to `latin_1`; `text` also takes `state_address`. `notify` takes a single send address. |
| `button` | Single `address` plus either `type` and `value`, or `payload` and `payload_length`. |
| `scene`, `select` | `scene` takes `address` and `scene_number`; `select` takes `address`, optional `state_address`, `payload_length` and explicit option-to-payload mappings. Neither takes a generic DPT `type` field. |
| `climate`, `cover`, `fan`, `light`, `weather` | Function-specific addresses and payload types. For example, climate requires `temperature_address` and `target_temperature_state_address`; cover requires a movement or position address; fan takes a speed `address` or `switch_address`; light takes `address` or an `individual_colors` configuration; weather requires `address_temperature`. Commands, feedback and auxiliary functions have separate fields where supported. |

**Verified.** `knx.expose` is a separate YAML block for publishing HA state or time/date to the bus, not an import of the installation’s group-address metadata. The `knx.telegram` trigger is also separate: its optional `type` overrides decoding for that trigger, otherwise it uses the project DPT. [HA: Entity exposures][expose] · [Telegram trigger][trigger]

**Verified.** xknx is the Python runtime; HA owns the entity schemas. xknx resolves DPTs from registered value-type names, main integers, dotted main/sub strings such as `"9.001"` and mappings of `main`/`sub`. HA’s entity YAML DPT validators accept strings or integers, not the mapping form, and restrict the transcoder class by platform (for example, `numeric` for `number`, numeric or string for `sensor`, string for `text`/`notify`). Exact numeric subtype lookup does not fall back to the main type if no match exists. [xknx DPT lookup][x-dpt] · [HA validators][validation] · [HA YAML schemas][schema]

## Secure keyrings

**Verified.** HA imports ETS-exported `.knxkeys` through the integration settings. KNX IP Secure can use keyring credentials or manually entered IP Secure credentials; KNX Data Secure credentials come from the keyring. xknx’s connection configuration takes `knxkeys_file_path` and `knxkeys_password` or an already-loaded `Keyring`. This is a separate credential input, not a replacement for YAML entities or project metadata. [HA: KNX Secure][secure] · [xknx connection configuration][connection] · [xknx keyring loader][keyring] · [HA: Project data][project-doc]

## Project data and the KNX panel

**Verified — file upload.** The KNX panel’s file picker accepts `.knxproj` and also advertises `.knxprojarchive` in the pinned frontend; that second extension is not proof every archive variant parses. The Core upload processor passes the uploaded file, password and HA language to `XKNXProj(...).parse()`, then stores and loads the parsed result. xknxproject documents ETS 4, 5 and 6 project parsing, including password-protected projects. This route reads an ETS project archive, not entity YAML or a flat group-address list. [Upload dialog][upload] · [HA project handler][ha-project] · [xknxproject README][px-readme] · [xknxproject parser][px-parser]

**Verified — how metadata becomes usable.** xknxproject returns a `group_addresses` mapping whose records include address, name, description, nullable `dpt` (`main`/`sub`), Data Secure flag and linked communication-object IDs. The default combination step can fill a missing DPT from linked objects; agreeing main types with differing subtypes can yield a main-only DPT. HA keeps names and DPT identifiers and passes recognized DPT mappings to xknx’s telegram decoder. A missing or unknown DPT does not supply a decoder. [xknxproject model][px-model] · [Combination logic][px-combine] · [HA project loader][ha-project] · [xknx address/DPT registry][registry]

**Verified — UI behavior.** HA uses project metadata for group-monitor labels, trigger data and entity suggestions. Entity selectors show group-address names, filter project addresses by accepted DPTs, and can derive the entity DPT from a selected project address when the selector allows it; manual entry remains available. Suggestions draw from existing entity patterns, functional blocks and building functions; the user reviews and creates entities rather than the upload creating them automatically. [HA: Project data][project-doc] · [Entity suggestions][suggestions] · [Group address selector][picker] · [Single address selector][single]

**Verified — separate parsed-data route, no ETS file required.** HA also documents `knx/set_knx_project` (administrator WebSocket command) and Python `homeassistant.components.knx.async_set_project(hass, project)`. They replace the whole project, not individual addresses. The payload must satisfy the installed xknxproject typed model and match its major/minor version; invalid data is rejected before storage. The WebSocket transport limits a message to 4 MiB. This input is not the file picker, and a bare GA list is not the documented payload. [HA: Providing project data][parsed] · [Validation and storage][ha-project] · [WebSocket command][ws] · [xknxproject model][px-model]

## Exporter scope options

- **Assumption — YAML snippets for explicitly selected roles.** Export a GA name as an initial entity name, choose the platform and address role explicitly, and map exact DPTs against a pinned HA schema. The examples below are verified source-level candidates, not a tested export. A command and feedback address must not be paired by DPT alone: e.g. a one-bit GA can be either a switch command or binary status, and a dimming light has distinct switching and brightness fields. [HA: Group addresses][ga] · [HA YAML schemas][schema] · [HA: Light][light]

  | KNXBench DPT | Verified mapping or limit at the pinned baseline |
  | --- | --- |
  | `9.001`, `5.001` | Straightforward when a GA’s role is known: `sensor.state_address` with `type: temperature` or `type: percent` respectively; a `number` uses a command `address` and the corresponding numeric type when writing is intended. [HA value types][values] · [HA YAML schemas][schema] |
  | `16.000`, `16.001` | `string` (ASCII) and `latin_1` respectively, for `text` or a read-only `sensor` according to the chosen role. [HA: Text][text] · [HA validators][validation] |
  | `1.001`, `17.001`, `18.001` | Not interchangeable scalar templates. `1.001` fits the fixed switch payload when the role is known. A scene-number GA (`17.001`) is not a drop-in replacement for the `scene` command GA (`18.001`), which uses a configured `scene_number`. [HA: Switch][switch] · [HA: Scene][scene] · [xknx DPT implementations][x-types] |
  | `28.001`, missing DPT, or an unregistered subtype | No clean automatic mapping: `28.001` has a KNXBench format codec but no registered xknx 4.1.1 transcoder; missing or unresolved exact types are not evidence for a main-type or string fallback. [KNXBench DPT audit](../spec-audits/2026-10-07-dpt-types.csv) · [xknx DPT implementations][x-types] · [xknx DPT lookup][x-dpt] |

  **Assumption — coverage should be an explicit allowlist.** These examples are not an exhaustive crosswalk. KNXBench’s main-type codec coverage and xknx’s registry are not interchangeable, and an xknx decoder does not establish a YAML entity mapping. A later exporter could report omissions rather than guessing a subtype, choosing a write role, or dropping auxiliary addresses silently. [KNXBench codec limits](../limitations/KL-061-dpt-codec-coverage.md) · [xknx DPT implementations][x-types] · [HA validators][validation]

- **Assumption — project metadata for UI discovery.** A version-specific xknxproject-shaped payload might preserve GA names and DPTs for picker/monitor use without fabricating a `.knxproj`. A GA-only source may be insufficient for useful entity suggestions, which need richer relationships. Open questions are the smallest *useful* valid payload, which topology/object data KNXBench can preserve, how to avoid overwriting an operator’s existing project unintentionally, and which HA versions to support. [HA parsed-data contract][parsed] · [xknxproject model][px-model] · [HA: Entity suggestions][suggestions]

- **Assumption — independent options, or both.** YAML delivers entity definitions; parsed project data delivers discovery and decoding metadata. Neither option needs to export credentials. Keep `.knxproj` export out of scope under [ADR-0028](../adr/0028-no-knxproj-export.md); any add-on is separate and remains subject to [KL-22](../limitations/KL-022-server-authentication-and-exposure.md). No option is selected here. A later change needs a real HA configuration test to establish accepted YAML/payloads, picker and decoder behavior, and the outcome for missing/unsupported DPTs before making compatibility claims. [HA: Basic configuration][basic] · [Project data][project-doc] · [KNX Secure][secure] · [WP-56](../open-work/WP-56-home-assistant-export.md)

[manifest]: https://github.com/home-assistant/core/blob/2026.12.2/homeassistant/components/knx/manifest.json
[basic]: https://www.home-assistant.io/integrations/knx/#basic-configuration
[ga]: https://www.home-assistant.io/integrations/knx/#group-addresses
[common]: https://www.home-assistant.io/integrations/knx/#common-entity-configuration-options
[light]: https://www.home-assistant.io/integrations/knx/#light
[text]: https://www.home-assistant.io/integrations/knx/#text
[switch]: https://www.home-assistant.io/integrations/knx/#switch
[scene]: https://www.home-assistant.io/integrations/knx/#scene
[values]: https://www.home-assistant.io/integrations/knx/#value-types
[secure]: https://www.home-assistant.io/integrations/knx/#knx-secure
[project-doc]: https://www.home-assistant.io/integrations/knx/#project-data
[parsed]: https://www.home-assistant.io/integrations/knx/#providing-project-data-from-another-program
[suggestions]: https://www.home-assistant.io/integrations/knx/#entity-suggestions
[expose]: https://www.home-assistant.io/integrations/knx/#entity-exposures
[trigger]: https://www.home-assistant.io/integrations/knx/#telegram-trigger
[schema]: https://github.com/home-assistant/core/blob/2026.12.2/homeassistant/components/knx/schema.py
[validation]: https://github.com/home-assistant/core/blob/2026.12.2/homeassistant/components/knx/validation.py
[ha-project]: https://github.com/home-assistant/core/blob/2026.12.2/homeassistant/components/knx/project.py
[ws]: https://github.com/home-assistant/core/blob/2026.12.2/homeassistant/components/knx/websocket.py#L263-L283
[x-dpt]: https://github.com/XKNX/xknx/blob/4.1.1/xknx/dpt/dpt.py#L213-L263
[x-types]: https://github.com/XKNX/xknx/blob/4.1.1/xknx/dpt/__init__.py
[registry]: https://github.com/XKNX/xknx/blob/4.1.1/xknx/core/group_address_dpt.py
[connection]: https://github.com/XKNX/xknx/blob/4.1.1/xknx/io/connection.py
[keyring]: https://github.com/XKNX/xknx/blob/4.1.1/xknx/secure/keyring.py
[px-readme]: https://github.com/XKNX/xknxproject/blob/3.12.0/README.md
[px-parser]: https://github.com/XKNX/xknxproject/blob/3.12.0/xknxproject/xknxproj.py
[px-model]: https://github.com/XKNX/xknxproject/blob/3.12.0/xknxproject/models/knxproject.py
[px-combine]: https://github.com/XKNX/xknxproject/blob/3.12.0/xknxproject/combination/combination.py
[upload]: https://github.com/XKNX/knx-frontend/blob/2026.12.3.95500/src/dialogs/knx-project-upload-dialog.ts
[picker]: https://github.com/XKNX/knx-frontend/blob/2026.12.3.95500/src/components/knx-group-address-selector.ts
[single]: https://github.com/XKNX/knx-frontend/blob/2026.12.3.95500/src/components/knx-single-address-selector.ts
