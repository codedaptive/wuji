# 0049: absorb folds fixes into the request's own commits

- Date: 2026-12-07
- Decided by: Bob, 2026-12-07, through creator: each gap in codeteam's move from jj is built first (ADR 0047), and
  this one is his first priority (creator #25933). This is the sixth gap (Designer-CodeteamJJ, General, 18:20).
  codeteam's branch-flow spec (v5.5 §4 step 4) puts a lead's fixes after change review into the request's own
  commits that last touched those lines, with `jj absorb --into '<zone>..@'`; leads run it about 3,300 times in
  1,151 transcripts across 11 teams. The feature list names it (8-MORTAR-feature-list.md, "Merges and commits made
  easy": "Fixes after review are folded into the commit that last touched those lines"). Written by Designer-Mortar
  while Bob is away; the forms below are the designer's.
- Spec changed:
  - SPEC-join WO-join-10 (new): absorb.
  - SPEC-gitio: `tree_with_blobs` and `tree_entry_kind`.
  - SPEC-snapshot WO-snapshot-3: save's check, saved_paths and refused_paths, made public for absorb.
  - SPEC-cli 02: `ccwuji absorb`, an agent verb. SPEC-cli 00: its row. SPEC-cli 01: the agent verbs named.
  - SPEC-cli 03: its pending folder move. SPEC-cli 04: its undo.
  - SPEC-cli 07 and 08: its skill and help rows; "the six verbs" becomes the agent verbs.

## Why
- **The request's own commits only.** A fix is folded only into a commit of this request that its zone does not
  hold yet: the commits between the record's base and the request's tip, less those a join already gave the zone.
  jj's absorb, run without `--into`, once rewrote a squash under review and another request's commits (General,
  2026-11-13 and 11-14). Here the range is the verb's own, so no caller can widen it.
- **Fold what has one home; leave the rest unsaved.** jj leaves a change in the working copy when its destination
  is not unambiguous. Wuji does the same: a hunk whose lines were last touched by one own commit goes there; any
  other hunk stays in the folder as unsaved work, named with why. A fix often adds a line no commit touched, and a
  verb that refused the whole fix for it would fold nothing. When nothing can be folded the verb refuses, naming
  the lines, as codeteam asked; the next step is `ccwuji save`.
- **A pure insertion** has no lines of its own to trace. It goes where the lines on both sides of it go, when they
  share one own commit; otherwise it stays.
- **The files are never touched.** The folded hunks are already in the folder. Only the request branch and the
  folder's index move, so the leftover hunks are exactly what shows as unsaved afterwards. An undo is a save's undo
  (index back, files untouched), and a kill before the index moves is finished by setting it.
- **A conflict leaves hunks.** git's merge conflicts on changes to adjacent lines, so a fix beside a later commit's
  change cannot go into an earlier commit. Those hunks are left and the rest still folds; jj would have written a
  conflicted commit, which a git branch cannot hold.
- **Checked before anything moves.** The rewritten tip must hold exactly the old tip plus the folded hunks; a tip
  that differs refuses with nothing moved.
- **No new ccvcslib question.** ccvcslib at v0.6.2 answers no blame and no patch between two revisions, and adding
  one waits on its release. join reads blobs (`object_bytes`) and computes line origins with its own line diff,
  each own commit's file against its parent's. gitio adds only `tree_with_blobs`, built from three questions it
  already asks (q46, q77, q59), so an executable file keeps its kind.
- **No commit hooks.** The rewrite is a replay, and replays run none (SPEC-gitio "Commit hooks"). The folded lines
  pass save's path rule, as join's save does.
- **ACCEPT-4 is unchanged.** Its agent completes a request "using only the six verbs", Bob's Done words. Its brief
  needs no absorb, so the test stands as written.
- **Not chosen:** refusing the whole fix when any line has no home (it would fold almost no real fix); a `--into`
  range (the verb's range is the request's, by construction); blame through a new ccvcslib question (a release
  away, and the line diff is small, pure code).
