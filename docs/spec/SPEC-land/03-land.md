# WO-land-3: land and back out

## land_batch_checked(git, refs, squash, actor, rule) -> EvidenceChecked<BatchLandAnswer::{Landed {integration} | Conflicted {files} | Busy {change_id} | ZoneInBatch {zone, change_id}}>
- **A landing is a batch**: one or more squashes merged
  onto integration in turn, then one test run and one publish. The landing state holds the batch in landing order
  (below). The batch's tip is its newest member's `integration`, resolved as below, so a commit_files_with_commit_hooks commit on
  it counts.
- **land_batch_checked is the only landing entry** (the unchecked land_batch is gone), with its twin for a landing
  on a resolution (below, ADR 0083): a single landing is a batch of one. `ccwuji
  land` calls it and `ccwuji back-out` calls back_out_batch (SPEC-cli 06).
- **Evidence** (10-evidence.md, ADR 0031): a squash missing a name of the rule's `land` list is answered
  `EvidenceMissing {commit, names}` with nothing written, after Repeat and Resume are decided and before any write.
- land_batch_checked decides in this order (a None rule is NoRule before any of it, 10-evidence):
  - **Repeat:** the squash is a member and integration is at the batch tip. Answers Landed with that member's
    `integration` and moves nothing.
  - **Resume:** the newest member is this squash, and integration is where it stood before that member: origin
    (with `origin_at_start` == origin) for a first member, else the member before it's `integration`. This is a
    land killed between writing the state and its op, and it lands the state's commit. A batch of one whose
    `origin_at_start` is origin also Resumes when integration is a strict ancestor of origin: a Fresh after origin
    moved (below) killed before its op. Its op moves integration from where it stands to the member's
    `integration`. The state's form is unchanged, and so is back-out.
  - **Append:** integration is at the batch tip, the tip is not origin, and the squash is not a member. A
    published batch whose state is not yet removed has its tip at origin, so it takes no append: that is Fresh. A
    member already holds this
    squash's zone: ZoneInBatch, naming it, with nothing written (a zone has one squash out; a re-squash lands in
    the next batch). Otherwise the target is the merge, as below, onto the batch tip, and the state is written with
    the squash appended.
  - **Fresh:** integration is at origin and none of the above holds. A new batch of one. A state left
    by a landing that never moved integration, or by a publish killed before its clean-up, does not block, because
    the caller holds lock `land`.
  - **Fresh after origin moved** (ADR 0118): no landing state, and integration is a strict ancestor of origin, so
    origin moved outside Wuji (a hotfix pushed by hand, another tool's publish). It is Fresh with integration taken
    as standing at origin: the batch starts with `origin_at_start` == origin, the target is built onto origin, and
    the land's one op moves integration from where it stood to the target, as publish-hotfix's integration_followed
    moves it (11). A back-out then goes to origin. Integration neither at nor behind origin, with no state, is
    NoLandingState as below.
  - **Otherwise** integration is off origin and not at the batch tip: Busy, naming the newest member's change ID;
    with no state, NoLandingState as today. Nothing is written.
- With one squash per batch, every answer and every ref move is as it was before batches.
- squash's parent == integration: fast-forward. Otherwise a merge commit with parents [integration, squash], tree
  from merge_tree(integration, squash), message `land <change id> (<zone>)`, or `land <change id>
  (<zone>/<request>)` for a request squash (13, ADR 0101). A request squash lands as any squash; its member in the
  state adds `"request":"<request>"` after `zone`, written only for a request squash, and read_landing_requests
  names those members (13). A batch holds at most one squash per zone, of either kind (ZoneInBatch). The reviewed commit is never
  rewritten, so an approval naming its id still names what landed.
- Conflicted: integration not moved (it stays where it was before this squash), no state written, files listed,
  next step: back to the zone, or a landing on a resolution where the caller's rule allows one (below). The batch
  goes on: the next land appends to the same tip.
- One op moves integration (expected old = the tip it was decided on: origin, or the batch tip), with the squash's
  change ID. The landing state `<common>/wuji/landing.json` {origin_at_start, landings: [{change_id, zone,
  squash, integration}...], pending?} is written before the op and read by back_out, publish,
  commit_files_with_commit_hooks, status and recovery. A state in the one-landing form ({change_id, zone, squash, origin_at_start,
  integration, pending?}, as written before batches) is read as a batch of one, so a landing in flight across the
  upgrade finishes. A batch of one is still written in the one-landing form, so older readers and pins
  see no change. The batch form is written from the second member on. Its readers that name one landing (status's fields, the ops of back_out and publish) take the
  newest member. `pending` is optional and written only while commit_files_with_commit_hooks has one in
  flight (below); each reader resolves it against integration's tip first (resolve_landing_state): at the tip, it is
  the newest member's integration; elsewhere it is dropped. The caller puts the integration folder on the new commit
  (folders move_folder_with_receipts).
- `read_landing_batch(git) -> Result<Option<Vec<BatchMember {change_id, zone}>>, LandingStateError>`: the
  batch's members in landing order, from the resolved state, or None with no state. It reads and writes nothing
  else. cli reads it after land_batch_checked answers Landed (which member this is), and before publish (the zones that
  after-publish is named for, since publish removes the state). It answers LandingStateError::Git (the repository's
  path and the git error) when the common dir cannot be found; reading the state answers Read or Corrupt.

## A landing on a resolution (ADR 0083)
`land_batch_checked_with_resolution(git, refs, squash, resolution: &Oid, actor, rule, receipts) ->
Result<Settled<EvidenceChecked<ResolvedLandAnswer>>, LandError>`, where `ResolvedLandAnswer` is
`Batch(BatchLandAnswer) | NotConflicted | OutsideConflicts {paths}`. It is land_batch_checked_settling's twin, so
cli's matches on BatchLandAnswer keep building. It lands a squash whose landing merge conflicts on a commit that
resolves that conflict, made by whoever the landing script names; who may resolve at landing, and which conflicts,
is the caller's rule (00-index).
- It decides as land_batch_checked_settling does, in the same order. NoRule comes first. Repeat answers Landed and
  reads no resolution. Resume lands the state's commit. Busy and ZoneInBatch are as before, inside Batch; no
  landing state where one is needed is `Err(LandError::NoLandingState)`, as land_batch_checked_settling gives it (as
  built). The evidence gate is the squash's, as before (10-evidence): the resolution needs no evidence of its own.
- `settled` names the paths the landing merge settled for every new landing's answer: Landed, and also
  NotConflicted and OutsideConflicts, which land nothing, as a plain landing's Conflicted names them (as built).
- A new landing (Fresh, or Append onto the batch tip) builds its target onto that commit as
  land_batch_checked_settling does, with the receipt paths settled to the side merged onto:
  - A fast-forward, or a merge that is clean: NotConflicted, nothing written but the objects its target leaves (a
    clean merge's commit object, on no ref, as built). A landing that does not conflict takes no resolution, and
    lands with a plain `ccwuji land`.
  - Conflicted, with the files F left after settling: the resolution's tree R is read with gitio `tree_of`. Every
    path where R differs from the conflicted merge's tree (gitio `changed_files`) must be one of F. Any other:
    OutsideConflicts naming each, nothing written but the objects merge-tree and the reads leave. F holds no path
    that is not UTF-8: gitio's merge_tree refuses one as a Git failure (SPEC-gitio) before any resolution is read.
  - The outside check comes first. A folder in R at a path of F holds files at paths below it, which are outside
    F, so it is OutsideConflicts like any other change outside F: exit 3 in cli, with a next its maker can act on.
    Only a gitlink or an empty folder at a path of F passes that check, since changed_files lists only that path
    for either (as built; a tree written by hand can hold an empty folder, as git's own commands never do). It is
    LandError::Git, gitio tree_entry_typed's NotABlob error naming the path and its kind, refused before the
    landing state is written, so nothing is written but git objects. A landing
    takes no gitlink resolution: that conflict goes back to the zone, where join's resolve takes one (SPEC-join
    WO-join-3).
  - Otherwise the landing merge commit is written as a clean merge's is, with tree R: parents [the commit landed
    onto, squash], message `land <change id> (<zone>)`. The reviewed squash is never rewritten, so an approval
    naming it still names what landed. The resolution commit itself goes on no branch: only its tree lands. Wuji
    reads no file's content, so what R holds at the paths of F is the resolver's.
  - Then the landing state is written with the new member, which carries the resolution (below). One `land` op
    moves integration, through oplog apply_with_values with the values `resolution` (the resolution commit), then
    `resolved <path>` for each path of F in merge-tree's order, its value R's blob at that path or `none` where R
    has none. Landed, inside Batch.
- **The member records it.** LandingMember gains `resolution: Option<Resolution {commit, paths}>`, paths being F.
  In landing.json a resolved member adds `"resolution":"<hex>","resolved":[<path>,...]` after its `integration`
  (in the one-landing form, before `pending`). The keys are written only for a resolved landing, so every other
  state is written and read byte for byte as before.
- Resume, whichever form runs it, takes the op's values from the state's newest member. So a resolved landing
  killed between its state and its op is recorded alike when the repeat lands it.
- Who names it:
  - `read_landing_resolutions(git) -> Result<Option<Vec<(String, Oid)>>, LandingStateError>` (as built): each
    member that landed on a resolution, as its change ID's text and its resolution commit, in landing order (empty
    when none did); None with no landing state. It reads the state as read_landing_batch does, with the same
    errors, and writes nothing. BatchMember keeps {change_id, zone}, since cli builds it, so cli's publish answer
    reads the resolutions here (SPEC-cli 06).
  - `read_landing_status`: LandingStatus gains `resolution: Option<Oid>` for the newest member.
  - back_out_batch drops it with the batch, as any member: no change.
  - bisect's culprit_resolution (07) names it from the land op's values.
  - commit_files_with_commit_hooks sits on a resolved member's commit as on any member's.
- Tests (ZIT, landing_zit): a conflicting squash lands on a resolution that changes only conflicted files, its
  merge commit holding R with parents [integration, squash] and the landing message, and the state and the op
  recording the resolution; a fast-forward and a clean merge are NotConflicted, nothing written; a resolution that
  differs outside F is OutsideConflicts naming the path, nothing written; a squash lacking evidence is
  EvidenceMissing, nothing written; a repeat answers Landed; a kill between the state and the op, then a plain
  repeat, records the same values; back_out drops a resolved member with its batch.

## commit_files_with_commit_hooks(git, refs, paths, message, actor) -> Result<CommitFilesAnswer, HookedCommitFilesCommitError> (the hookless commit_files removed; on ccvcslib q74, ADR 0020)
- `HookedCommitFilesCommitError::{CommitFiles(CommitFilesError) | Refused(gitio::HookedCommitRefusal)}`.
- `git` is rooted at the integration folder; the caller holds lock `land` and has run recover. Refused, nothing
  written: no landing state (NotLanding); the state, resolved, names another commit than integration's tip (NotLanded);
  the folder's HEAD is not at the tip (FolderOffTip).
- snapshot commit_paths (SPEC-snapshot WO-snapshot-5) writes one commit of the tip's tree with `paths` as the folder
  has them, one parent (the tip), the caller's message, no Wuji trailers; its Paths refusals pass through as Paths,
  its HookRefused as Refused. Same: no op, nothing moved.
- Committed: the state is written with `pending` = the commit; one `land-commit-files` op (the newest member's
  change ID, through apply, so the guard passes it) moves integration from the tip to the commit; the state is
  written again with the newest member's integration = the commit and no pending. A kill on either side of the op
  is read from the ref (above).
- It stays inside the batch: the next land appends onto it; publish pushes it with the batch; back_out moves
  integration to origin_at_start and drops it with the batch; a repeat of land with the newest member's squash
  answers Landed. Bisect names such a commit as itself (07).
- Hooks: its commit is made through gitio commit_with_hooks (SPEC-gitio "Commit hooks"): pre-commit and commit-msg
  run as git runs them. The committed message is the one commit-msg leaves.
- Same runs no hooks and moves nothing: no commit, no ref, no op, no landing-state write (snapshot may store blobs).
- A refusing hook: Refused(HookedCommitRefusal) with the hook's name, exit code (128 plus the signal for a hook
  killed by one) and output; no commit, no landing-state write, no op, integration unmoved, the folder's index
  untouched.
- Every other refusal: the commit_files steps' own, and snapshot's Paths(e) as CommitFiles(CommitFilesError::Paths(e)).

## back_out_batch(git, refs, actor) -> BatchBackOutAnswer::{BackedOut {change_id, change_ids} | NothingToBackOut}
- `back_out(git, refs, actor) -> BackedOut {change_id} | NothingToBackOut` keeps its single-landing answer type. It
  acts as back_out_batch does and names only the newest member.
- A failed integration test: one op moves integration back to origin_at_start (integration is not in the
  protected list), with the newest member's change ID. The landing state is removed. BackedOut names every
  member's change ID in landing order (`change_ids`), and the newest member's alone (`change_id`). The squashes and their refs are untouched, so each keeps its change ID.
  Integration already at origin: NothingToBackOut.
- The whole batch goes; there is no partial back-out. The script lands again the members that stand, in the same
  order, after a failure and after OriginMoved alike. The same applies when a set member
  is Conflicted after members before it landed (integration goes back to before the set): back out,
  then land again the batch's members that came before the set. No test has run yet at that point, so landing
  them again costs only their merges.

## Tests
ZUT: fast-forward or merge decision; the repeat, resume, append (none onto a tip at origin), fresh, ZoneInBatch and
Busy decisions; state encode/decode, the one-landing form included, and a batch of one written in it.
ZIT: land_batch_checked of another zone's squash while integration is at a landing's tip appends it
(three_zones_append_in_order); a squash off the batch tip with integration off origin is Busy and writes nothing
(off_tip_is_busy_with_newest_member).
ZIT: three squashes from three zones land as one batch (each a merge onto the one before); a conflicting
middle one moves nothing and the third still appends; a commit_files_with_commit_hooks commit on the batch tip, then the next append
merges onto it; back_out drops all of them; a kill between the state write and the op of the second member, then
recover and repeat, lands it once.
RIT (Nagatha): fast-forward landing; merge landing after origin moved; conflict moves nothing; a second landing is
Busy; back_out restores integration; a kill between state and op, and after the op, then recover and repeat.
