# 0074: remove refuses a gone folder whose last snapshot its branch lacks

- Date: 2026-12-09
- Decided by: Bob, 2026-12-09, taking Designer-Wuji's recommendation, relayed by creator. Written by Designer-Wuji;
  the sweep half follows from it. folders builds it, cli its 05 rows.
- Spec changed: SPEC-folders WO-folders-8 (remove of a gone folder; sweep_refs' `held`; its ZIT); SPEC-cli 05
  (`folder remove`, `sweep`).

## Why
- **A gone folder's last snapshot can hold work its branch lacks.** A snapshot saves the folder's files to a hidden
  ref at the end of every turn. When the folder is deleted by hand after that, the snapshot is the only copy of
  what was done since the last save. ADR 0046 had remove tear a gone, joined folder down with no saved check,
  deleting that ref with the branch.
- **remove refuses it now, and points at the drop.** ADR 0072 made `folder remove --drop` keep such a snapshot,
  read the same way: the snapshot ref's tree against the branch tip's. A plain remove refuses where the trees
  differ, with next `ccwuji folder remove <path> --drop`. Equal trees, or no snapshot ref, are removed as before.
- **The refusal is NotRemovedUnsaved.** It is the variant remove already gives for unsaved work, so cli's matches
  on FolderError stand. cli words it for a gone folder, since it knows the folder's presence before it calls.
- **sweep holds the same folder.** sweep_refs tears down gone, joined folders unasked. Left as it was, the next
  sweep would delete the snapshot remove had just refused to. So it leaves such a folder, its entry, branch and
  snapshot ref, and names it in an added `held` field with the same next step. This half is the designer's,
  written to make the ruling hold; it changes nothing for a gone folder whose snapshot matches its branch.
- **Not taken.** Keeping the snapshot under remove itself: that is the drop's job, and remove stays the verb for
  work that has joined.
