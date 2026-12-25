# ADR 0172: a checkout verb's usage names only that verb

- Date: 2026-12-25
- Decided by: Designer-Wuji while Bob was away, on Orc-Wuji #26903 (cli #26902, ACCEPT 06 case 7 red), taking Orc's
  recommendation.

## What changed in the spec
- **SPEC-checkouts.** In a checkout, every verb's answer prints its own usage forms and no other verb's, a usage
  refusal included. Only `ccwuji help` lists every verb.
- **ACCEPT 06 case 7.** A usage refusal counts as an answer. `ccwuji help` is not run in cases 1-6.

## Why
Case 7 failed because an answer in cases 1-6 printed a usage text that listed the zone verb. Removing the zone and
landing verbs early would break every caller still on them. They stay until removal (SPEC-separation event 3,
ADR 0161), and help keeps them in the group marked as leaving (ADR 0166). An answer to one verb has no reason to
list the others, so scoping usage to the verb run satisfies case 7 without removing anything early.

## Not chosen
- Taking the zone verb out of the usage list now. That is removal, which waits for every caller's cutover and
  Bob's date.
