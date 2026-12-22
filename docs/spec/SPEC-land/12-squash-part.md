# WO-land-12: a squash of part of a zone (ADR 0050)

Two of codeteam's squashes take less than the zone's whole tip: a reviewer's fix folded into the squash that is out,
and the zone's work less a request held back. One call makes both. It puts the commits the squash takes first on the
zone, then squashes from the last of them exactly as squash_with_commit_hooks squashes from the zone tip (01). So a
squash's Wuji-Squash-Of still reaches exactly what the squash carries, which after_publish reads to know what was
published (05).

## squash_part_with_commit_hooks(git, refs, zone, part, actor, message) -> Result<SquashPartAnswer, SquashPartError>
- `part: &SquashPart`, `SquashPart::{Fix {request} | Without {requests}}`: `request` names the fix's request;
  `requests`, never empty, the requests held back. `message` is squash's (01, "The caller's message").
- origin, the zone tip and base are read as squash reads them (01). The zone's commits C1..Cn are rev_list(base,
  tip), oldest first, as the squash's request lines read them. A merge commit among them is `MergeInZone {commit}`,
  nothing moved: a merge cannot be moved as one change.
- A squash at `refs/wuji/squash/<zone>` that is a member of the batch in the landing state is `Landing {commit,
  change_id}`, nothing moved, as withdraw refuses it (01): a squash in a landing is not remade under it.
- **The commits taken.**
  - Without: every Ci that carries no Wuji-Request naming one of `requests`. A named request with no commit among
    C1..Cn is `NotJoined {request}`, nothing moved, so a misspelt name never squashes the request it meant to hold.
    A published squash still at the ref is no refusal: as for squash (01), it is not the prior one, so the squash
    gets a new change ID.
  - Fix: the squash that is out is the commit at `refs/wuji/squash/<zone>`. None, or one that is an ancestor of
    origin (published), is `NoSquashOut`. Its Wuji-Squash-Of S is read from that commit as read_squash reads it,
    never by read_squash_of, which finds a squash already on origin's line (05). The zone's commit
    standing for S is S, or its replay record, by the rule after_publish reads it with (05); neither is
    `SourceNotInZone {squash_of}`, nothing moved. Taken: every Ci at or behind that commit, and every later Ci
    whose Wuji-Request is `request`. A request with no commit among C1..Cn is `NotJoined {request}`: the fix reaches
    the zone by its join, so the next squash keeps it.
- **The order.** Ck is the last of the longest run C1..Ck that are all taken (none: base). When no commit left out
  lies below a taken one, the zone is not moved and P, the squash's source, is the last taken commit. Otherwise the
  zone is put in a new order on Ck: the taken commits after Ck, then the commits left out, each group in zone order.
  Each commit is replayed alone onto the one before, as WO-join-1 replays (join's replay_mapped_by_id from its
  parent to itself, by id: no ref is made for it; an emptied commit dropped by WO-join-8's rule). P is the replay
  of the last taken commit.
  - A replay that conflicts is `ReorderConflicted {commit, request, files}`: the commit, its Wuji-Request (None
    when it has none) and the conflicted files, nothing moved. With Without, a later request needs the held one,
    and the caller holds it back too (codeteam v5.5 §19 step 3). With Fix, the fix needs work the squash does not
    carry, or later work needs to come before the fix.
  - Receipts (ADR 0066): each replay takes the config's receipts, and a receipt conflict settles to the running
    tip (SPEC-join WO-join-1 "Receipts", ADR 0064) rather than refusing the order. The answer carries the paths
    settled.
  - The new tip's tree must equal the old tip's at every path that did not settle: the order changes, the zone's
    work does not. A settled receipt path may differ, since its tool rewrites it after the move. Otherwise
    `ReorderMismatch {expected, found}`, nothing moved.
- **The squash** is then made from P exactly as squash_with_commit_hooks makes it from the zone tip (01): base is
  merge_base(origin, P); the same merge onto origin (Conflicted as there), message, request lines (the requests of
  base..P), trailers (Wuji-Squash-Of: P), change ID rule, hooks, Same and refusals. Nothing taken: `Nothing
  {source}` as there. So a fix keeps the change ID of the squash that is out, and a second fix keeps the first.
- **One op.** With the zone not moved, the squash writes its own `land-squash` op (01). With a new order, one op of
  kind `land-squash-part`, key `land-squash-part:<squash ref>:<old or none>:<new>:<zone old tip>:<zone new
  tip>:<op id>`, moves the squash ref and `refs/heads/zone/<zone>` together. The same op writes and carries the
  replay records of the replayed commits, as every zone move by a replay does (05). Same, Nothing, Conflicted, a
  refusing hook and every refusal above write no op and move nothing.
- `SquashPartAnswer::{Squashed(SquashAnswer) | Reordered {squash: Squash, zone_old, zone_new} | NotJoined {request}
  | NoSquashOut | Landing {commit, change_id} | SourceNotInZone {squash_of} | MergeInZone {commit} |
  ReorderConflicted {commit, request, files} | ReorderMismatch {expected, found}}`. Squashed: the zone was not
  moved. Reordered: a new squash commit (always made, since its Wuji-Squash-Of is new) and the zone's move.
- `SquashPartError::{Squash(HookedCommitSquashError) | State(LandingStateError) | Join(JoinError) |
  OpFailed(OpRecord) | OpRepeated(OpRecord)}`. OpFailed and OpRepeated are the `land-squash-part` op's; their text
  names both refs. The reads shared with after_publish (read_held, read_zone_records) fail only with
  AfterPublishError::Git; here that is `Squash(HookedCommitSquashError::Squash(SquashError::Git))`, so no arm is
  added. The `land-squash-part` op's outcomes split as squash_applied splits squash's: an apply error is
  `Squash(HookedCommitSquashError::Squash(SquashError::Oplog))`, Failed is OpFailed and Repeated is OpRepeated.
  SquashAnswer and SquashError are unchanged, so cli's matches on them stand.
- SquashPartError's text: an inner SquashError reads as SquashError's own text, the same words squash gives. The
  hook's Refused and Unreadable, which have no text of their own in land, read in land's own words (why, then what
  to do), and OpFailed and OpRepeated name both refs. cli reports the Squash arm as it reports squash's
  HookedCommitSquashError (SPEC-cli 06 "Hooks"; 01 "Output"), so a refusing hook reads the same in both verbs.
- Repeat-safe: after a new order, the same call finds no commit left out below a taken one, squashes from the same
  P and answers Same.
- **Approval does not carry over.** An evidence record holds for one commit and its tree (10), and whether a review
  still holds is the caller's to decide (00). The caller reads answer_rereview(reviewed, new) (02), and records the
  evidence for the new commit when the difference is only what it approved.
- Request folders are not moved: each is replayed at its next join, as after any zone move. The zone's folder needs
  no move either: the new tip has the old tip's tree, so a move would change none of its files or its index
  (SPEC-cli 06).
- The caller holds `land`, then `join-<zone>`, since the zone may move, and has run recover.
- **Helpers named above.** read_squash is land's public read of a squash commit (01). The other four are land's
  crate-private helpers, named so the lead reuses them rather than writing them again; none becomes public:
  - read_held: the zone's commit standing for a squash source S. It is the value of the replay record
    `refs/wuji/replayed/<zone>/<S>` when the zone tip holds that commit, else S when the zone tip holds S, else
    none (05, the publishing zone).
  - read_zone_records: the zone's replay records under `refs/wuji/replayed/<zone>/`, each with whether it is at or
    behind a given commit (05, "Replay records").
  - read_squash_of: the newest squash of the zone on origin's first-parent line (itself or as another parent of a
    merge there, 05) and the source it names, skipping
    a request squash (a commit carrying `Wuji-Squash-Request`, 13). It reads a published squash (05), so Fix never
    uses it.
  - squash_applied: squash's reading of its op's outcome, oplog apply's ApplyOutcome (SPEC-oplog WO-oplog-1). Done
    is success. Repeated (a done record with the op's key) is SquashError's OpRepeated, with that record. Failed
    (the squash ref not at its expected value, nothing moved) is SquashError's OpFailed, with the failed record. An
    apply error is SquashError's Oplog. 01 names squash's op, not these outcomes; they are SquashError's arms as
    built, unchanged here.

## Tests
ZUT: the commits taken for each part; Ck, P and the new order; the repeat decision; the op's key.
ZIT (land zone): Without a request joined last squashes the rest and does not move the zone. Without a request in
the middle puts it last and squashes the rest; after_publish then leaves it on the zone. A later request that needs
the held one is ReorderConflicted, naming that request. Fix, with work joined after the squash, takes only the fix,
puts it next to the squash's source and keeps the change ID; a second fix keeps the first. A repeat is Same.
NotJoined, NoSquashOut, Landing and ReorderConflicted move nothing.
