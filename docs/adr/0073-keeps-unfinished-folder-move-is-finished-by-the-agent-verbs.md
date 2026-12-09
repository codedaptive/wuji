# 0073: keep's unfinished folder move is finished by the agent verbs

- Date: 2026-12-09
- Decided by: Bob, 2026-12-09, taking Designer-Wuji's recommendation, relayed by creator. Written by Designer-Wuji.
  cli builds it.
- Spec changed: SPEC-cli 03 item 3 (a keep's move among the kinds the detector knows); SPEC-cli 02 (status's next,
  save's pending move); SPEC-cli 05 (`folder keep`).

## Why
- **A keep's move could be left unfinished where no agent verb saw it.** `ccwuji folder keep <k>` moves the request
  branch to the kept attempt's tip in one op, then moves the request folder. When that move is refused (files in
  the way) or a kill lands between the two, only a repeat of `folder keep <k>` finished it. The detector that
  finishes a pending move before save, join, absorb and undo knew join's, undo's and absorb's ops, not keep's.
- **So save could undo the kept attempt's work.** status read the folder (still at the old tip) against the branch
  (at the kept tip) as unsaved and gave next `ccwuji save`. That save would commit the old files onto the kept tip,
  reverting the attempt's work in one commit. undo could take it back, so nothing was lost, but nothing warned.
- **The detector learns keep, as it learned absorb (ADR 0049).** The last mover a `folder-keep` op: the move from
  its old tip to its new one, finished by move_folder with no recorded folder tree, so git's two-tree move refuses
  rather than overwrites. The record's base stays: the kept commits sit on the request's old tip.
- **status gives next `ccwuji save`.** Keep is the harness's verb, never the agent's, so status names an agent verb
  that finishes the move first. Save is the plain one: once the move is done it commits only what is unsaved, if
  anything. join would also finish it, but would join work the harness may not have tested yet.
- **Not taken.** An undo of a keep as one more kind: undo of a keep is not specced, and nothing asked for it.
