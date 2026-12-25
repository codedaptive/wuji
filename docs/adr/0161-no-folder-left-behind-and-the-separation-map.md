# ADR 0161: no folder left behind its branch, and the separation map

- Date: 2026-12-25
- Decided by: Director-Wuji #26522 (resolve attached-parent safety against the no-auto-sync disposition and the
  guard, and give Orc the removal and compatibility map for both Dan callers, keeping standalone delivery apart from
  live cutover), under Bob's scope through creator #26310. Creator's disposition #26281 (refuse, no auto-sync) for
  attached checkouts. Written by Designer-Wuji while Bob was away.

## What changed in the spec
- **SPEC-checkouts "Who else sees the parent move".** One rule: a join never leaves a folder's files behind its
  branch and never writes into a folder that is not Wuji's. A Wuji checkout on the parent with unsaved changes is
  now refused before anything moves (`checked-out`, next a save there); a clean one follows. If its move still fails,
  the ref move stands, the folder's own verbs finish the move first, and save there refuses until they have. A
  parent checked out outside Wuji stays refused (ADR 0157's check). With the guard installed, join's move passes it
  by C2 (ADR 0160).
- **SPEC-checkouts "No outside program".** save runs the formatter the repository's own config names, as in every
  folder (Nagatha's fix-forward rnyrossy#1 on f881eadc5).
- **SPEC-land 04 "An attached checkout".** A repeat with push on settles an earlier run's open push intent before the
  evidence and attached checks, as 14 says for promote (Coord-land #26548; land builds it so already).
- **ACCEPT 06 case 4.** The nested parent's checkout follows a clean join and refuses one over an unsaved change.
- **New SPEC-separation.** Three events kept apart: standalone delivery (additive; nothing removed), each caller's
  cutover (its own pin, its own pace), and removal (one later contract, C5, after every caller has cut over, on
  Bob's date). It lists what stays, what leaves with its replacement, what reaches a caller before cutover, and that
  removal deletes no data.

## Why
- C1 let a Wuji checkout on the parent fall behind its branch when a move met unsaved changes, with only a warning
  line. A commit in such a folder undoes the move, which is the hazard ADR 0157 refuses for outside worktrees. Moving
  a Wuji folder that has nothing unsaved is safe and keeps nested checkouts usable, so that case follows.
- The callers need one text to plan their cutover from, and removal before they move would break live production
  that creator keeps pinned (#26509).

## Held for Bob
- **The main folder.** In a plain repository the main folder usually has the parent (`main`) checked out, so every
  join into it is refused until that folder is detached. That is creator's disposition applied as written. Bob may
  prefer a clean main folder to follow, as a Wuji checkout does.
- **Release lines.** add-release and releases are listed as leaving, as policy; Bob may keep them.
- **The removal date** (event 3).

## What did not change
Zone, request and landing verbs, refs and records keep working until removal. The zone folder's follow (ADR 0057)
is unchanged.
