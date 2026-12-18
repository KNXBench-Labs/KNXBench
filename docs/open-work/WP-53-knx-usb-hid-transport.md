# WP-53 — KNX USB HID transport (research only)

Origin: owner decision 30 November 2026 (WP-26 remainder). Status: research exit satisfied by [2026-12-18-knx-usb-hid-findings.md](../research/2026-12-18-knx-usb-hid-findings.md) (verified facts plus what needs hardware), independently reviewed docs-only (CHANGES REQUESTED, corrected in place): [inputs review](../research/2026-12-18-wp53-wp54-wp56-inputs-review.md); awaiting owner Go for an implementation WP. UI still shows USB HID as unsupported. **Research only: no code and no support claim until the owner gives a Go.**

## Question

Can KNXBench talk to a KNX USB interface (HID class) as a transport next to KNXnet/IP and TP-UART serial? No HID adapter is available; there is no vendor contact.

## Research to do (docs/research/)

Source register and findings: [2026-11-30-knx-usb-hid-sources.md](../research/2026-11-30-knx-usb-hid-sources.md). Needed before any design:

- HID report framing, report size limits and the KNX USB transfer protocol header, from the KNX specification or equivalent primary sources.
- Device discovery on Linux (hidraw, permissions, udev) and how it differs from the passive USB-serial listing.
- The embedded EMI frame forms and which services a bus-monitor/scan transport needs.
- Licence of every reference implementation consulted (clean-room rule: facts and frame layouts only, no copied code).

## Exit

A decision record (ADR or research note) stating what is verified and what needs hardware; then a separate owner Go for an implementation WP with a simulator-first plan. Until then the UI keeps showing USB HID as unsupported.
