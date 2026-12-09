# 0070: folder remove reads saved at the branch tip, and joined by content after a zone rewrite

- Date: 2026-12-09
- Decided by: Orc-Wuji #11807 with its two picks, the first narrowed and the second amended, from creator's evidence
  (#11804: moot, aimodel and codeteam-jj each removing folders by hand). Written by Designer-Wuji while Bob is away.
  folders builds it with cli's 05 row, beside the set-aside order (ADR 0069).
- Spec changed: SPEC-folders WO-folders-5 (remove's saved rule, its new "Joined" bullet and its tests); SPEC-cli 05
  (`folder remove`'s saved, its receipts, its tests).

## Why
- **remove refused folders that held no work, in two ways.** Both came from WO-folders-5's own rule.
  - It read a folder as unsaved whenever its tree was not its last snapshot's. A request that saved nothing has no
    snapshot ref, and a join that moved the folder's files after its last snapshot leaves that snapshot behind. In
    both, `git status` is clean and the branch is joined.
  - It read a branch as joined only when its tip was an ancestor of the zone tip. after_publish and a squash's new
    order rewrite the zone, so a request joined before the rewrite is no longer beneath it.
- **Saved means kept as a commit, as status already says.** SPEC-cli 02 reads saved as the folder's tree equal to
  the branch tip's tree, not the snapshot ref's. remove now reads it the same way. The snapshot ref was never the
  right comparison for remove, since remove deletes that ref: a folder equal to its last snapshot but not to its
  branch was "saved" only into a ref the teardown then deleted. Only git's clean refusal, and now the set-aside
  step's status check (ADR 0069), kept that work.
- **Orc's first pick, narrowed.** Orc proposed unsaved only when the tree equals neither HEAD's tree nor the last
  snapshot's. That frees the same folders. But it keeps the snapshot ref as a second "saved" even though remove
  deletes it, and so leaves a folder equal to its snapshot but not its branch to the step's refusal (exit 5) rather
  than the unsaved one (exit 3). The branch tip alone says it plainly. Removing a folder whose snapshot holds work
  its files no longer hold deletes that ref in a journalled op. The folder itself holds nothing unsaved.
- **Joined, after a rewrite, means the zone already holds the request's own changes.** That is Orc's second pick: git's
  merge of the request tip into the zone tip, from the base the request's own commits start at (ADR 0060), gives
  the zone tip's tree. It needs no records and holds for any rewrite. Wuji's own records were weighed and not taken.
  A published squash's Wuji-Squash-Of reaches the request's tip only when the request was not replayed first. The
  replay records (`refs/wuji/replayed/`) are deleted when the zone publishes. So both lose the trail after any
  other zone's publish, which replays every zone.
- **Receipts do not count** (amended). Checked on git 2.56, in a throwaway repository: a request joined, a later
  commit replacing its receipt file, then the zone's tree put on a new commit with no request commit beneath it.
  The merge is clean, but its tree differs from the zone's by the request's old receipt, which the merge adds back.
  ccjin's receipts are named by their content, and requests commit them: Wuji's own config lists
  `validation/jin/**`, and the gitio squash 401ad7c5 renames six of them.
  So without this amendment every request that ran a check would read as not joined after any rewrite. A receipt is
  rewritten by its tool after every move (SPEC-cli 01), so the request's own receipts are not work the zone lacks.
  remove takes the config's receipts as the matcher join takes: a conflicted receipt path, or one that differs from
  the zone tip, does not count against joined.
- **The limit.** The same check shows that a later commit rewriting one of the request's own lines makes the merge
  conflict. A request whose lines later work rewrote, or whose added files later work removed, reads as not joined
  and is refused, with nothing lost. Dropping such a request is the drop verb that waits on Bob.
- **sweep_refs keeps ancestry alone.** It runs unasked over every branch. A merge per branch per sweep, deleting
  branches nobody named, is not what remove's fix asked for.
