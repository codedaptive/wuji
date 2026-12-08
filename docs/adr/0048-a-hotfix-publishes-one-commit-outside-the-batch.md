# 0048: a hotfix publishes one commit outside the batch

- Date: 2026-12-07
- Decided by: Bob, 2026-12-07, through creator: each gap in codeteam's move from jj is built first (ADR 0047). This
  is the fifth gap. codeteam's hotfix lane publishes one fix commit straight onto its base, outside any batch and
  waiting for none, while a batch in flight stays as it is. Written by Designer-Mortar while Bob is away; the forms
  below are the designer's.
- Spec changed:
  - SPEC-land 11 (new): publish_hotfix_checked and after_hotfix. SPEC-land 00: its row.
  - SPEC-land 10: the rule's optional `hotfix` list, read as its own HotfixRule.
  - SPEC-land 06: guard_decide_with_hotfix, beside guard_decide_with_evidence.
  - SPEC-cli 01: the config's `hotfix` list and `--require-hotfix`; publish-hotfix among the landing verbs.
  - SPEC-cli 06: `ccwuji publish-hotfix <commit> [--no-push]`, and `ccwuji after-publish --move <zone>...` with no
    published zone. SPEC-cli 08: their help rows.

## Why
- Before this, Wuji moved origin only by publishing integration, its guard refused any other move, and a land during
  a batch joined that batch. A fix could not reach origin without waiting for the batch.
- **Its own evidence, from the config.** Which evidence a hotfix needs is the team's, so the names are a config list
  like land's and publish's, and Wuji needs no name of its own. Without the list a hotfix is refused, as land and
  publish are without a rule. The list is its own type, so EvidenceRule and every caller that builds it stay as
  they are.
- **On origin's tip only.** The commit's one parent must be the local origin's tip. Putting a fix there is the
  caller's, and a conflict there is the caller's to resolve, so Wuji never rebases what it publishes.
- **The batch stays.** Integration follows origin only when no landing is in flight. A batch in flight keeps its
  integration and its state, and its publish meets the moved origin as it meets any moved remote: it backs out and
  lands again on the new origin.
- **The guard.** A Wuji op that moves origin forward still needs evidence. The guard now accepts the hotfix names in
  place of the publish names, and a direct `git push` is still refused, since only Wuji's own op passes.
- **Zones after it.** No zone was published, so after_hotfix moves each named zone as after_publish moves "every
  other zone".
- **Not here.** Moving open request folders after a hotfix: a request reaches the new origin at its join, as after
  any publish. Who may publish a hotfix, and which checks it needs, are the caller's. Undo: origin never moves
  backward, so a hotfix is mended by another hotfix.
