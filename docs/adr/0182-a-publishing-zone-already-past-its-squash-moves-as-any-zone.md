# 0182: a publishing zone already past its squash moves as any zone

- Date: 2026-12-26
- Decided by: Designer-Wuji on Coord-land's pick (#28471), after the team store stuck (Orc #28469: cli and orc not
  moved onto 87adbd410). Bob away (RD-away); for his review.
- Spec changed: SPEC-land 05 ("The publishing zone already moved past its squash").

## Why
- **The case.** A re-run of after-publish names zone Z as published after Z was already moved onto or past its
  published squash, and origin moved on since. The publishing zone's squash is read from origin's first-parent line
  above Z's tip; the squash is now below it, an ancestor of Z's tip, so the read found nothing and refused
  NoSquashOf. Widening that walk alone only turns the answer into SquashOfNotInZone, since the publish move deleted
  the source's replay record. The zone could not be moved by the plain form at all.
- **The change.** When that line holds no squash of Z, after_publish walks origin's first-parent line down from the
  merge base to the first zone squash of Z, and stops there. Found and an ancestor of Z's tip: Z already holds its
  published squash, so it is moved as every other zone is, from the merge base. Otherwise NoSquashOf, as before.
- **Why it is safe.** The rule that keeps a published zone out of `other_zones` guards against replaying its
  published commits again. That happens only when the zone's pre-squash commits are not on origin. Here the squash
  is at or below the merge base, so every commit of Z the squash covered is already behind the merge base, and the
  replay from it takes only what Z gained since. The walk stops at the first squash of Z, so it stays short; only a
  zone that never published walks to the root, and it still answers NoSquashOf.
- **Not chosen.** A new SquashOfRead case: the answer is the plain zone move, so the read answers NotPublishing and
  no caller or cli line changes. Leaving the plain form refusing and sending the caller to `--move`: a re-run of
  after-publish is how a stuck batch is finished, so it has to finish.
