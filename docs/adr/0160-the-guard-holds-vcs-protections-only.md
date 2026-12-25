# ADR 0160: standalone Wuji, contract C2: the guard holds VCS protections only

- Date: 2026-12-25
- Decided by: Bob's scope through creator #26310 and Director #26479 ("distinguish VCS protections from external
  policy"), under ADR 0158.
- Written by: Designer-Wuji.

## What changed in the spec
- **SPEC-land 06** opens with what the guard protects and what is policy. The guard's whole decision is VCS
  protection: a guarded branch moves only under a Wuji op whose intent lists that exact move; symbolic values are
  refused; an evidence record is created only by Wuji's op and never moved; a pack of the refs passes. The op log
  still refuses backward moves of the origin and protected branches.
- The guard judges no evidence rule and reads no config.json. guard_decide_with_evidence, guard_decide_with_hotfix,
  read_guard_evidence (and its LandOps row) and OriginEvidence go; the guard-hook calls read_guard_packs and
  guard_decide_with_packs only, and loses its config.json exit.
- **SPEC-land 10, SPEC-api, SPEC-cli 06** follow: evidence is policy, checked by land, publish and publish-hotfix
  before their ops, as before, and by nothing else.

## Why
The evidence lines made the guard refuse a Wuji op's own forward move of the origin branch unless a publish rule
held, so any verb but publish, a checkout's join into its parent included (ADR 0158), was blocked by a landing
policy. Every move outside Wuji is already refused by the intent rule, so the evidence lines guarded only Wuji's own
ops: policy, not protection.

## What did not change
land, publish and publish-hotfix check their evidence rule as before (SPEC-land 10). Evidence records keep their
write-once protection. Which landing verbs stay in Wuji is a later contract's.
