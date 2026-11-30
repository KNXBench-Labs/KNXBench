# KNX USB HID: source register (30 November 2026)

Status: **source register, nothing verified yet.** Only search-result snippets were seen; no document below has been read in full. No protocol fact from it may be implemented or claimed.

Candidate primary or near-primary sources to read for [WP-53](../open-work/WP-53-knx-usb-hid-transport.md):

| Source | Use | Caveat |
| --- | --- | --- |
| KNX Standard, USB data-link part (KNX Association) | HID report framing and transfer-protocol header | Access and licence terms to check; no vendor contact |
| USB-IF HID class specification | Report and descriptor mechanics | Generic HID, not KNX |
| Linux kernel hidraw documentation | Device access and permissions | Platform behaviour |
| Calimero (open-source KNX stack) USB code and documentation | Cross-check of frame layout | Licence copyleft: read for facts only, never copy code |
| Published paper "Accessing KNX devices using USB/KNX interfaces" | Secondary description: reports up to 64 octets, a KNX HID report header | Secondary source; verify against the standard |
| Weinzierl BAOS protocol document | States BAOS over USB uses HID reports | Vendor protocol, not the KNX USB interface itself |

Next step: read the primary sources, record verified facts with quoted section references, then move them into a decision record.
