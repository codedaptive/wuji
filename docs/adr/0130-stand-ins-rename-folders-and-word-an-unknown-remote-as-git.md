# 0130: the stand-ins rename folders and word an unknown remote as git does

- Date: 2026-12-23
- Decided by: Orc-Wuji, from the gitio fix-forward preflights. The spec lines are Designer-Wuji's, written while
  Bob was away (RD-away). On Bob's review list.
- Spec changed (SPEC-api):
  - The file_system contract suite: rename moves a file, and moves a folder with everything in it, as both real
    systems do.
  - git-memory's remotes: a remote name it does not know answers a GitError with code 128, whose stderr holds git's
    `Could not read from remote repository`.

## Why
- **A stand-in proves nothing where it differs from the real thing** (house rule 6). Both real file systems move a
  folder whole by rename, so the stand-in must too, and the contract suite now says so. The CONDITIONS line about
  clone_tree refusing a target whose parent is a file had no promise in the spec behind it, and goes with this
  change.
- **The same words for the same failure.** GitError::is_unreachable reads git's words (ADR 0128). git-memory's old
  `unknown remote: <name>` would read as some other failure, so a test on the stand-in would take a different path
  from the real run.

## Not chosen
- **One home for git-memory's two plain ref rules** (named for ccvcslib's questions 33 and 50). Orc dropped that
  finding: each copies one ccvcslib question's own check, and that check belongs to the stand-in.
