# ADR 0196: Static module instances are created from the program

Date: 2026-12-22
Status: Proposed
Session: static module instances

## Context

[ADR-0189](0189-accepted-wp07-mapping-is-the-module-instance-authority.md) makes
the imported `ModuleInstance` the only authority for module-scoped keys. A
device added in KNXBench has no imported instances, so a parameter that
activates module objects was refused. A verified case: MDT AKS-0416.04S
(`M-0083_A-0400-10-E29A`) puts every channel in a static `Module` directly in
`Dynamic`, without `Repeat`, with literal arguments (channel A: ParamOffsBase
52, ObjNumberBase 25). Choosing the device type (P-90) activates them.

Verified (product file): module `ComObject`s declare `BaseNumber` (an argument
id) and a local `Number`. Verified (device, read only): with P-90 = 4 the
generated object table types (ASAPs 1, 4–9, 16, 25, 31, 32, 35, …, 98) match the
factory table of an AKS-0416.04S. Assumed: Project Schema 23 §1.2.5.18 names a
static module's one instance `<Module RefId>_MI-1`.

How the device check was done (2026-12-22, authorized by the device's owner):
one AKS-0416.04S still holding its factory application (only its
individual address had been set) on a table-top test bench, no installation
attached, reached over a KNXnet/IP tunnel. Read only: `A_PropertyValue_Read`
of the object table's load object (PID 7 table reference, PID 27 memory
control block), then `A_Memory_Read` of the table it points to. The table
it was compared with came from a local System-B image build, which is not
part of this change.

## Decision

When an edit activates a module object and the program-side `Module/@Id`
resolves to no instance (`NoMatch`), carries no `MI-` counter and is not
nested, the server creates one instance: source `<Module/@Id without program
prefix>`, `instance_ets_id` `<source>_MI-1`, the scope's literal arguments.
`Command::AddModuleInstances` (inverse `RemoveAddedModuleInstances`, refused
while an object names the instance) runs in the same batch as the parameter
edit and `AddComObjects`. Every other owner outcome still refuses.

A module object's number is its bound `BaseNumber` argument plus its local
`Number` (`module_object_number`); the created `ComObjectInstance` stores that
absolute number. Download images still refuse module objects; admitting them
is a separate decision per layout.

## Alternatives considered

- Keep the refusal: every MDT actuator stays unusable without an ETS import.
- Synthesize instances at import or device creation for every static module:
  creates objects for channels the parameters never activate.
- Store local numbers and translate at download time: two objects of one
  device share a number, and links group by number.

## Consequences

- Static modules work without an ETS import; `Repeat` and nested modules still
  refuse by name.
- The `_MI-1` naming is not verified against an ETS export; an ETS round trip
  of a project edited this way is unverified.
- Download images still refuse module objects, so such a device can be
  configured and linked but not yet downloaded.
