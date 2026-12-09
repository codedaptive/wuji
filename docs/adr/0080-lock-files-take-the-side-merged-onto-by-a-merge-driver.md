# 0080: lock files take the side merged onto, through a git merge driver, in join's request merges only

- Date: 2026-12-09
- Decided by: Bob, 2026-12-09, taking Designer-Wuji's recommendation, relayed by creator: build
  `merge=wuji-regenerate` after step 6, scoped to join's request replays and partner merges, through a git merge
  driver that keeps the side merged onto, with land's merges keeping git's text merge. Written by Designer-Wuji.
  team-ccvcslib answers the git questions, gitio wraps them, join builds the merges and the list, and cli prints it.
- Spec changed: SPEC-join WO-join-5 ("Lock files are regenerated, not merged", its ZIT); SPEC-gitio WO-gitio-2
  (merge_attr, the driver forms of merge_tree and replay); SPEC-cli 03 (the list after a join).

## Why
- **The spec named the rule and nothing built it.** SPEC-join said a `merge=wuji-regenerate` path is taken from the
  onto side and listed, and the feature list promises lock files are regenerated, not merged. The first preflight
  went RED: reading an attribute needed a new git question, and the list changed answer types that cli and land
  match exhaustively.
- **A merge driver does it where git merges.** A driver that keeps the current side (`true`) runs only where both
  sides changed the path. A lock file never text-merges, even where a text merge would be clean, and native
  replay honours it as merge-tree does. A conflict-only rule would still have text-merged a lock file that merged
  clean. Checked on git 2.56: without the driver's config the file conflicts as a text merge, and with it the
  merge is clean and keeps the side merged onto.
- **Only join's request merges.** land's merges keep git's text merge, and without the config git treats the
  driver name as its text merge, so land changes nothing. Keeping origin's lock in a squash or a part-squash would
  publish a zone's manifests with origin's lock. After an after-publish move, nobody stands in the zone folder to
  regenerate. absorb's rewrite is left out too, since its tree must be T's with only the folded hunks.
- **The list needs the attribute.** The driver reports nothing, so join reads the `merge` attribute from onto for
  the paths both sides changed (`check-attr --source`), the same attributes the merge read. It rides beside the
  answer, as receipts' `settled` does, so cli and land keep building.
- **Not taken.** A driver that writes the paths it ran on to a file: it would need a shell command line and a
  file per run, against portable by design (ADR 0045). Taking the running tip's version only on a conflict: it
  still merges a lock file that merges clean.
