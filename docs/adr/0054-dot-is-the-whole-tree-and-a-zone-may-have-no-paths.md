# 0054: `.` is the whole tree, and a zone may have no paths

- Date: 2026-12-08
- Decided by: gaps 10 and 11 in codeteam's move to ccwuji, sent by Designer-CodeteamJJ (#10465) and passed on by
  Orc-Mortar (#10466), first in the queue. codeteam SPEC v5.5 §11 step 4 has `ccwuji init` give each zone the paths
  its folder has today, less the root files. That is `.` for a zone whose folder is the whole tree, such as orc, and
  nothing for a zone whose folder holds only root files. Written by Designer-Mortar while Bob is away; the form
  below is the designer's.
- Spec changed:
  - SPEC-folders WO-folders-1: "`.` is the whole tree", with its whole folders, sparse_off, the work before
    sparse_off exists, and tests; "A zone may have no paths"; WO-folders-9's ConeSet `paths` for a whole folder.
  - SPEC-gitio step 2: `is_sparse` (q79) and `sparse_off`, on a question Wuji asks ccvcslib for, and their row in the
    table; the pin moves to the tag that carries it.
  - SPEC-cli 01: `--zone <zone>=` gives no paths; `.` is the whole tree.
  - SPEC-cli 02: a folder whose work-order paths hold `.` has no path outside them.

## Why
- **Today both are refused.** folders' sparse_paths refuses a `.` part (sparse_paths.rs:44) and an empty list
  (sparse_paths.rs:17); cli's parse_zone_flag refuses `app=` as an empty path (parse_zone_flag.rs:20). init already
  writes `--zone orc=.` to the config, since it checks no path's form, but no folder can then be made for it.
- **Whole means not sparse.** Git's cone mode reads `.` as the top-level files only, exactly as it reads an empty
  list (Designer-Mortar's probe on git 2.56). A cone of every top-level folder would miss a folder a later commit
  adds. It would also miss one the agent makes: a save keeps the base's entries for a path outside the cone (ccvcslib
  q57), so that folder's new files would never be saved. A folder with no sparse checkout has neither gap.
- **sparse_off is git's `sparse-checkout disable`.** Probed on git 2.56: it writes every file the cone left out,
  keeps a local edit, a deleted file and an untracked file where they stand, and is exit 0 on a copy that is
  already whole. That makes it safe both for turning a folder whole in place and for a repeat. ccvcslib v0.6.4 has
  no question that does it (it has 79 `is_sparse`), and Wuji reaches git only through ccvcslib, so Wuji asks for
  one. worktree_fill (q65) is no substitute: it writes over local edits.
- **Asked of git, not the record.** A zone folder on a merge with its partners holds their paths too. With orc as a
  partner, as in Tessera's Kit pin that §17 was written for, the zone folder is whole while its record names only
  its own paths. So whether a folder is whole is git's answer.
- **need and widen refuse `.` itself.** Each adds one path inside the tree. Turning an agent's folder whole is
  nobody's request.
- **Until ccvcslib's tag.** codeteam's setup makes every folder afresh (§11 step 4), so a new whole folder filled
  with worktree_fill covers the move. Only the change from sparse to whole in place waits for the tag. Meanwhile a
  repeat on a whole folder leaves it as it is: a whole folder whose first fill was cut short stays short until it is
  made again, which is the cost of the interim. Whole-ness is then read from the record, so narrow, which writes
  none, also refuses to make a whole folder sparse; a zone whose config dropped `.` is made sparse by set_zone_paths
  (`ccwuji folder refresh`), which writes it (Coord-folders #10500). The fill's index is brought up to date after it,
  since ccvcslib's fill writes the files with no index and its index carries no stat data.
- **A zone with no paths.** fill_folder already sets an empty git cone, which holds the top-level files. A request
  still names its paths, as `ccwuji folder request --paths` requires at least one.
- **Checked and not reached.** gitio's tree_with_paths refusals (tree_with_paths_refusal.rs:16) never see a zone's
  paths. Their only caller outside gitio, cli read_pending_commit.rs:28, passes a save's file paths, and land's part
  squash takes requests, not paths. No check compares zones' paths: they are read only to build a folder's cone
  (zone_folder_paths.rs, zone_merge_paths.rs), and join's overlap compares changed files (overlap.rs).
- **Not chosen:**
  - Handing `.` to git's cone mode: it gives the top-level files only.
  - A cone of every top-level folder: it misses new folders, from a later commit or made in the folder.
  - Reading whole-ness from the record alone: wrong for a zone folder on a merge.
  - Refusing the change from sparse to whole for good: it would fail G4 for any set with orc as a partner.
