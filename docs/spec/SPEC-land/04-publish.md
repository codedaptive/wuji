# WO-land-4: publish

## publish_with_push_judged_recorded(git, refs, actor, push, catch_up, rule) -> Result<PublishJudged, PublishRecordedError>
`PublishJudged` is `Checked(CheckedPublish<Published {origin} | OriginMoved {found} | NothingToPublish>)`,
`RemoteBehind {found, expected}` (`found` None: the remote has no origin branch) or `RemoteDiverged {found,
expected}` (step 1, ADR 0059). `PublishRecordedError` is `Publish(PublishError)` or `PushNotRecorded {op_id,
pushed}` ("A push not recorded" below). Push on or off (below); a None rule is NoRule before anything is read
(10-evidence). It is the entry point cli calls for publish (ADR 0059, the names as built).
- publish_with_push_judged, with the same arguments and answers, has every error as PublishError, a push not
  recorded included, as PublishError::Oplog. It is the form cli calls until cli moves to the recorded form. Then
  it has no caller and goes as dead code, and the recorded form keeps its `_recorded` name, which cli calls, as the
  settling forms keep theirs (01).
- publish_checked and publish_with_push_checked, the entry points before them, which answer a remote away from
  expected without judging it, have no caller in cli and go as dead code, and so does the path that does not
  judge, which only they take. The unchecked publish and publish_with_push are gone.
- From the landing state: expected = origin_at_start, new = integration.
- **Evidence** (10-evidence.md, ADR 0031): before step 1, `new` missing a name of the rule's `publish` list, or a
  member squash missing a `land` name, is answered `EvidenceMissing {commit, names}`: nothing pushed, nothing
  moved. Step 1's push carries the evidence refs of `new` and of each member squash with the branch, in one atomic
  push. A repeat that finds the push landed finishes step 2 without checking again.
- Step 1, the remote: one atomic gitio push_labelled to remote: first new -> `refs/heads/<origin_branch>`, lease =
  expected; then each evidence ref of `new` and of each member squash, at its record, lease = absent. The push
  intent's op lists each evidence ref as a creation (old null), so the guard's pre-push allows it (06).
  Refused because the remote is not at expected: the remote's value `found` is judged against expected (ADR 0059).
  - `found` contains expected: OriginMoved, as below.
  - `found` is strictly behind expected (an ancestor of it: the local origin holds commits never pushed):
    RemoteBehind {found, expected}. Nothing is pushed, fetched into the origin or moved (judging's own fetch,
    below, is into `refs/wuji/fetched`), there is no back_out, and the landing
    stays. Publish never pushes commits nobody chose to push. With `catch_up` (cli `--catch-up`), that choice is
    made: the push leases at `found` instead, carrying the local origin's unpushed commits with `new`, and the
    push intent names `found` as the old value. Without it, RemoteBehind is the answer.
  - `found` neither contains expected nor is behind it: RemoteDiverged {found, expected}. Nothing is pushed,
    fetched into the origin or moved, and there is no back_out. Which line stands is a person's call: Wuji moves origin only
    forward and pushes only under its own intent.
  - The details. To judge `found`, publish may fetch it into its private `refs/wuji/fetched`; that
    moves neither origin nor integration. A remote with no origin branch is RemoteBehind with `found` absent
    ("the remote has no <branch>"); `catch_up` then creates it, leasing at absent. `catch_up` carries the evidence
    refs as step 1 does; the unpushed origin commits are not checked again, since each passed the guard's evidence
    check when the local origin moved onto it. Its push intent is keyed and settled on its lease, `found`: a repeat
    that finds it open closes it Done when the remote contains `new`, else Failed, and a remote still behind needs
    `catch_up` again. publish-hotfix judges its remote the same way, with its own `catch_up` (11 "Step 1").
  OriginMoved: fetch the remote branch, one apply_protected op
  fast-forwards the local origin branch to it, back_out, and the answer says to land again. A
  fetched commit lacking a `publish` name of the rule is not taken in: `OriginUnevidenced {found, names}`, with no
  fast-forward and no back_out (10-evidence.md "Where it is checked", ADR 0038).
- Step 2, the local origin branch: one apply_protected op, expected -> new (a fast-forward by construction;
  anything else is refused). Then the clean-up (finish_publish). For each member of the batch in landing order,
  when `refs/wuji/squash/<zone>` still holds that member's squash, one `publish-squash` op with its
  change ID deletes it. A ref already gone, or holding another commit (the zone squashed again during the landing),
  is left alone. Then the landing state is removed. A repeat after a kill finishes once. One push and one origin
  move serve the whole batch. The push and origin ops carry the newest member's change ID.
- The push runs inside a remote intent opened through oplog's remote-intent entry point (WO-oplog-13);
  publish closes it with
  close_intent from the push's answer. recover leaves it open.
- **A push not recorded.** Writing the intent failing is the op log's error, as now: nothing was
  pushed. Closing it failing after the push answered (a held `oplog` included) is its own answer,
  PublishRecordedError's `PushNotRecorded {op_id, pushed}`, `pushed` saying whether the remote took `new`. It is the
  answer whenever
  that close fails, a refused push included: PushRefused, and the judging of a refused push, are not answered
  then (`pushed` false), since the repeat reads the remote again. The intent stays open, the
  local origin has not moved, and the next publish settles the intent from the remote and finishes (the kill
  case below). cli: exit 5, `the push ran (pushed | refused) but the op log did not record it`, next `ccwuji
  publish`. publish-hotfix's push, which shares the push step, answers the same (11). It covers this run's own
  push only. A repeat that fails to close an intent an earlier run left open ran no push: that is the op log's
  error, `Publish(PublishError::Oplog)`, as now, the intent still open for the next publish.
- Kill between step 1 and 2: the repeat finds its open push intent by its key, reads the remote, closes the intent
  (Done when the remote contains `new`, Failed at `expected`), then skips the push when the remote contains `new`
  and finishes step 2.
  Status and the landing state report an open push intent: "a publish was interrupted; next: ccwuji publish".
- After a push error, publish re-reads the remote; not at `expected` is judged as above (OriginMoved,
  RemoteBehind or RemoteDiverged; the guard's pre-push may refuse before git's lease does), unless the remote
  contains `new` (next line). With `catch_up`, a kill between the steps closes the intent Failed at `found`.
- A remote at or past `new` (`new` is the remote's tip or its ancestor): the push landed. Published {origin: new}, the
  local origin fast-forwards to `new` and the clean-up runs; the remote's later commits are not publish's to take
  in. Only a remote that does not contain `new` is OriginMoved.
- Local origin already at `new`: step 2 ran. With this publish's push intent closed Done, the remote was at `new`;
  finish the clean-up and answer Published (pushed) without reading the remote. With no push intent, the run
  that moved it was a push-off run: finish its clean-up without a push and answer Published (not pushed); a repeat
  finishes the run that was started.
- Origin is never moved backward by any path here.

## publish with push off
- The caller passes push = false (cli `ccwuji publish --no-push`): for a repository whose published branch is itself
  the gated one, where a check comes between the publish and the push, which then comes from the checker's own clone.
  A team whose base is develop uses the plain publish.
- Step 1 does not run: no push, no remote intent, the remote is not read.
- A push intent of this publish still open (a push-on run killed between its steps): refused, nothing changed; next
  `ccwuji publish`, which reads the remote and closes it.
- Step 2 as above: one apply_protected op, local origin expected -> new, then the clean-up op.
- Local origin already at `new`: the clean-up, Published (the repeat after a kill between step 2 and the clean-up).
- Local origin anywhere else: OriginMoved {found: the local value}, back_out, land again; nothing is fetched.
- The answer says whether it pushed (cli JSON `pushed`): true only when this publish's push intent closed Done,
  false otherwise, on either verb.

## Tests
ZUT: the step decision from (remote value, local value, state).
ZIT: a batch of two publishes with one push and deletes both squash refs; a member's ref moved by a re-squash
during the landing is left; a kill between two publish-squash ops, then a repeat, deletes the rest once.
RIT (Nagatha): publish moves remote and local; a remote moved by someone else gives OriginMoved, integration back
on the fetched origin, nothing lost; a kill between the steps, then a repeat finishing once. ZIT (land, ADR 0059):
a remote behind the local origin is RemoteBehind with nothing moved, then publish with catch_up pushes and
publishes; a remote diverged from it is RemoteDiverged with nothing moved; neither ends on a Protected refusal.
