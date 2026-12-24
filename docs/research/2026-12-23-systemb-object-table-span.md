# System B: object table length

Status: inference, disclosed as `systemb-object-table-span`. One device needs it; one accepts both.

## Question

How many entries does a System-B (`07B0h`) group object table hold: up to the
highest *active* object, or up to the program's highest object number?

## Evidence

All three devices have mask `07B0h`. Synthetic regression test:
`systemb_image::the_object_table_spans_inactive_static_and_module_objects`.

- **MDT AKS-0416.04S** (`M-0083_A-0400-10-E29A`): with a table up to the
  highest active object (98 entries), every write read back correct, but the
  parameter load object ended in *Error* (`03h`). Spanned to 528, the
  program's highest `ComObject` number: all five load objects *Loaded*, the
  relay switches. The device's own layout reserves exactly 2 + 2 × 528 octets
  between object table and parameters.
- **MDT AKH-0600.03** (`M-0083_A-013C-34-17A7`): the device's layout reserves
  exactly 2 + 2 × 302 octets for the object table (and 302 entries for the
  address and association tables); 302 is its program's highest object
  number. Downloaded with the span: all *Loaded*.
- **Gira 5171** (`M-0008_A-1161-23-518D`): accepts a table cut at the highest
  active object and the spanned one (454 entries).

## Decision

The table spans object 1 to the program's highest object number (static
`Number`s and `BaseNumber` + local `Number` over every module instance,
active or not); unused objects get zero descriptors.

## Open

Neither the standard nor ETS behaviour was checked; no other manufacturer's
device has been tried. Promote to a rule only with such evidence.
