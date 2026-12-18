# WP-54 — FT1.2 serial transport (research only)

Origin: owner decision 30 November 2026 (WP-26 remainder). Status: research exit satisfied by [2026-12-18-ft12-findings.md](../research/2026-12-18-ft12-findings.md) (verified facts plus what needs hardware), independently reviewed docs-only (APPROVE WITH COMMENTS): [inputs review](../research/2026-12-18-wp53-wp54-wp56-inputs-review.md); awaiting owner Go for an implementation WP. UI still shows FT1.2 as unsupported. **Research only: no code and no support claim until the owner gives a Go.**

## Question

Should KNXBench support FT1.2 (the character-oriented serial link used by some bus-coupling-unit and gateway serial interfaces) next to the transparent TP-UART mode? FT1.2 is a different protocol from TP-UART and must not be inferred from it.

## Research to do (docs/research/)

Source register and findings: [2026-11-30-ft12-sources.md](../research/2026-11-30-ft12-sources.md). Needed before any design:

- Frame types, control-byte/frame-count rules, reset handling, acknowledgement and timeout behaviour, from a primary source.
- Serial parameters and how an adapter is switched into FT1.2 mode, and what the layers above FT1.2 carry (EMI vs. vendor protocols).
- How FT1.2 would plug into the existing serial transport boundary without touching the TP-UART client.

## Exit

A research note stating verified facts and hardware needs; implementation only after a separate owner Go with a simulator-first plan. No vendor contact.
