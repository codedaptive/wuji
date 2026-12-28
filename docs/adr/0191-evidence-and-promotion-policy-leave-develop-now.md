# ADR 0191: evidence and promotion policy leave develop now

- Date: 2026-12-27
- Decided by: Bob, "Shared promotion policy" (moot bf2263f5, approved 2026-12-27), relayed by creator #30695 and
  Director-Wuji #30696. Written by Designer-Wuji while Bob was away.

## What changed in the spec
- **SPEC-separation** (v0.2) gains "Evidence and promotion policy leave develop now". The evidence row of "What
  leaves" no longer waits for every caller's cutover. Its verbs, the config keys `evidence` and `hotfix`, every
  check of the rule in land, publish and publish-hotfix, and evidence's transport between repositories leave
  develop in one set. Event 3 names this as its one exception.
- "Promotion policy" is defined as that rule, the only rule Wuji judges before a branch advances. The verbs land,
  publish, publish-hotfix and promote stay as moves of branches until removal.
- The guard's refusal of moves under `refs/wuji/evidence/` stays, so the records already written stand as written.
- The per-file text (second change, Orc #30711):
  - SPEC-land 10 now says what is gone and what stays. 03, 04 and 11 drop the rule argument, the Checked wrappers
    and the evidence transport. 06's record rule now refuses every line on an evidence ref except a pack's, a
    creation included, since no Wuji op writes one.
  - SPEC-land 00, 12, 13 and 14, SPEC-checkouts and SPEC-api lose their evidence names.
  - SPEC-cli 01: the `evidence` key is accepted with any value, ignored, and kept as read on a rewrite; init's
    `--require-*` options go. SPEC-cli 06: the evidence verbs and answers go. SPEC-cli 08 and SPEC-cli 05/10 lose
    their evidence words.
- **What of the record's format stays:** only wuji-types' `EVIDENCE_PREFIX`, which the guard's and undo's refusals
  read. The name rule, the record codec and the rest go.
- **Correction:** the incoming commit ref that carries the commit itself into a guarded origin on this machine stays
  with publish and publish-hotfix until removal. Only evidence refs under `refs/wuji/incoming/` and
  `refs/wuji/fetched/evidence/` leave.

## Why
- Bob's sequence gives promotion policy to ccwkolib: it evaluates a repository's policy from the caller's results,
  and Wuji never interprets a result. A rule Wuji still judged would be a second evaluator, which the sequence
  forbids ("no parallel proof store").
- Callers are protected by their pinned binaries, not by keeping the code on develop. Bob: "Keep the working binary
  available to existing callers while removing workflow policy on the development line. Do not deploy a breaking
  build to a caller still using those commands."
- Bob closed the paused branch-specific evidence proposal without merging it. A per-branch rule would have deepened
  the very policy that is leaving.

## Not chosen
- **Waiting for C5.** Removal after every cutover is what SPEC-separation said. Bob's sequence takes policy off
  develop first, and the installed path stays the callers' protection.
- **Removing land, publish, publish-hotfix and promote now.** Bob's instruction is the policy. The verbs' moves are
  C5's, after the callers cut over.
- **Deleting the evidence refs or dropping their guard protection.** Bob: no deletion of existing repository
  records. ADR 0141 already authorizes no data deletion.
