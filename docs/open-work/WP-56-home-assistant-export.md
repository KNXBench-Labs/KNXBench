# WP-56 — Home Assistant export

Source: GitHub issue #156 (8 December 2026); owner accepted the idea on
8 December 2026.
Status: Scope proposed in [ADR-0194](../adr/0194-home-assistant-export-scope.md) (Proposed; YAML entity snippets first, allowlisted DPT mapping); no code yet.

[Research note](../research/2026-12-14-home-assistant-knx-export.md) recorded; scope decision and research independently reviewed docs-only (APPROVE WITH COMMENTS): [inputs review](../research/2026-12-18-wp53-wp54-wp56-inputs-review.md). ADR-0194 awaits owner acceptance.

## Task

Let KNXBench hand group addresses, names and DPTs to Home Assistant.

1. **Research note** in `docs/research/`: what Home Assistant's KNX integration
   and xknx accept (YAML/entity configuration; project upload expects
   `.knxproj`). Every claim carries its public source.
2. **Exporter** (only after the note): a one-way exporter behind the existing
   Parser → Model → Exporter layering. It writes Home Assistant configuration,
   never a `.knxproj` ([ADR-0028](../adr/0028-no-knxproj-export.md) is
   unaffected).
3. **Add-on (outside this repository):** a Home Assistant add-on around the
   `knxbench/knxbench-server` image would be a separate repository and needs no
   change here. It must follow the exposure limits of
   [KL-22](../limitations/KL-022-server-authentication-and-exposure.md): one shared password, no
   per-user rights, trusted LAN or VPN only.

## Done when

The research note is published with sources, the exporter scope is decided
(own ADR if needed) and any shipped export is tested against a real Home
Assistant configuration. No claim of Home Assistant "compatibility" beyond what
that test shows.

## References

Issue #156 · [ADR-0028](../adr/0028-no-knxproj-export.md) ·
[KL-22](../limitations/KL-022-server-authentication-and-exposure.md)
