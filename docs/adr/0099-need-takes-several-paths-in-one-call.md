# 0099: need takes several paths in one call

- Date: 2026-12-11
- Decided by: Bob, through creator, required for Dan's throughput (0.9.5 if it fits). The orchestrator recommended
  the shape after folder widen's. Written by Designer-Wuji while Bob is away.
- Spec changed: SPEC-cli 02 "ccwuji need", SPEC-cli 07 and 08 (its rows); SPEC-folders WO-folders-2 `need_waiting`.

## Why
- **The cost.** A work-order cut in Dan called `ccwuji need` once per file and took 74 minutes. Each call took
  `join-<zone>` and the `folders` lock, ran recover, wrote the record, and had git rewrite the sparse-checkout file
  and refill the folder. Most of that is per call, not per path.
- **One call, one lock, one write.** need takes a list. cli checks every path before any lock and refuses all
  the bad ones at once, with nothing changed, as `folder widen` does. Then folders takes its lock once, writes the
  record once, and runs one sparse_add for the whole list.
- **Every widening is still counted** (ADR 0031). One needs.jsonl line per path added, as before, so `ccwuji
  stats` and the gaps count paths, not calls.
- **All or nothing on bad paths.** A list with one typo changes nothing, so the agent fixes the line and runs the
  same command again. Adding the good paths and refusing the rest would leave a half-done call to reason about.
- **The answer per path.** Each path gets its line, added or already needed, and its gap line, so a list reads as
  that many single calls did. JSON gives `paths`, one object per path, in place of the one-path `path` and `gap`.
- **No one-path form kept.** cli is folders' only caller of need, and a list of one is the old call.
- **Settled with cli and folders as they planned it (same day).** Every refusal comes before any lock, `.` included,
  so no refusal waits on a join; folders keeps its own as a backstop. A refusal names every bad path, refused or
  missing, then says nothing changed, with JSON `refused_paths` as save gives it. The one sparse_add takes the cone
  of every path given, not only the new ones: today a repeat of an already needed path is what finishes a need cut
  short between the record and git, and a list must keep that. The record is written only when a path was added.
