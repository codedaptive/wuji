# 0155: a continue walks first parents, whatever its saved list holds

- Date: 2026-12-25
- Decided by: Designer-Wuji, while Bob was away (RD-away), on Orc-Wuji #24875 (Kong sev 2 on join 0558dd32e).
  Orc's pick was taken for the remaining list and the refusal's scope. The refusal of a paused commit off the line
  is Designer-Wuji's and is on Bob's review list.
- Spec changed: SPEC-join WO-join-1 and SPEC-land 05.
  - Every continued replay (resolve's continue_replay; replay_mapped_continued for land's zone replay) replays, in
    the saved order, only the saved remaining commits on gitio first_parent_list(paused commit, the tip the paused
    replay read). The other saved commits are a bridge's partner commits: not replayed, named one line each, and
    given no replay record.
  - A paused commit off that line (not the tip, and not the first parent of that list's oldest commit) is refused
    before any resolved commit is made: exit 3, nothing moved, the state and the folder's files kept, next
    `report this line`.
  - The merge refusal covers the line the replay walks. A merge reached only through a bridge's other parents is
    never walked, so never refused.

## Why

- **A pause saved before ADR 0154 breaks its rule on continue.** Its remaining list came from rev_list, which names
  the commits a bridge's other parents reach. Continuing it as saved would replay a partner's commits into the
  zone's line, which is what ADR 0154 forbids. Ting's store holds such a pause.
- **The rule is applied, not a version read.** The continue does not ask which Wuji saved the pause. It reads the
  line again from fields every pause has: the paused commit and the tip. For a pause saved after ADR 0154 the
  filter drops nothing. So this is ADR 0154's rule held at the continue, not compatibility scope (ADR 0141), and no
  base needs adding to the state.
- **Saved commits only, in saved order.** Only commits the pause still had to replay are candidates, so a line
  commit already replayed before the pause is never replayed twice. Keeping the saved order and dropping only
  what is off the line changes nothing else the pause recorded, such as the mapping so far.
- **No replay record for a dropped partner commit.** A replay record maps a zone commit to its replay. A partner
  commit is not the zone's own and the re-made bridge still names it unchanged, so there is nothing to map.
- **A paused commit off the line is refused, not dropped.** Resolving it would copy a partner's commit into the
  line. Dropping it would discard the resolution staged in the folder, and folder_tree would still take that
  round's paths from the folder. Refusing keeps everything as it is and decides nothing that cannot be undone.
  Bob decides whether such a pause should instead drop the commit and continue.
- **The refusal's scope is wording.** ADR 0154 already walks only the first-parent line, so a merge seen only
  through a partner is never met. The spec now says the refusal covers the walked line.

## What it implies

- join: resolve's continue_replay and replay_mapped_continued_in filter the saved remaining list and refuse a
  paused commit off the line, with a case for a remaining list holding a bridge's partner commits.
- land: continue_replay passes the pause's `commit` and `tip`, names the dropped commits in its answer, and writes
  no record for them.
