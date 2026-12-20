# WP-42.5 slice 2: validate route and findings display

Date: 19 December 2026. Source candidate only; offline, no bus, gateway or device.

- `POST /api/devconf/validate` (strict and stateless; 256 KiB module/directory, 1 MiB document, 3 MiB body) returns findings by class and summary
  counts via `knx-devconf`; contract in [object directory](../contracts/object-directory.md).
- The device config panel lists findings (invalid, unresolved, warnings, resolved) for the stored
  document against a loaded module and optional directory file (de/en). Resolved rows name the key
  and binding path; diagnostics are listed first. Without a directory, otherwise admissible keys stay
  unresolved. Changing the stored profile or selected files invalidates old checks. The stored
  document is never rewritten.
- Tests: `http_devconf_validate.rs`, `validateClient.test.ts`, `DevconfFindings.test.tsx`,
  `DeviceConfigPanel.test.tsx`.

Remaining: group-address display from the project side, differential test against a firmware
validator. Package WP-42.5 stays open.
