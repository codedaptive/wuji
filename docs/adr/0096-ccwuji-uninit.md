# 0096: ccwuji uninit

- Date: 2026-12-11
- Decided by: Bob, through creator, required, from the third round of outside reviews: "an uninit command instead
  of seven manual removal steps". Written by Designer-Wuji while Bob is away. The calls inside it (what counts as
  work, what it leaves) are the designer's and are on his next-review list.
- Spec changed: SPEC-cli 09 (new), SPEC-cli 00 and 08 (its row); SPEC-land 06 `guard_uninstall`; SPEC-folders
  WO-folders-5 `remove_every_folder`.

## Why
- **The blocker.** README's "Removing it" is seven steps of git commands, and reviewers read that as a tool that is
  hard to take out. A tool that writes into a repository should take itself out with one command.
- **It never deletes work found nowhere else.** That is the team's first rule, and the reason the manual steps say
  "look before you add `--force`". So uninit checks everything first and refuses, with nothing changed, while any
  folder has unsaved work, a request has not joined, an attempt is not kept, a zone has joined work that origin
  lacks, a dropped request's work is kept, or an operation is unfinished. Each finding has one next step that keeps
  the work. A ref's work is held elsewhere when origin, or a branch or tag outside Wuji's names, holds its tip, so
  `git branch <name> <ref>` is always enough to keep it and go on.
- **Local only.** Deleting what Wuji pushed means writing to a shared remote that other clones read, so uninit
  touches no remote. It prints the two commands that list and delete Wuji's refs there.
- **What it leaves, and says so.** `extensions.worktreeConfig` stays, because Wuji cannot tell whether it was set
  before; core.hooksPath stays, because Wuji did not set it; the machine's files stay, because they are not this
  repository's. A shared hooks folder keeps Wuji's hooks, since other repositories may run from it (ADR 0094).
- **Order.** The guard goes first, so no hook runs on the ref deletions or refuses them once the state is gone. Then
  the folders, then the refs in one transaction, then the state, last. While the config is there, a repeat after a
  kill reads it and finishes.
- **What it needs.** The shared-folder check uses ADR 0086's scoped read of core.hooksPath, which waits on
  ccvcslib. So uninit ships with ADR 0086's install check or after it. Until it ships, README keeps the manual
  steps.
- **Settled with folders as it planned the build (same day).** A gone folder has no files to read, but its last
  snapshot may hold work its branch lacks, and uninit deletes `refs/wuji/`. So check 1 also names a gone folder whose
  snapshot holds such a tree, unless that snapshot is held elsewhere, and a folder that cannot be reached, whose work
  cannot be told. folders gives that read as `uninit_folder_checks`, run with the other checks before the guard goes,
  so a refusal still changes nothing. remove_every_folder answers one entry per folder, and build output goes with its
  folder, since it lives inside it.
- **Set-aside files, settled with folders as it built (same day).** remove_every_folder's error carries no list of
  the folders it had set aside, and uninit's last step deletes the files that record them, so a failure, or a
  leftover from an earlier run, would leave their copies on disk with nothing to find them. So uninit deletes them
  before the state goes: finish_set_aside with the list on success, then sweep_set_aside, which finds every
  set-aside folder whose op has closed, on success and failure alike. That deletion runs under uninit's locks, the
  one verb that does so: the locks end with the state, and holding them keeps any verb from starting in a
  repository half taken out. A copy that cannot be deleted is named, with "delete it yourself". remove_every_folder
  reads every folder's presence before it moves any, so a folder that became unreachable after the checks is
  refused with no folder removed. A gone folder whose branch is gone reads no tip, so any snapshot it has is named.
