# 0154: a range with a merge walks first parents, and save-push's unsaved paths follow status

- Date: 2026-12-25
- Decided by: Designer-Wuji, while Bob was away (RD-away), on Orc-Wuji #24812. That message gathered four gaps the
  lanes met building ADR 0153's bridge merges (join, at 434f9aa67) and save-push (cli). Orc's picks were taken for
  (a), (c) and (d); for (b) the bridge's partner commits are never replayed, against "allowed as built". On Bob's
  review list.
- Spec changed: SPEC-join WO-join-1 and SPEC-cli 02 save-push.
  - (a) A merge refusal comes before any ref moves. Objects the fallback made for commits ahead of it are left
    unreachable, as git leaves them.
  - (b) A range that holds a merge is walked by gitio first_parent_list. A bridge's other parents, and the commits
    only they reach, are never replayed, even inside base..tip.
  - (c) save-push's unsaved paths are the ones status counts as unsaved, so the paths status lists as left out of
    the snapshot by rule are not among them.
  - (d) save-push's tip-read failure says `the commit is saved here` only when its own save step made a commit.

## Why

- (a) No ref moves, so nothing anyone reads changes. Unreachable objects are what any git command leaves after a
  failure, and git collects them. Scanning the range first to keep even objects from being written buys nothing.
- (b) rev_list(base, tip) lists the commits a bridge's other parents reach. Replayed as ordinary commits, they put
  copies of a partner's commits into the zone's line, with the partner's change IDs and content, beside the
  originals the bridge still names. A change ID would then stand on two commits of one line, and the partner's
  content could replay empty or conflict. The bridge exists to keep the partner's commits as they are, so only
  the first-parent line carries the replay. gitio already answers first_parent_list, and with no merge in the
  range it is the same list as before.
- (c) status already holds that those paths never count as unsaved, because a save cannot keep them. save-push
  naming them as "not saved, so not pushed" contradicted it.
- (d) With no sentence nothing was saved by the run, and in a folder never saved there is no saved commit to
  speak of.

## What it implies

- join: the fallback walks first_parent_list for a range holding a merge, with a case where a bridge's partner
  commits also lie inside base..tip. Its 434f9aa67 set takes this before it goes up.
- cli: save-push's unsaved paths and its tip-read failure line.
