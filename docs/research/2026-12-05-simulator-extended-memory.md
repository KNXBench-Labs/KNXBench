# Simulator extended-memory services

The simulator supports `A_MemoryExtended_Write` / `WriteResponse` (APCI
`0x1FB` / `0x1FC`) and `A_MemoryExtended_Read` / `ReadResponse` (`0x1FD` /
`0x1FE`) per the clauses below, tested by unit and UDP loopback-tunnel tests.
This is simulator-only: no KNX bus access, physical-device verification or
engineering-tool compatibility is claimed. No programming/download admission
or production commissioning service is changed.

## Source and wire layout

Source: **03_03_07 Application Layer v02.01.01 AS.pdf**, KNX Standard v3.0.0,
retrieved from the authorised local specification library using `pdftotext
-layout`. Printed footers were checked against individual PDF pages.

- APCI bit patterns: application-layer APCI table, printed page 9.
- Read: §3.4.9.1, Figure 66, printed page 97; response/error handling on
  page 98; §3.4.9.1.1, Table 3, pages 99–100; Figure 68, page 101.
- Write: §3.4.9.2, Figure 69, page 101; Figure 70, page 102;
  §3.4.9.2.1, Table 4, pages 104–106; Figure 71, page 106.

Requests carry a one-octet count and a big-endian 24-bit start address, followed
by the data for Write. Legal transfers contain 1–250 octets. Responses carry
**Return Code + 24-bit address**, not a count field. Read success (`00h`) adds
the requested data; read errors end with the address (Figure 68). Write success
(`00h`) ends with the address; the codec also preserves the two confirmation
CRC octets of `01h` (Figure 71), but the simulator emits plain `00h` success.
Write responses do not depend on Verify Mode.

The simulator shares its sparse byte memory with the older memory services.
Writes validate the entire range before mutation; a range beyond `FFFFFFh`
gets `FDh` (`E_ADDRESS_VOID`). An access-protected range or insufficient write
authorisation gets `FCh` (`E_ACCESS_DENIED`). Counts above 250 or beyond the
configured maximum APDU length minus four get `F4h`
(`E_LENGTH_EXCEEDS_MAX_APDU_LENGTH`). A zero count is invalid; the simulator
chooses the tables' generic `FFh` (`E_ERROR`), because the inspected clauses do
not assign a specific Return Code to zero. Malformed count/data-length pairs
remain raw `Other` services rather than being partially written. Reserved
Return Codes are not interpreted as new capabilities.

## Running the simulator

```sh
cargo run -p knx-net --example simulator_gateway -- \
  --advertise 127.0.0.1:3671 --device 1.1.20 --max-apdu 254 --memory-fill FF
```

`--memory-fill HEX` accepts one hexadecimal octet (`FF`, `ff`, `0xFF`, or a
single digit); default **00** preserves the previous zero-fill behaviour.
Unwritten memory reads return this byte for `A_Memory`, `A_UserMemory` and
`A_MemoryExtended`; written/preset bytes take precedence. This is a configurable
test assumption, not a rule for erased memory in physical devices. `--help`
documents the option and existing flags remain available. The existing default
`--max-apdu 15` remains unchanged; use 254 for transfers up to 250 octets.

## Executable evidence and boundaries

- `cemi/memory_extended_tests.rs`: independently assembled wire vectors, all
  four APCIs, 24-bit addresses, response layouts, malformed frames and encoder
  bounds.
- `commissioning/simulator/memory_extended_tests.rs`: 250-octet write/read,
  default/configured fill, protection, authorisation, invalid counts, maximum
  APDU limits and the top of the address space, including no partial write.
- `commissioning/simulator_gateway/tests.rs`: actual UDP tunnel requests,
  confirmations and responses through both codec directions, extended frames,
  fill after written bytes, zero-count errors and address-overflow errors.
- The example's tests check valid and invalid `--memory-fill` values.

This adds no CRC computation, secure-session model, device-specific memory map,
nonvolatile storage or timing model. Existing deliberate memory fault-injection
options remain test knobs. These tests do not establish any broader device or
application download compatibility.
