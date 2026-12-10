# 0084: an attempt whose folder is gone is no refusal

- Date: 2026-12-09
- Decided by: Bob, 2026-12-09, relayed by creator: "yes" to Designer-Wuji's proposal "a folderless attempt is no
  refusal; its tip and trysnap are kept as a dropped attempt's are". Creator relayed it as "keep and drop go ahead
  and keep its tip and trysnap, as a dropped attempt's are". Written by Designer-Wuji.
- Spec changed: SPEC-folders WO-folders-6 (an attempt with a try branch and no folder); SPEC-cli 05 (`folder keep`
  and `folder drop`, an unsaved attempt).

## Why
- **The refusal protected nothing.** keep and drop refused an attempt whose folder was gone unless its trysnap
  tree equalled its try tip's. Its files were already gone, so no unsaved work was left in a folder to lose. What
  Wuji holds of such an attempt, its try branch and its trysnap ref, both verbs already keep for any dropped
  attempt: the op records the tip it deletes, and the trysnap ref stays until the request closes.
- **No step could clear it.** No Wuji verb makes a folder again on an existing try branch. A worktree made by hand
  has no Wuji record, so `ccwuji save` is refused there, and `ccwuji folder drop` refused the same attempt. Wuji's
  own flow reaches this state: a keep refused after it set attempt folders aside leaves each of them with a try
  branch and no folder, and an attempt that never took a snapshot, with no work beyond the request's tip, was then
  refused on the repeat.
- **The interim ends.** Until this is built, the next for such an attempt was to rename its try branch by hand
  (ADR 0081). Once keep and drop pass a folderless attempt as saved, that next goes, and an unsaved attempt is
  always a folder whose agent can still save it.
