# WP-42.5 slice 2: validate route and findings display

Date: 19 December 2026. Source candidate only; offline, no bus, gateway or device.

- `POST /api/devconf/validate` (strict, stateless, 1 MiB caps) returns findings by class and summary
  counts via `knx-devconf`; contract in [object directory](../contracts/object-directory.md).
- The device config panel lists findings (invalid, unresolved, warnings, resolved) for the stored
  document against a loaded module and optional directory file (de/en). Missing directory: all keys
  unresolved; the stored document is never rewritten.
- Tests: `http_devconf_validate.rs` (7), `validateClient.test.ts`, `DevconfFindings.test.tsx`.

Remaining: group-address display from the project side, differential test against a firmware
validator. Package WP-42.5 stays open.
