# KNX USB HID transport: verified findings (18 December 2026)

**2026-12-18 · WP-53 · Research only.** “Verified” means checked against the public source cited (URL + section), read on this date. No KNX USB HID hardware was attached; nothing here was exercised against a real device or bus. This note extends the source register [2026-11-30-knx-usb-hid-sources.md](2026-11-30-knx-usb-hid-sources.md) and satisfies the WP-53 research exit for [WP-53](../open-work/WP-53-knx-usb-hid-transport.md). Clean-room rule applied to Calimero and the other open-source implementations cited below: only facts and frame layouts are recorded, no code is copied. No support claim is made; the UI keeps showing USB HID as unsupported.

## 1. HID report framing and size limits (generic USB HID)

- **Verified.** USB HID transactions are limited to 8 bytes (low-speed) or 64 bytes (high-speed) per USB frame; a report (= transfer) is one or more transactions and is the meaningful data unit (Input/Output/Feature). [USB-IF HID 1.11 §5.6][usb-hid]
- **Verified.** Only Input reports are sent on the Interrupt IN pipe; Feature and Output reports are initiated by the host via the Control pipe (GET_REPORT/SET_REPORT) or an optional Interrupt OUT pipe. If the report descriptor declares Report IDs, every transfer starts with a 1-byte Report ID prefix; without Report IDs there is exactly one report structure of each type and no prefix byte. [USB-IF HID 1.11 §5.6, §8.1][usb-hid]
- **Verified.** A HID interface declares class code 3 at interface level; the required endpoint is Interrupt IN, Interrupt OUT is optional; reports larger than one packet are split across transactions. [USB-IF HID 1.11 §5.6, §8.4][usb-hid] (packet-splitting statement cross-checked against the HID 1.11 text quoted in [Silicon Labs USB HID overview][slabs-hid])

## 2. KNX USB report and transfer-protocol layout

- **Verified (secondary + independent implementations).** A KNX USB interface is a HID-class device using interrupt transfers for both directions; KNX HID reports are 64 octets long and use report ID `0x01`. [KSC 2005 paper, §2 “Device properties”][ksc-paper] · [KNXer.net article, “HID report structure”][knxer]
- **Verified (independent implementations agree; vendor example matches).** The 64-byte report layout is: byte 0 = Report ID (`0x01`), byte 1 = PacketInfo (high nibble = sequence number 1..5, low 3 bits = packet type: Start=1, End=2, Partial=4), byte 2 = data length of this packet; the remainder is the KNX USB Transfer Protocol Body. Max payload per start packet 52 bytes, per partial packet 61 bytes, so one body spans at most 5 reports (52 + 4×61 = 296 bytes, enough for a cEMI extended frame). [Calimero HidReport.java / HidReportHeader.java][calimero-hid] · [thelsing/knx usb_tunnel_interface.cpp][thelsing-usb]
- **Verified (independent implementations agree; vendor example matches).** Only the first (Start) packet carries the 8-byte KNX USB Transfer Protocol Header: Protocol Version `0x00`, Header Length `0x08`, Body Length (2 bytes, big-endian), Protocol ID (0x01 = KNX tunneling, 0x0F = Bus Access Server feature), EMI/Service ID (for tunneling: 1=EMI1, 2=EMI2, 3=cEMI), Manufacturer Code (2 bytes, 0x0000 for spec-compliant frames). Partial packets carry only body bytes. [Calimero TransferProtocolHeader.java][calimero-tph] · [thelsing/knx usb_tunnel_interface.cpp][thelsing-usb] · [Weinzierl BAOS V2 §5, Figure 8][weinzierl-baos] (example body `00 08 00 06 01 03 00 00 F0 01 00 01 00 01` = version 00, header len 08, body len 6, protocol 01, EMI 03 (cEMI), manufacturer 0000, then BAOS service `F0 01 …`)
- **Verified (vendor doc).** BAOS over USB is “in-line with the USB specification of KNX”: HID reports of 64 bytes, report ID = 1, longer messages split into several reports; the KNX HID report body contains the KNX USB Transfer Protocol Header followed by the payload. [Weinzierl BAOS V2 §2 “Encapsulation” and §5][weinzierl-baos]
- **Verified (vendor product page).** A current KNX USB interface (e.g. Weinzierl 312.1) communicates with “cEMI telegram coding according to the KNX specification” and needs no specific USB driver thanks to the HID profile. [Weinzierl KNX USB Interface 312.1][weinzierl-312]
- **Verified (open implementation).** The KNX HID report descriptor uses vendor usage pages 0xFFA0/0xFFA1, Report ID 1, Report Count 63 × 8-bit (i.e. 63 data bytes after the report ID). [thelsing/knx usb_tunnel_interface.cpp][thelsing-usb] · [KSC 2005 paper, §3 (usage codes 0xFFA10003/04 input, 0xFFA10005/06 output)][ksc-paper]
- **Verified (vendor doc).** Bus Access Server device features queryable over protocol ID 0x0F with feature IDs 1..5: Supported EMI types, Host Device Descriptor Type 0, Bus connection status, KNX manufacturer code, Active EMI type (settable). [KNXer.net, “BUS Access Server”][knxer] · [Calimero HidReport.java BusAccessServerFeature][calimero-hid]

## 3. Linux hidraw discovery, permissions, udev

- **Verified.** Linux exposes raw HID devices as `/dev/hidraw*` nodes; reports are passed unmodified (no HID parser), which is exactly what a KNX USB client needs since it builds reports manually. [kernel hidraw.rst, intro][hidraw]
- **Verified.** hidraw uses a dynamic major; udev creates the nodes (typically `/dev/hidrawN`, location distribution-dependent); applications should locate devices via libudev, and can identify them through `HIDIOCGRAWINFO` (bus type, VID, PID), `HIDIOCGRAWNAME`, `HIDIOCGRAWPHYS`. [kernel hidraw.rst, intro + ioctl section][hidraw]
- **Verified.** `read()` returns reports from the INTERRUPT IN endpoint; for numbered reports the first byte is the report number. `write()` sends a report on the INTERRUPT OUT endpoint if present, otherwise via SET_REPORT on the control endpoint; the first byte of the write buffer is the report number (0 if unnumbered). [kernel hidraw.rst, read()/write()][hidraw]
- **Verified.** Default node permissions are root-only (`crw------- root root`) unless a udev rule grants access; the standard patterns are `KERNEL=="hidraw*", SUBSYSTEM=="hidraw", MODE="0660", GROUP="plugdev"` or, on systemd, `TAG+="uaccess"` (dynamic ACL for the physically logged-in user); hidapi ships a sample rule matching VID/PID with `TAG+="uaccess"`. This differs from the USB-serial listing, which is a passive `/dev/ttyUSB*`/ttyACM scan plus permission via the `dialout` group. [systemd issue #38991][systemd-udev] · [hidapi 69-hid.rules][hidapi-rules] · [kernel hidraw.rst][hidraw]

## 4. Embedded EMI/cEMI frame forms for a bus-monitor/scan transport

- **Verified (open implementations; consistent across three independent stacks).** With protocol ID 0x01 (KNX tunneling), the body is an EMI frame whose first byte is the message code; EMI ID 3 selects cEMI. cEMI L_Data message codes: L_Data.req `0x11`, L_Data.ind `0x29`, L_Data.con `0x2E`; L_Busmon.ind `0x2B` (bus monitor); L_Raw.req/ind/con `0x10`/`0x2D`/`0x2F`; L_PollData.req `0x13`, L_PollData.con `0x25`; management M_Reset.ind/req `0xF0`/`0xF1`. [go-knx cemi package][goknx-cemi] · [knx-go cemi][knxgo-cemi] · [Calimero UsbConnection.java][calimero-usb]
- **Verified (open implementations).** A cEMI frame is: Message Code (1) + Additional Info Length (1) + additional info + Control Field 1 + Control Field 2 + Source Address (2) + Destination Address (2) + NPDU Data Length (1) + TPDU/APDU (n); Control Field 1 bit 7 = frame type (1 = standard, 0 = extended), bit 5 = repeat flag, bit 4 = system broadcast; Control Field 2 bit 7 = destination address type (0 = individual, 1 = group), bits 6–4 = hop count, bits 3–0 = extended frame format (0 = standard). [thelsing/knx cemi_frame.cpp header comment][thelsing-cemi] · [xknx cemi_frame.py][xknx-cemi]
- **Verified (vendor doc).** cEMI communication-mode support is advertised as a 16-bit mask (bit 0 = link layer mode, bit 1 = link layer bus monitor mode, bit 3 = local transport layer mode); switching to bus monitor mode is done through the cEMI Server object / communication mode property. [Weinzierl BAOS User’s Guide, cEMI Server Object (item 64)][weinzierl-usersguide]
- **Assumption (needs hardware).** Which of these a given USB interface actually delivers in practice (cEMI only vs EMI1/EMI2, bus-monitor mode support, max extended-frame length) is reported by the device via the Bus Access Server feature responses (Supported EMI types, Host Device Descriptor Type 0) and can only be confirmed against real hardware. [KNXer.net][knxer] · [Calimero HidReport.java][calimero-hid]

## 5. What remains unverified / needs hardware or licensed access

- **Unverified — licence-gated primary source.** The KNX Standard volumes that define this natively (Volume 9/3 “Standardised Components – Couplers”, incl. the USB/HID part, referenced as `09_3couplers…AS`; and Volume 3/6/3 EMI_IMI for cEMI) are distributed via MyKNX: a public v3.0.0 exists in the MyKNX shop at €0.00 but requires a (free) MyKNX account; the latest version is member-only. No account was used here, so the KNX Standard text itself was **not** read; every KNX-specific fact above comes from the public secondary/implementation sources cited. [MyKNX shop][myknx-shop] · [KNX support: KNX specifications][knx-support] · [KNXer.net (points to 9_3 couplers doc)][knxer]
- **Needs hardware.** Real VID/PID enumeration of KNX USB interfaces, actual report descriptor of shipping devices, Supported EMI Type / Active EMI Type feature responses, behaviour of multi-report bodies on real firmware, bus-monitor (L_Busmon.ind) availability over USB, and throughput/latency of the 64-byte interrupt reports. No HID adapter is available in this environment.
- **Needs hardware / live bus.** That a scan/monitor transport built on L_Busmon.ind over USB cEMI actually observes TP1 telegrams correctly, including extended frames, and how it compares to the KNXnet/IP bus-monitor path already researched in [docs/research/knxnet-ip-and-bus](knxnet-ip-and-bus.md).

[usb-hid]: https://www.usb.org/sites/default/files/hid1_11.pdf
[slabs-hid]: https://docs.silabs.com/protocol-usb/latest/protocol-usb-hid
[ksc-paper]: https://www.cs.hs-rm.de/~werntges/proj/knxusb/KSC2005-Paper_final.pdf
[knxer]: http://knxer.net/?p=170
[calimero-hid]: https://github.com/calimero-project/calimero-core/blob/master/src/main/java/tuwien/auto/calimero/serial/usb/HidReport.java
[calimero-tph]: https://github.com/calimero-project/calimero-core/blob/master/src/main/java/tuwien/auto/calimero/serial/usb/TransferProtocolHeader.java
[calimero-usb]: https://github.com/calimero-project/calimero-core/blob/master/src/main/java/tuwien/auto/calimero/serial/usb/UsbConnection.java
[thelsing-usb]: https://github.com/thelsing/knx/blob/master/src/knx/usb_tunnel_interface.cpp
[thelsing-cemi]: https://knx.readthedocs.io/en/latest/api/program_listing_file_src_knx_cemi_frame.cpp.html
[weinzierl-baos]: https://weinzierl.de/images/download/documents/baos/weinzierl-knx-baos-binaryprotocol-v2.pdf
[weinzierl-312]: https://weinzierl.de/en/products/knx-usb-interface-312-1/
[weinzierl-usersguide]: https://weinzierl.de/images/download/documents/baos/weinzierl_knx_baos_users_guide.pdf
[hidraw]: https://raw.githubusercontent.com/torvalds/linux/master/Documentation/hid/hidraw.rst
[systemd-udev]: https://github.com/systemd/systemd/issues/38991
[hidapi-rules]: https://github.com/libusb/hidapi/blob/master/udev/69-hid.rules
[goknx-cemi]: https://pkg.go.dev/github.com/otfabric/go-knx/cemi
[knxgo-cemi]: https://pkg.go.dev/github.com/vapourismo/knx-go/knx/cemi
[xknx-cemi]: https://github.com/XKNX/xknx/blob/main/xknx/cemi/cemi_frame.py
[myknx-shop]: https://my.knx.org/shop?product_type_category=knx-specifications
[knx-support]: https://support.knx.org/hc/en-us/articles/360004636240-KNX-specifications-list-of-volumes-parts-chapters-related-to-E-Mode
