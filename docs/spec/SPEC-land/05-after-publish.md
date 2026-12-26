# WO-land-5: after a publish

## after_publish_settling(git, refs, published, others, actor, receipts) -> Result<Vec<Settled<ZoneMove>>, AfterPublishError>
- **The entry points** (as built). `after_publish_settling` and its twin `after_publish_pausing` (below) are land's
  only after-publish forms; the plain `after_publish` is gone. `published` and each of `others` is a ZoneRequests,
  a zone with its open requests. This section's "after_publish" names the step they both run.
- The caller passes `other_zones`: the zones it wants moved now. A zone mid-test is left out by the caller and
  moved later with the same call (which zone is testing is not Wuji's to know).
- After a batch, the caller makes one call per published member zone, each naming that zone as
  the published zone. The other zones go in any one call's `other_zones`, and no member of the batch is ever
  among them (a published zone passed as a plain zone would replay its published commits again). Each member's
  squash is found on origin's first-parent line by its own trailers, so the order of the calls does not matter. On
  that line a squash is read as the commit itself or as another parent of a merge there: a landing merge brings a
  squash in as its second parent (03). Only land and publish move origin, so every merge on it is theirs.
  No change to after_publish.
- **A request squash publishes no zone** (13, ADR 0101). The caller names a request member's zone among the other
  zones, or in after_hotfix's call (11) when the batch published no zone squash. Its replay drops the request's
  joined commits as emptied. A commit carrying `Wuji-Squash-Request` is never taken as a zone's published squash:
  read_squash_of and the newest earlier squash below skip it.
- The publishing zone: its tip == the published squash's Wuji-Squash-Of -> one op puts `zone/<zone>` on origin.
  It moved since (requests joined after the squash): join's replay_mapped(squash-of, tip, origin) and one op moves
  it there.
  Squash-of no longer in the zone (an earlier after_publish replayed the zone, as with an older reviewed squash): the
  source is its replayed counterpart, read from `refs/wuji/replayed/<zone>/<squash-of>`; the replay starts there.
- Replay records: every op that moves a zone by a replay writes
  `refs/wuji/replayed/<zone>/<old>` for each commit it replayed (from join's replay_mapped) and carries forward
  the records it holds; the record is read first and the source is not read when a record holds. The publishing
  zone's after_publish deletes, in its zone-move op, the published source's own record and every record of that
  zone whose value is at or behind the commit the zone holds for that source. When the zone holds neither the
  source nor its replay (Current for an older squash at or behind an already-published source: not moved), only
  the source's own record is deleted; records that cannot be ordered stay.
  folders' sweep_refs removes the family only for removed zones. On Current the deletes go in one records-only op
  (none when there is nothing to delete). A dropped commit is recorded as the tip before it; no zone is left in
  place for it.
- Older squash: the source is compared only with the zone's newest earlier squash; at or behind
  it: Current. A source not behind it, or one whose object is gone with no record held: SquashOfNotInZone, nothing
  moved (refuse, never guess).
- **The publishing zone already moved past its squash** (ADR 0182). A re-run can name Z as published after Z was
  already moved onto or past its published squash, with origin moved on since. Then origin's first-parent line above
  Z's tip, the line the publishing zone's squash is read from, holds no zone squash of Z. A merge base that is
  origin's tip is Current, as for every zone, and no walk is made. Otherwise after_publish walks the first-parent
  line of merge_base(origin, Z's tip) itself, down from that merge base, reading each commit and then its other
  parents as above, to the first zone squash of Z (`Wuji-Zone: <Z>` and a `Wuji-Squash-Of`; a request squash never
  counts), and stops there. It is the merge base's own line, not origin's: when origin reaches the merge base only
  through a merge's second parent, origin's first-parent line never passes it, and everything on the merge base's
  line is behind it (Coord-land #28547). Found: the squash is reached from the merge base, so Z already holds it, and Z moves as every other zone
  does (below), from that merge base, its replay records written as for a zone not publishing and none deleted (the
  move that took Z past its squash deleted them). None found: NoSquashOf, nothing moved, as before.
  published_zone_squash is unchanged (ADR 0116): for such a zone it reads from the merge base up, finds no squash
  and answers `Ok(None)`, so `--move` replays from that merge base, the same move as here (Coord-land #28480).
- Every other zone: join's replay_mapped(merge_base(old origin, tip), tip, origin), `--attr-source=<origin>`; clean:
  one op moves the zone branch. Conflicted (any zone, the publishing one included): the zone is not moved, its
  records are neither written nor deleted, and it is listed with its files; its next publish deletes them. A zone
  with a zone folder at its tip is paused there for resolve (below). Every
  replay here is replay_mapped, commit by commit, and like every land replay it applies no remembered resolutions
  (SPEC-join WO-join-5).
- **Receipts** (ADR 0066). Every replay here, the publishing zone's included, takes the config's receipts (SPEC-join
  WO-join-1 "Receipts"): each replayed commit settles to the running tip, starting at origin (ADR 0064), and a
  zone whose conflicts all settle moves as a clean one. Each ZoneMove carries its own settled list (empty when none
  settled); a zone left in place is listed with the paths left conflicted only.
- These zone moves rewrite unproven commits only; nothing reachable from origin is touched.
- Each ZoneMove names the zone, old and new tip, and the open requests (from the caller's list) whose
  base is no longer the zone tip: they will rebase at their next join. Request folders are not moved here.
- The caller brings each named zone's folder to the zone branch's tip after this call, from the newest value the
  branch has held whose tree equals the folder's index (SPEC-cli 06). land takes no part in it.

## published_zone_squash(git, refs, zone) -> Result<Option<Oid>, AfterPublishError> (ADR 0116)
Read only: the zone's own squash already published on origin's line, if any. cli's `after-publish --move` asks it (SPEC-cli 06).
- It reads the tip of `refs/heads/<origin_branch>`. Missing: `Err(Squash(RefMissing { refname }))`.
- `refs/heads/zone/<zone>` absent: `Ok(None)`. The zone branch and origin share no merge base: `Ok(None)`, before
  any squash is read.
- Otherwise it walks origin's first-parent line from the merge base up to origin's tip, oldest first, reading at
  each commit the commit itself, then its other parents (a squash landed by a landing merge is found through its
  second parent, as above).
- Only zone squashes count: `Wuji-Zone: <zone>` and a `Wuji-Squash-Of`. A request squash (`Wuji-Squash-Request`)
  never counts.
- `Some` of the first squash whose `Wuji-Squash-Of` the zone branch holds, itself or as its recorded replay
  `refs/wuji/replayed/<zone>/<source>`. None held: `Ok(None)`.
- A failed git run, or a `Wuji-Squash-Of` that is not a commit id: `Err(Git)`.

## A zone left in place pauses in its zone folder (ADR 0079)
- **The answer.** after_publish_settling and after_hotfix_settling (SPEC-land 11) each have a twin,
  `after_publish_pausing` and `after_hotfix_pausing`, with the same arguments. The twin is the same call, but beside each zone left in place it answers that zone's paused
  replay, a `ZoneReplayPause`. The pause holds what a resolve of it needs:
  - the zone and the tip the replay read, and origin, the onto;
  - the conflicted commit, its conflicted tree and files, and the commits still to replay;
  - the commits replayed so far with their mapping;
  - the record deletes the zone's clean move would make (the publishing zone's included), and the records for the
    commits replayed so far: replay_records over the mapping so far, so they carry the zone's existing records
    forward and leave out no-op writes, as the clean move's do. The resolve adds the rest's records as it replays
    them, since a conflicted replay maps nothing past the conflict.
  The twin answers `(Vec<Settled<ZoneMove>>, Vec<ZoneReplayPause>)` (as built). The first is exactly what
  after_publish_settling and after_hotfix_settling answer, with the settled lists (ADR 0066). The second holds one
  pause per ZoneMove::Conflicted, in the same order; a zone left in place is still its ZoneMove::Conflicted, and its
  pause names the zone. The twin writes nothing for it: nothing moves and no record is written, as before. The
  _settling forms build no pause and answer as before.
- **`pause_zone_replay(git, folder, &ZoneReplayPause) -> Result<PathBuf, ZonePauseError>`** (as built) writes the
  pause as `wuji-zone-replay.json` in the zone folder's git dir and answers its path. ZonePauseError is
  `Git(GitError)`, `Write(GuardError)`, or `Unencodable { path }` for a conflicted path that is not UTF-8, with
  nothing written. The file is one JSON object encoded as landing.json is, its keys named after ZoneReplayPause's
  fields, written atomically. A later pause of the same zone (a resolve conflicted again)
  replaces it. The caller writes it only into a zone folder standing at the zone's tip
  (SPEC-cli 06). A zone with no such folder is listed as left in place, as before. The pause is a file of its own,
  not wuji-join.json, so no request's resolve ever reads it.
- **While paused, `zone/<z>` stays at the tip the replay read.** Only the resolve below moves it. Every verb whose op
  would move it refuses first (SPEC-cli 03, 06), and the caller leaves a paused zone out of every after_publish and
  after_hotfix call. A zone whose folder is gone is no longer paused, and its next after-publish replays it again.
- **`resolve_zone_replay(git, folder, tree, actor, receipts, open_requests)`** answers as resolve_on_base_settling
  does, with the paths it settled. The caller holds `join-<z>` and has run recover. It runs WO-join-3's resolve on the
  paused replay:
  - The first run writes the conflicted files with markers into the folder.
  - **A path git would convert** (ADR 0178). After the marker check and before anything is built or committed, land
    reads each conflicted path's attributes as `git add` in the zone folder would: through gitio's check-attr
    (merge_attr's command, here with no `--source`, run in the folder, for the attributes below; a gitio row when
    merge_attr cannot name them). A path is converted when it has a `filter` set, `ident` set, or a
    `working-tree-encoding`, or when `text` is set or `auto`, or `eol` is set, and the bytes the folder holds contain
    a CR LF. git would store such a path differently from its bytes (the filter's clean output, LF endings), and land
    writes the bytes as they are (SPEC-gitio write_blob). Any converted path: `ZoneResolveError::Converted { paths:
    [(path, [why])] }`, each why naming the filter, `ident`, `working-tree-encoding` or the CR LF endings; nothing
    is built, committed or moved, and the state is kept. This holds until gitio writes a blob through the path's
    attributes; then that write replaces the refusal.
  - A next run refuses while a marker remains. Otherwise it takes the conflicted paths from `tree` (the folder's
    tree, from the caller), each conflicted path's entry built from the bytes the folder holds, the same bytes the
    marker check read. So a conflicted path the save rules leave out of `tree` (over the cap, or excluded) is
    committed as the folder holds it: the resolution is the caller's answer for that path. It then continues the mapped replay from the resolved commit, with receipts settling as
    above (SPEC-join WO-join-1, the continued mapped replay). The continue replays only the saved `remaining`
    commits on first_parent_list(`commit`, `tip`), names the rest as a bridge's partner commits, and refuses a
    `commit` off that line with the state kept (SPEC-join WO-join-1 "A continue walks first parents too",
    ADR 0155). land asks JoinOps' continue_line(`commit`, `remaining`, `tip`) after the marker check and before
    resolved_commit_of, and passes its `replay` to replay_mapped_continued as the remaining. Its PausedOffLine
    is answered as ZoneResolveError::Join, before anything is written, with the state kept. Its `not_replayed`
    is answered in ZoneResolved's Paused or Moved (SPEC-api). A new pause saves `replay`'s leftovers as its
    `remaining`, so a dropped commit is never offered again. A partner commit left out gets no replay record,
    unlike an emptied commit (above): the bridge still names it as it is.
  - Conflicted again: it writes a new pause and moves nothing.
  - Clean: the state saves the new tip and folder_tree, as WO-join-3's does. Then one op moves `zone/<z>` from the
    tip the pause read to the new tip, writing and deleting the records the zone's clean move would have, with
    every round's mapping. Then it removes the state and answers the ZoneMove (the requests to rebase from
    `open_requests`) and folder_tree.
  - **folder_tree** is the tree of the tip the pause read, with every path resolved in this replay, all rounds,
    each built from the bytes the folder holds (above), as WO-join-3 builds it from the request's old tip. The
    caller's tree gives every other path. So the pause carries
    `resolved`, every earlier round's paths, into each new pause. A rename/rename or gitlink conflict is skipped
    and listed as WO-join-3 says.
  - **The state** is the one file, wuji-zone-replay.json. It adds `files_written` (false in every new pause) and, on
    a clean run, `new_tip` and `folder_tree`, with `mapped` the full mapping, so a repeat rebuilds the op's writes.
    Its keys, in order (as built): zone, tip, origin, commit, replayed_tip, tree, files, resolved, remaining, mapped,
    deletes, writes, files_written, then new_tip and folder_tree on a clean run only, both or neither.
    Its decoder is strict: a file land did not write is refused, and kept.
  - **Readers of the state** (as built, ADR 0081). `ZoneReplayState {pause, files_written, new_tip, folder_tree}`
    and `decode_zone_replay_state(text: &str) -> Result<ZoneReplayState, String>` are public from land. The decoder
    takes exactly the layout above and refuses anything else with the reason and the byte it was found at. A
    caller that refuses the file leaves it in place. The error stays a String: callers print it and decide nothing
    by it. Every reader of the file uses this decoder, cli's status and zone resolve included (SPEC-cli 02, 03). The
    encoder stays inside land, the file's only writer.
  - **The answers** (land's own types): `Settled<ZoneResolved>`, the settled paths beside every answer, as
    resolve_on_base_settling's are (none for a run that continues no replay). ZoneResolved is FilesWritten {written,
    skipped, gitlinks}, Paused(ZoneReplayPause), or Moved {zone_move, folder_tree}. `open_requests` is what
    after_publish takes for its requests to rebase. ZoneResolveError (as built):
    - `Git(GitError)`, `Join(JoinError)` (resolved_commit_of or the continued replay), `Oplog(OplogError)`, and
      `Write(GuardError)` (writing or removing the state).
    - `Op(OpRecord)`: apply answered Failed or Repeated; nothing moved, and the state is kept.
    - `Files(JoinRunError)`: join's read_marked_files or write_conflicted_files failed, or land's own read of a
      conflicted path's bytes from the folder failed (`JoinRunError::FileRead`, naming the path).
    - `Tree(TreeWithPathsAnswerError)`: building the resolved tree or folder_tree failed.
    - `Unencodable { path }`: a path in a state to write is not UTF-8; nothing is written.
    - `Converted { paths }`: a conflicted path git would convert on commit ("A path git would convert" above).
    - `StillMarked { files }`; `StateStale { state, refname, expected, actual }`, for the zone branch moved or a
      record changed since the pause; `NothingToResolve { state }`; and `NotOurs { path, reason }`, for a state file
      that cannot be read or is not land's layout, which is kept.
  - **The op's record deletes** expect the values the pause stored. A record changed since the pause makes the op
    StateStale, with the state kept. Its writes are read again at the resolve.
- **No remembered resolutions.** A zone replay's resolve applies none and records none, as no land replay does
  (SPEC-join WO-join-5). Its op moves a zone branch, which no agent's undo reaches (SPEC-cli 04).
- **Repeats and refusals are WO-join-3's.** With the zone at the saved new tip, a repeat only removes the state.
  With the zone still at the tip the pause read, a repeat applies the op from the saved state. A zone branch
  anywhere else is StateStale, with the state kept. No state is NothingToResolve. A state file land did not write
  is refused, and kept.
  - **The not-replayed lines are printed once** (ADR 0155), as SPEC-join's "The lines are printed once" says for a
    request. The continue that left commits out answers them. A repeat that only applies the saved op or only
    removes the state answers Moved with `not_replayed` empty, and the state file keeps no list of them.
- **The zone ends on the origin it paused on.** That origin is a published line, so the next after-publish moves the
  zone on as usual. A later publish never waits for a paused zone.

## Tests
ZUT: which case a zone is in; the requests-to-rebase list. RIT (Nagatha): the other zone is replayed onto the new
origin; the publishing zone with and without later joins; a conflicting zone left in place and listed.
ZIT (land zone, ADR 0079): a zone conflicting with the new origin answers its pause, and pause_zone_replay writes it;
resolve_zone_replay's first run writes markers, a next run with markers left refuses, and a resolved run moves the
zone by one op that writes a record for each replayed commit, the resolved one included; a zone that conflicts
on two commits pauses twice; a repeat after the op only removes the state; a zone moved since the pause is
StateStale with the state kept; the publishing zone's resolve deletes the records its clean move deletes.
