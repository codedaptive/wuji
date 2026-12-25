# ADR 0164: who owns what after the separation

- Date: 2026-12-25
- Decided by: creator #26645, with the agreement of Ccwkolib's Director and Designer and of Director-Wuji #26634,
  under Bob's scope through creator #26310. Written by Designer-Wuji while Bob was away.

## What changed in the spec
- **SPEC-separation** gains "Who owns what". Wuji owns version control. Dan owns workflow policy and its execution.
  Ccwkolib owns work-order state (work orders, their relationships, their verified outcomes), with no Git types and
  no sparse checkouts. The Wuji code behind the rows that leave is reference material for that state, not a
  transfer of behaviour.
- **SPEC-separation, release lines.** add-release and releases are undecided. They stay in Wuji until Bob rules,
  so ADR 0161's listing of them as leaving does not hold.

## Why
Designer-Wuji's note to the new library (#26624) named Wuji's leaving modules as if their behaviour moved to
ccwkolib. Director-Wuji corrected it (#26634): workflow stays in Dan, and the library takes state only.
