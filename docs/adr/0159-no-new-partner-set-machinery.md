# ADR 0159: no new partner-set machinery; PartnerFirst leaves the spec

- Date: 2026-12-25
- Decided by: Designer-Wuji under Bob's scope (creator #26310, ADR 0158) and the designer's acknowledgement to Bob
  (#26473) that partner sets are the team's workflow built into Wuji. Orc stopped the partner-first code (#26501).
- Written by: Designer-Wuji.

## What changed in the spec
- **SPEC-join and SPEC-cli 03.** The PartnerFirst answer of ADR 0157 (item 5 of creator's disposition #26281) is
  removed before it was built. A set member whose own commits edit a file its partner also changes pauses again on
  each join until the partner's work is on its zone, as built before ADR 0157. The spec says so and adds nothing.
- **SPEC-cli 06.** CheckedOut's owner and next for two or more paths, as cli built them (#26474).
- **SPEC-api.** recover_fold is listed with LogMemory's shared functions in wuji-types: a move of oplog's two copies,
  not new behaviour.

## Why
Partner sets serve a team's landing workflow, which Bob's scope leaves to Dan. Making them refuse in one more case
adds to the part of Wuji that leaves it. ADR 0157's other two items (the attached-checkout refusal and the measure
error's entry) are version-control fixes and stand.
