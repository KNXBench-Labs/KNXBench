# System B: `Priority="High"` written as normal (`01b`)

Status: inference, disclosed as `image::SYSTEMB_HIGH_IS_NORMAL`. Not hardware-verified.

## Question

A System-B (`07B0h`) program can give a `ComObject` `Priority="High"`. The
image builder refused it (§19.18 refuses `High` for `070nh`). The MDT
AKH-0600.03 (`M-0083_A-013C-34-17A7`) has one such object, 247 "Fault",
always active, so no download of that product was possible.

## Evidence

- `[D]` *Resources* §4.18.3.1.2.1 and the Data Link Layer frame priority
  name four codes: `00b` system, `10b` urgent (alarm), `01b` normal, `11b`
  low. `Low` and `Alert` already map to `11b` and `10b` (§19.18); of the two
  remaining codes, `00b` is reserved for system management, which leaves
  `01b` for the product's `High`.
- §19.18's contradiction comes from `070nh` base images, which carry `High`
  objects as `00b`, `10b` or `11b`. A System-B program has no object-table
  base image: the builder generates the table, so that
  contradiction has no System-B counterpart.
- `[V]` Read-only on one AKH-0600.03 as delivered (factory application
  `013C` version `02h`): object 247's descriptor is `DF00h`, priority `11b`.
  Almost every descriptor of that factory table is alike, so it reflects the
  factory application, not the product's `High`; it neither supports nor
  contradicts `01b`.

## Decision

System B writes `High` as `01b` and discloses the inference. `070nh` and
the legacy families keep refusing `High`. The priority only affects bus
arbitration of the object's own telegrams; a wrong reading would not change
what the device does with the object.

## Open

Confirm against an image written by another tool for a System-B `High`
object.
