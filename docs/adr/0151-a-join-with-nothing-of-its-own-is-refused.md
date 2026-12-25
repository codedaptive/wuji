# 0151: a join with nothing of its own is refused, and git-memory's toplevel answers each handle's own top

- Date: 2026-12-25
- Decided by: Designer-Wuji, while Bob was away (RD-away), on Orc-Wuji #24436. It carries creator #24421's ask, after
  Jin's request base-usage-edges-r4 was reset and moot's pk-docs-home met empty conflicts with a snapshot tree
  equal to the zone's (join traces the cause in WO-join-partner-only-noop), and gitio #24419. On Bob's review list.
- Spec changed: SPEC-join ("Nothing to join"), SPEC-cli 03 (NothingToJoin), and SPEC-api (git-memory's toplevel; with
  it, two one-line fixes: RecoverStopped in wuji-types' list, and set_zone_paths_waiting's name in SPEC-folders).
  - Every form of join_on_base checks first whether the request's commits since its base change anything: the tip's
    tree against the base's (M's on partners, else the zone commit the record names). Equal, with at least one
    commit, is NothingToJoin. It is exit 3 with nothing moved and every commit and snapshot kept.
  - git-memory's toplevel answers each handle's own folder top, as gitio's does.

## Why

- A join whose request adds nothing beyond its base can only move the request ref onto a tree that holds none of
  its own work. To the agent that reads as its work being reset, which is what Jin met. Saying so and moving nothing
  keeps every commit and snapshot (rule 1, never lose work) and tells the agent to check that its work is saved.
  Exit 3 is the table's refusal. Nothing was done, and nothing is in conflict.
- A request with no commits of its own keeps its answers. Joining it moves no work, and SPEC-cli 03 already says
  so in the answer.
- The check compares two trees join already reads, before any merge, so it costs one comparison and needs no new
  git call.
- git-memory answered the main folder's top for every handle while gitio gives a linked folder its own. A stand-in
  that drifts lets a test pass that the real thing fails (house rule 6). ADR 0150's linked-worktree case depends on
  it.

## What it implies

- join: the check, the NothingToJoin answer and its tests (the trace's cases among them). cli: the refusal's lines,
  outcome, JSON and exit.
- gitio: git-memory's toplevel per handle, with the bare-chain set (ADR 0150) or before it.
