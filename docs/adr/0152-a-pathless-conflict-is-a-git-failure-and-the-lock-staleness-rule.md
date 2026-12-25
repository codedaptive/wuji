# 0152: a conflict git names no path for is a Git failure, and the lock staleness rule moves to wuji-types

- Date: 2026-12-25
- Decided by: Designer-Wuji, while Bob was away (RD-away). The questions came from:
  - Orc-Wuji #24626, out of join's nothing-to-join trace (#24617);
  - Orc-Wuji #24486, on gitio's WO-gitio-dead-name-home (Kong sev 2 boundary);
  - cli #24553 and Orc #24589, two currency lines in SPEC-folders.

  On Bob's review list.
- Spec changed: SPEC-gitio (merge_tree), SPEC-join (Receipts), SPEC-api (the lock rules), SPEC-folders (Set B's
  folder_presence line, and the cone's target cases).
  - When ccvcslib's merge_trees answers Conflicted with no paths, gitio's merge_tree answers a GitError (code
    Some(1), stderr `git reported a merge conflict but named no conflicted path`). It is never Clean and never a
    pathless Conflicted, so join's partner merge and replay steps answer it as their Git failure.
  - `LockStaleness` and `decide_lock_staleness` are named among the lock rules in wuji-types, as gitio moved them.
  - folder_presence takes no git. Plain refresh is named among the cone's target cases.

## Why

- Git reported a conflict it could not name. Taking it as clean could drop content. Passing it on as a conflict
  with no files gives the agent nothing to resolve: PartnersConflicted with no files, or a pause resolve cannot
  finish. Orc recommended a refusal in join, at exit 3.
- This puts the rule in gitio instead, where the answer is converted, beside the existing refusal of a tree id that
  is not a full id. Every merge caller then gets it from one rule (house rule 1): join's two sites today, and
  land's merges too. The answer is unusable git output, so it is a Git failure (exit 5, nothing moved), as any
  other git answer Wuji cannot use is. A refusal would claim a reason the agent could act on, and there is none.
- SPEC-gitio's union rule said "with no conflicted path left the answer is Clean". Read literally, that turned a
  pathless conflict into Clean. It now counts only paths git named.
- The lock staleness rule moved so that oplog and oplog-memory judge a holder by one function (house rules 1 and 6).
  The spec now names it where the other lock rules are.

## What it implies

- gitio: merge_tree_outcome_from_merge refuses a pathless Conflicted, with a zut. No join or land change is needed
  beyond their Git failure paths, which exist already.
