# 0072: a dropped gone folder keeps a last snapshot its branch lacks

- Date: 2026-12-09
- Decided by: Designer-Wuji while Bob is away, taking Orc-Wuji's pick (#11961) on Coord-folders' finding (#11960) in
  folders' squash rukutmwv. It is on Bob's review list. Folders fixes it forward; cli's `--drop` row says the same.
- Spec changed: SPEC-folders WO-folders-5 ("Drop": a gone folder's `snapshot`, `Nothing`, the changes refusal not
  asked, and its tests); SPEC-cli 05 (`folder remove --drop`).

## Why
- **A gone folder's last snapshot can hold work its branch lacks.** A snapshot saves the folder's files to a hidden
  ref at the end of every turn. When the folder is later deleted by hand, that ref is the only copy of what was
  done since the last save. ADR 0071 kept a snapshot only for a present, unsaved folder, taken just before the
  drop. The first build deleted a gone folder's snapshot ref with the request branch, and that broke Bob's
  condition for the drop verb: nothing is lost.
- **Kept when its tree differs from the branch tip's, joined or not.** A gone folder has no files and no saved state
  to read, so its last snapshot stands in for them. When that tree equals the branch tip's, the branch already
  holds everything the snapshot does, and nothing is kept. When the snapshot ref is absent, there is nothing to
  keep. Otherwise it is kept as `snapshot` under the drop's folder, beside `branch` when the branch has not joined.
  A joined branch whose gone folder keeps a snapshot is answered `Kept`, no longer remove's `Nothing`.
- **A snapshot older than the branch's last move is kept too.** A join that rebased the branch after the last
  snapshot leaves the trees different with no work lost. Telling the two apart in every case would need the
  branch's history since the snapshot was taken. Keeping one ref too many costs little: dropped refs go only when named.
- **Written as built, in the same change:** a drop never asks the set-aside step's changes refusal (status_paths).
  What the files hold is in the snapshot, which leaves out only what save never saves (build folders, ignored
  paths). Asking it would refuse a folder mid-resolve, which ADR 0071's "Not taken" turns down.
- **Not taken.** Keeping every gone folder's snapshot ref, equal or not: a ref per drop that holds nothing the
  branch lacks.
