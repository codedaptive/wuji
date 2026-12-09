# 0076: ACCEPT-4 counts the agent verbs

- Date: 2026-12-09
- Decided by: Bob, 2026-12-09, relayed by creator. Written by Designer-Wuji.
- Spec changed: ACCEPT/04-agent.md (the Done words' reading, check 4); ACCEPT/00-index.md (ACCEPT-4's row).

## Why
- **The Done words said "the six verbs"; there are seven.** ADR 0049 added `ccwuji absorb` as an agent verb, and
  SPEC-cli 01 lists status, save, need, join, resolve, undo and absorb. ACCEPT-4's check 4 failed any agent call
  naming a verb outside the six, so an agent that used absorb would fail the Done test.
- **Bob's ruling: "the agent verbs".** ACCEPT-4 keeps the Done words as quoted and says they now read as the agent
  verbs SPEC-cli 01 lists; check 4 counts those.
