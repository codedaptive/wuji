# 0102: whole folders without ADR 0054's interim

- Date: 2026-12-12
- Decided by: Designer-Wuji while Bob is away, from ADR 0054's own plan. Coord-folders proposed the refill and
  remake_orphans rules (#14988), and Kong's check on WO-folders-sparse-off found the record line (#14999).
- Spec changed: SPEC-folders WO-folders-1 ("`.` is the whole tree": the interim sub-bullet deleted; the refill,
  remake_orphans and zone-record lines added; the repeat-safe line); SPEC-gitio ("A whole folder": `is_sparse` and
  `sparse_off` return types, q85, the pin line; the v0.6.5 line and the table row); SPEC-cli 05 (narrow's and
  `folder refresh`'s interim refusals deleted).

## Why
- **The interim has ended.** ADR 0054 filled a whole folder with worktree_fill, read whole-ness from the record and
  refused every change between whole and sparse in place, until gitio could call ccvcslib's sparse_off. The pinned
  ccvcslib carries it (q85) and gitio now calls it, so the interim text goes, as ADR 0054 planned. A folder is
  turned whole in place, or made sparse again, as WO-folders-1 already said for the time after.
- **The signatures as built.** `is_sparse(folder) -> Result<bool, GitError>` and `sparse_off(folder) -> Result<(),
  GitError>`: both run git, so both can fail as every gitio call can. The spec had said `bool` and left sparse_off's
  answer out.
- **A refill asks git first, then the record.** Whole-ness is git's to answer, but git alone cannot tell two cases
  apart: a whole folder and one whose fill stopped before git kept a sparse checkout. Both answer "not sparse". So a
  refill whose record holds `.` runs sparse_off when git says not sparse, which finishes the one and leaves the
  other as it is. When git says sparse, the folder was narrowed after it was made. Narrow writes no record, so
  the record still holds `.`; running sparse_off would undo the narrow on every repeat make. The refill leaves that
  cone alone.
- **remake_orphans reads the record.** No verb changes an attempt folder's whole-ness after it is made: widen and
  narrow refuse an attempt, and only zone folders turn whole in place. So an attempt's record and git agree, and
  remake already checks a sparse one with sparse_list before it touches the index.
- **A zone folder's record holds the merged paths** (as built). set_zone_paths writes the paths it is given into the
  record, and `folder refresh --with` gives it the zone's paths with each partner's, so a partner's `.` is in the
  record while the folder stands on the merge. WO-folders-1 had said the record names the zone's own paths there.
  The code is kept: it is what lets the refill keep a merged folder whole, and the refresh back writes the zone's
  own paths again. The spec now says so, and the example for "asked of git" is the narrowed folder instead.
