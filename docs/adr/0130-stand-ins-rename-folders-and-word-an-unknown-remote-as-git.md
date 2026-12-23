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

## Amendment: worktree_list's prunable (2026-12-23)
- Decided by: Orc-Wuji, as gitio built it in the stand-in hooks order; spec lines by Designer-Wuji (RD-away). On
  Bob's review list.
- Spec changed (SPEC-api, git-memory's Worktrees): worktree_list keeps every record; a folder the FileSystem no
  longer holds is prunable; a folder added through a symlinked parent is recorded under its real path, so it is not
  prunable while it is there; with no FileSystem every record answers prunable false and nothing is refused.
- Why: gitio judges `prunable` on whether the root is on disk, so the stand-in judges it on whether its FileSystem
  holds the folder, and the contract case runs the same on both. A stand-in with no FileSystem cannot see any
  folder. Calling every folder gone would offer prunes of folders that are there; refusing would fail every logic
  test that lists worktrees but reads no files. So it answers false, which never offers a prune.

## Not chosen
- **One home for git-memory's two plain ref rules** (named for ccvcslib's questions 33 and 50). Orc dropped that
  finding: each copies one ccvcslib question's own check, and that check belongs to the stand-in.
