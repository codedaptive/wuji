# WO-cli-3: join, resolve

## ccwuji join
1. Unsaved work is never a refusal: the cli first runs save with the
   subject `<request>: work saved at join` when the folder is not saved. Files the cap refused are listed. Its
   snapshot is taken on every join, as save takes it (02), so a folder with no snapshot ref yet, or one that differs
   from its files, has the ref written even when there is nothing to commit. Whatever item 1 moved (the request
   branch, the snapshot ref, or both) is named in every answer below, refusals included: `<refs> moved as the work
   was saved first`.
2. join::join under `join-<zone>`, given the folder record's base, so the replay takes only the request's own
   commits (SPEC-join WO-join-2 "The replay range", ADR 0060):
   - The origin clip: join passes the tip of the local `origin_branch` (01) as the commit the replay never takes.
     When that local branch is missing, join passes none and the replay goes ahead unclipped, with no refusal; a
     join is not a cut, so 05's refusal of a missing origin branch does not apply (Coord-cli #16720).
   - A paused zone (06, ADR 0079): when the zone's folder holds a paused zone replay, join refuses under
     `join-<zone>` before join::join. Exit 3, `zone <zone> is paused in <folder>: after-publish left its replay onto
     origin conflicted`, then whether item 1 saved the work and that nothing was joined. Its owner is the zone's
     coordinator, next `cd <folder>, then ccwuji resolve --actor <name>, then cd <request folder>, then ccwuji
     join` (01), where `<request folder>` is the folder join ran in. Every form below refuses alike.
   - Joined (fast-forward of the zone): `next: nothing to do: the request is on the zone`. A repeat answers the same.
     The zone's folder follows the zone branch to the new tip (06 "Zone folders follow their branch", ADR 0057).
   - Rebased (the zone had moved): the cli moves the folder (folders move_folder_with_receipts with join's old and new tips),
     prints the request's move (`rebased: <ref> moved from <old> to <new>, replayed onto the zone`), `next: ccwuji
     join`. No answer of any verb tells the caller to run, wait for or judge tests (ADR 0156): what to test after a
     move is the caller's decision.
   - Lock files (SPEC-join WO-join-5, ADR 0080). Any answer that rebased the request may list paths that kept the
     zone's version: a join, a set member's join, a resolve that completes, release_partners, and the cut with
     `--with`. Each gets one line, `<path> kept the zone's version (merge=wuji-regenerate): regenerate it here`,
     JSON `regenerate` [path], empty when none. When the list is not empty, the next becomes `regenerate those
     files, then ccwuji save`.
   - Conflicted: exit 1, the files, then the line "ccwuji resolve writes both sides into these files with markers; fix
     them, then run ccwuji resolve again", then `next: ccwuji resolve`. The folder is left at the request tip.
   - A set member (a record with partners): join_on_base on the record's base. Its partners' sides are read as
     SPEC-join WO-join-6 says, request partners included (ADR 0047). A request partner read as its zone's tip is
     named, one line each, `partner <zone>/<request> read as zone <zone>'s tip: <why>` (JSON `as_zone`), and the
     record keeps the partner's request.
     `ccwuji join --with <zone>|<zone>/<request>...` (ADR 0047): the harness names the partners this join merges
     with, as codeteam reads a partner's open request when there is one. It is join_on_base_with with those names
     (SPEC-join WO-join-6), on a record with partners or without. The answers are a set member's, below. The forms
     and refusals of `--with` are `folder request --with`'s. When a partner differs from the record's, the record
     names the new partners after the Rebased.
     ZoneJoined (zone and partners unmoved): the zone takes only the request's own commits, and the record is
     rewritten to {the zone's tip before the join, no partners} before the folder moves from the old
     request tip to the new one. When the request had no own commits and the zone did not move, the answer says
     so; it does not say "moved from X to X". ZoneJoined's next is Joined's, `nothing to do: the request is on the
     zone` (ADR 0156). Rebased (a partner or the zone moved): the request is replayed onto a
     new merge M', and the record is rewritten to M' and its partners before the folder moves. Next is "ccwuji
     join". When no partners are left, the request was replayed onto the zone and the answer
     says that. PartnersConflicted: exit 3, naming the partner and the files, nothing moved.
     NothingToJoin (ADR 0151), on any join, with partners or without: the request has commits of its own since its
     base, but its tip's tree equals the base's tree (M's for a set member, else the zone commit its record names),
     so they change nothing beyond its partners or the zone. Refused before any merge or replay: exit 3, outcome
     `nothing-to-join`, nothing moved by the join. The zone, the partners, the request branch, the folder, its record
     and every snapshot ref stay as item 1 left them: item 1 runs first here too, since its save can change the tree
     compared, and when it moved a ref the refusal's first line names it (item 1). The lines are then
     `<zone>/<request> changes nothing beyond its partners <p>, <p>`
     (or `beyond zone <zone> at <short id>` with no partners), each `<p>` the partner as its record holds it,
     `<zone>/<request>` for a request partner and `<zone>` for a zone partner, as resolve's `partner
     <zone>[/<request>] kept` names it, then `nothing was joined; its commits and snapshots
     are kept`. Owner `<zone>/<request>`. Next `check that the folder's own work is saved (ccwuji status), then
     ccwuji join`. JSON `base` {commit, partners}. A request with no commits of its own keeps the answers above, and so does a
     request whose tip the zone already holds: it is already joined (exit 0, the answer saying it is already on the
     zone), checked first (SPEC-join "Nothing to join"). A
     request with no
     partners: join_on_base is join, every answer as above.
   - The folder record's `base` is the join boundary, the zone commit the
     request's own commits sit on. Joined (a fast-forward) leaves it. Every answer that replays the request onto a
     zone tip rewrites it before the folder moves, with folders rewrite_request_base under `join-<zone>`. A plain
     Rebased rewrites it to {the zone tip replayed onto, no partners}, and so does a plain Rebased from `ccwuji
     resolve`. The partner answers already do this: ZoneJoined to the zone's tip before the join, a partner Rebased
     to the new merge. A failed rewrite is reported as rewrite_then_move reports it, and the folder does not
     move. Join's part: a plain pause gives resolve no base today, so resolve_on_base returns the tip the
     replay is onto for a plain join too. Join's rebase op and resolve's final op record the base before and after
     (apply_with_values), and join has one public reader for them, so cli can finish or undo a rewrite exactly. That
     reader also closes the open kill window for a partner Rebased and its undo.
     Order: join, then cli.
   - **Receipts** (SPEC-join WO-join-1 "Receipts", ADR 0057). Every join, and resolve's continued replay, passes
     the config's `receipts` (01) as join's matcher, through join's settling forms (join_settling,
     join_on_base_with_origin_settling, resolve_on_base_settling), never a matcher that matches nothing. When any path
     settled, the answer's lines end with `settled <n> receipt paths to zone` (JSON `settled`, the paths). A
     `folder-gone` line (01) still comes last, after it: what the verb did comes first and the gone folder ends the
     answer, in a zone folder's resolve too (Coord-cli #28533).
3. A kill between join's branch move and the folder move: the next join or resolve sees the branch ahead of the folder
   and finishes the move first. status only reports it, with `next: ccwuji join`. A pending move left by a
   plain rebase, whether join's or resolve's, finishes the record's `base` rewrite first, as finish_pending_move
   already does for a joined partner request. The new base is the one the rebase op recorded, read through join's
   reader. An undo of such a rebase puts the recorded old base back.
   A move whose folder's index already holds the new tip's tree is finished, the rule status reads for a stalled
   move (stalled while the index holds the old tip's tree or the op's folder_tree, never the new tip's). The verb
   that finds it rewrites the record's base as above, then takes no snapshot and moves nothing, so no verb repeats
   a finished move, which git could refuse over a file that appeared since (as built). So is a move whose new tip
   is the request tip of a join paused in the folder: the join finished the move before it replayed, and resolve's
   first run then wrote the conflicted versions into the index. Any other index, an unmerged one included, is not
   finished: move_folder_with_receipts answers it. This holds for every finish_pending_move caller and for status's
   stalled-move read (Coord-cli #16265). A git failure reading the index or the new tip is a failure of
   that verb (exit 5).
   A refused move's index, whichever verb ran the move:
   - A move with a folder_tree is the move after resolve's rebase (below), or a pending one whose op recorded a
     folder_tree. move_folder_with_receipts's second try sets the index to that tree, which the branch never held. So when
     move_folder_with_receipts refuses it for edits in the way (MoveRefused), the cli sets the index back to the old tip's tree
     with gitio set_index, the files untouched. That holds whichever verb ran it: resolve's own move, or join,
     save, resolve, absorb, release or undo finishing a pending one, except while a join is paused in the folder:
     the paused join owns the index, so it is not set back, and the refusal still exits 3 (Coord-cli #16338). When that set_index fails, the answer keeps
     its exit and next and gains one last line, `its index could not be set back to <old>: <why>; it stands at the
     resolved tree <folder_tree>`.
   - A move with no folder_tree is left as git leaves it. git's two-tree move refuses with the index as it was: at
     the old tip, with whatever the agent had staged, so a reset would only unstage that (ADR 0081).
   - Either way the next verb finishes the move, a resolve's from the op's folder_tree.
   An absorb's move (02, ADR 0049) is one more kind the detector knows: the last mover an `absorb` op, or an undo
   of one. Either is finished by gitio set_index to the tip the op left the branch at, never by move_folder_with_receipts, since
   an absorb never touches the files; the record's base is not rewritten. A move whose new tip is the request tip of
   a join paused in the folder is finished by that join, as above: the paused join owns the index, so no set_index
   runs, and the index follows the absorb when the join finishes. Otherwise it is finished only while the folder's
   index still holds the op's old tip's tree; any other index is left as it is, and `ccwuji save` sets it to HEAD's
   tree (SPEC-snapshot WO-snapshot-3). A stalled undo of an absorb gives next `ccwuji undo`, as any undo's stall
   does (02), and undo's already-undone answer finishes it.
   A keep's move (05 `folder keep`, ADR 0073) is one more kind: the last mover a `folder-keep` op, which moved the
   request branch from its old tip to the kept attempt's tip. It is finished as a plain rebase's is, by move_folder_with_receipts
   from that old tip to that new one, with no recorded folder tree, so git's two-tree move refuses rather than
   overwrite a file. The record's base is not rewritten: the kept commits sit on the request's old tip, whose base
   stands. status gives next `ccwuji save` for it (02), and save, join, resolve, absorb, release and undo each
   finish it first, as does a repeat of `ccwuji folder keep <k>`. status's line is `folder keep <k>'s folder move is
   stalled: <ref> stands at <new>, the folder at <old>`; the verb that finishes it says `the folder stands at folder
   keep <k>'s tip: <old> -> <new>`. A folder-keep op whose branch did not move ends the detector's search with
   nothing pending. An undo of a keep is none of these kinds.

## ccwuji resolve
- First run in a paused join: join resolve writes the conflicted files with markers into the folder; paths it
  skipped are listed; exit 1, `next: fix the files, then ccwuji resolve`.
- Next run: markers remain: exit 1 naming each file with its marker lines, `next: fix the files, then ccwuji resolve`.
  Otherwise the cli takes a snapshot, passes its tree to join
  resolve, and reports as join does (Rebased, or Conflicted again on a later commit).
- **A continue that leaves commits out** (SPEC-join WO-join-1 "A continue walks first parents too", ADR 0155): the
  answer's `not_replayed` commits are listed before its other lines, one each, `<short id> not replayed: a bridge
  merge keeps it as a partner's commit` (JSON `not_replayed`, the full ids, present only when not empty). The same
  holds in a zone folder, from ZoneResolved's Paused or Moved. JoinError::PausedOffLine, from a request's or a zone's
  resolve, is exit 3, outcome `refused`, its Display as the line, nothing moved, the state and the folder's files
  kept, owner the request (in a zone folder, the zone's coordinator). Its next is the fresh replay SPEC-join gives
  ("Its way out is a fresh replay from the same tip"): `put <files> back as <short tip> has them (remove those it
  lacks), remove <state> by hand, then ccwuji join`, and in a zone folder the same ending `then ccwuji
  after-publish --move <zone>`. The files, sorted and comma-separated, come from the pause the cli already reads:
  - in a zone folder, the pause's `files` and `resolved` (decode_zone_replay_state), every path a first run wrote;
  - in a request folder, PausedJoin's `files` (paused_join). PausedJoin gains no `resolved`. A path an earlier
    round resolved before an off-line pause exists only in a pause saved before ADR 0154, and ADR 0141 keeps scope
    that serves only earlier versions out.

  `<state>` is the state file's path. JSON `fresh_replay` {tip, files, state}.
  - **Only the two resolves meet it.** PausedOffLine comes only from continue_line, and only a continue calls
    that: resolve in a request folder or a zone folder. after-publish, land, overlap and join never continue a
    pause, so none of them can meet PausedOffLine. They keep their generic JoinError answer for it, with no
    `fresh_replay`. Their arm is owed no test, since no input reaches it.
- Rebased from a resolve carries `folder_tree`: the cli calls folders move_folder_with_receipts(old, new, saved = true
  from the snapshot just taken, index_tree = folder_tree, receipts = the config's, 01). After a kill, item 3's detector reads folder_tree from
  the join op's `values` and passes it the same way.
- The move refused over an edit outside the resolved files (a path the zone changed): exit 3, the paths and the
  snapshot ref that holds them, `next: put those files back to the folder's version, then ccwuji join`.
  The request branch (HEAD) stays at the rebased tip, the record rewritten, and the folder's index goes back to the
  old tip as item 3 says of a move with a folder_tree; the next join finishes the move.
- A set member's resolve keeps its partners (SPEC-join WO-join-6 "A resolve keeps the partners", ADR 0135):
  - The record is rewritten to the base resolve answers, {the partner merge resolve made, its partners}, before the
    folder moves. The answer names the partners kept, one line each, `partner <zone>[/<request>] kept: the request
    stands on the merge <M> with it` (JSON `partners`, each {zone[, request], tip}), and next is `ccwuji join`.
  - When that merge conflicts, the resolve stands. The answer says the partners were left, in the line `the request
    has left its set's merge: it stands on the zone tip without its partners` (nothing about tests), then names each partner
    zone with its files, `partner <zone> left: <files>` (JSON `left_partners`, each {zone, files}); the record is
    rewritten to {the zone tip the pause replayed onto, no partners}, and the exit is 0. The next is `ccwuji join`.
    While the zone and those partners still conflict, that join answers PartnersConflicted, as above (exit 3,
    nothing moved). Once they merge clean (the zone or a partner has moved), it remerges, and a replay conflict
    there pauses as a moved partner's does (exit 1, `ccwuji resolve`), as below (cli #23056).
  - When the merge is made but the resolved work conflicts on it, the resolve stands the same way, exit 0. Its
    `left_partners` lists every recorded partner, each with the replay's conflicted files, and the record is
    rewritten to {the zone tip the pause replayed onto, no partners}. The next `ccwuji join` with those partners
    remerges, and a replay conflict there pauses as a moved partner's does (exit 1, `ccwuji resolve`).
- join resolve's refusals are exit 3, owned by this request; the first line names what the steps before resolve
  moved, if anything, then join's reason:
  - the request ref moved since the pause: `next: put <ref> back at <id>, then ccwuji resolve`;
  - a conflicted path that is a folder, or one join refused naming it: `next: put a file at that path, then ccwuji
    resolve`;
  - a refusal naming no path (SPEC-join WO-join-3: an answer from git that join cannot use): `next: fix what the
    reason says, then ccwuji resolve`;
  - a state file join did not write, which is kept: `next: mend or remove that file by hand, then ccwuji join`.
- No paused join: exit 0, says there is nothing to resolve, `next: ccwuji join`.
- **In a zone folder** (ADR 0079): `ccwuji resolve --actor <name>` (01) settles the zone's paused replay with land
  resolve_zone_replay (SPEC-land 05), under `join-<z>` after recover. The zone's coordinator owns it. The cli passes
  the folder's tree as snapshot builds it (folder_saved_state's `tree`; no snapshot ref is written, as a zone folder
  has no saved state), the config's receipts and the zone's open requests. land commits each conflicted path from
  the folder's bytes even when the save rules leave it out of that tree (SPEC-land 05), so the answer names no
  conflicted path as refused. Before land's call the cli reads the
  pause (for its widening and its lines) with land's decode_zone_replay_state (SPEC-land 05). A file it refuses is
  answered as land's NotOurs, below; no file is NothingToResolve.
  - The first run and a next run with markers left (StillMarked) answer as a request's do, owned by the zone's
    coordinator, as is every refusal below. The first run widens into the folder's cone each conflicted path outside
    it that the zone's tip holds, as `ccwuji folder widen` widens. A conflicted path the tip lacks (the zone deleted
    it, in a delete/modify conflict) is not widened, since widen refuses a path its commit lacks; land writes it as a
    new file, which no skip-worktree entry hides (as built, ADR 0081).
  - Converted (SPEC-land 05 "A path git would convert", ADR 0178): exit 3, outcome `refused`, nothing committed or
    moved, the pause kept. One line per path, `<path>: git converts this file when it commits it (<why>), and Wuji
    commits a resolved file's bytes as they are`, `<why>` being `filter <name>`, `ident`, `working-tree-encoding`
    or `CR LF line endings`, each that applies, comma-joined; then `nothing was committed; the zone stays paused`.
    When every path's only why is its line endings: `next: save each of these files with LF line endings, then
    ccwuji resolve`. Otherwise: `next: Wuji cannot yet commit a file git filters; the zone stays paused until
    it can, so tell whoever runs Wuji's landing`. JSON `converted` [{path, why: [..]}].
  - Conflicted again on a later commit: exit 1, the files, `next: fix the files, then ccwuji resolve`.
  - Clean: the zone has moved onto origin. The answer lists the settled paths and the requests that rebase at their
    next join, then the line `zone <zone> is on origin <id>; the next after-publish moves it on`. The zone folder
    moves from folder_tree to the new tip, by 06's zone folder move:
    - Its index is set to folder_tree first, files untouched, as a request's resolve passes folder_tree as the
      index tree (ADR 0081). Staged changes in the zone folder are unstaged by it, their contents kept. A file whose
      edit is in the way refuses the move as 06 says. Moved, or already at the tip: exit 0, `next: ccwuji status`.
    - Refused: exit 3, outcome `folder-not-moved`, the zone's move kept. The cli sets the index back to the zone's
      old tip, a value the zone has held, so `ccwuji folder refresh <folder>` finds the folder. The next is 06's
      for the refusal, then that refresh, and adds `(the resolution stays in zone/<zone>'s history, which ends at
      <new>)`. So putting a resolved file back to its index copy for the refresh loses nothing.
    - Failed: exit 5, outcome `folder-failed`, the zone's move kept, the line naming where the index stands. A
      failure can leave the index off the zone's old tip: at folder_tree, or as the first run left it. So the next
      is `git restore --staged --source=<old> -- <paths>`, where the paths are every conflicted path of every round
      (the pause's `files` and `resolved`). That puts the index at the old tip's tree, files and skip-worktree bits
      untouched. Then `ccwuji folder refresh <folder>` (ADR 0081).
  - StateStale (the zone branch moved, or a record the pause deletes changed, since the pause): exit 3, naming the
    ref and both values, the state kept, `next: remove <state> by hand, then ccwuji after-publish --move <zone>`.
    No paused replay: as a request folder's, with `next: ccwuji status`.
  - land's other errors (SPEC-land 05) answer as a request's resolve answers what each one wraps:
    - Tree answers as join's `tree_refusal` (SPEC-join WO-join-3) would, the paths being the pause's conflicted
      files; Join, Files and Git answer as the JoinError, JoinRunError or GitError would.
    - Op answers as join's OpFailed does (exit 5); its repeat applies the saved op again, or answers StateStale.
    - Oplog and Write are failures, exit 5.
    - Unencodable answers as gitio's refusal of a path that is not UTF-8 does: a Git failure, exit 5.
    - NotOurs: exit 3, the file kept, `next: mend that file by hand, then ccwuji resolve; or remove it, then ccwuji
      after-publish --move <zone>`.

## Tests
ZUT: the step sequence for each join outcome as data. ZIT (cli zone, ADR 0047): a member cut on a partner zone
joins with `--with <zone>/<request>` once that partner's request opens, is rebased onto the merge with its saved work,
and its next join with the same `--with` is ZoneJoined. RIT (Nagatha, cli_rit): the Done-4 path: a request joined, a
zone moved under a request, a conflict listed, resolved and joined, using only these verbs.
ZIT (cli zone, ADR 0079): a join into a zone whose folder holds a paused zone replay is refused, with nothing
joined; resolve in that zone folder writes the markers, then moves the zone and brings its folder to the new tip,
and a join into the zone then goes on.
