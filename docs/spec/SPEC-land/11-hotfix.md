# WO-land-11: a hotfix publish (ADR 0048)

A fix that cannot wait for the batch is published on its own: one commit on origin's tip, with its own evidence,
moved by Wuji as a publish moves origin, while a batch in flight stays as it is. A hotfix is not a landing: it takes
no place in a batch and waits for none. Which checks a hotfix needs, and who may publish one, are the caller's.

## The rule's hotfix names
- The config's `evidence` key gains an optional `hotfix` list (SPEC-cli 01 "Config"): the items each hotfix commit
  must hold, each a name or names joined by `|` as in every list of the rule (10 "The rule", ADR 0051).
  `HotfixRule {names}` is its own type, so EvidenceRule is unchanged. With no `hotfix` key, a hotfix is refused
  (NoRule): a missing list never means "none". An empty list is the operator's choice to require nothing.
- The guard lets origin move forward to a commit for which every item of the rule's `publish` list holds, or every
  item of its `hotfix` list (06).

## publish_hotfix_checked
`publish_hotfix_checked(git, refs, actor, push, rule: Option<&EvidenceRule>, hotfix_rule: Option<&HotfixRule>,
hotfix: &Oid) -> Result<CheckedPublish<HotfixOutcome>, PublishError>`. The caller holds lock `land` and has run
recover. `HotfixOutcome` is `Published {origin, integration_followed,
pushed}`, `OriginMoved {found}` or `NotOnOrigin {parents, origin}`. CheckedPublish's NoRule, EvidenceMissing and
OriginUnevidenced are as publish's (10). The entry point cli calls takes `catch_up` too and answers step 1's
judging beside that answer, as publish's PublishJudged does (04, ADR 0059), the names as built:
`publish_hotfix_recorded(git, refs, actor, push, catch_up, rule, hotfix_rule, hotfix) -> Result<HotfixJudged,
PublishRecordedError>`. `HotfixJudged` is `Checked(CheckedPublish<HotfixOutcome>)`, `RemoteBehind {found,
expected}` or `RemoteDiverged {found, expected}`, `expected` being O. PublishRecordedError is publish's (04 "A
push not recorded"). publish_hotfix_checked does not judge and answers a push not recorded as PublishError::Oplog.
It is the form cli calls until cli moves to publish_hotfix_recorded. Then it has no caller and goes as dead code,
and the recorded form keeps its name.
- **Read.** The local origin branch O, integration, the landing state and the hotfix's parents.
  - Local origin already at the hotfix: the repeat of a run whose step 2 ran. It finishes as publish's repeat does
    (its push intent closed Done: pushed; none: a push-off run) and answers Published.
  - The hotfix's parents not exactly [O]: NotOnOrigin, nothing read further and nothing moved. Putting the fix on
    origin's tip is the caller's.
  - rule None, or hotfix_rule None: NoRule, before anything is read, as every checked entry answers (10). The
    config never gives a hotfix list without a rule, since `hotfix` sits inside `evidence`. The hotfix lacking a
    name of the hotfix rule: EvidenceMissing {commit, names}, nothing pushed, nothing moved, no push intent opened.
- **Step 1, the remote** (push on): one atomic gitio push_labelled to `remote`, under a remote intent opened as
  publish's is (WO-oplog-13). The hotfix goes to `refs/heads/<origin_branch>` with lease O, then each evidence ref
  of the hotfix at its record, with lease absent. A kill between the steps is finished by the repeat as publish's
  is: it finds the open intent by its key, reads the remote, closes the intent, and skips the push when the remote
  already contains the hotfix.
  - Refused because the remote is not at O: the remote's value `found` is judged against O as publish judges it
    against `expected` (04 "Step 1", ADR 0059), `expected` here being O. Each answer below moves nothing unless it
    says so.
    - `found` strictly behind O (the local origin holds commits never pushed), or the remote has no origin branch
      (`found` None): RemoteBehind {found, expected: O}. Nothing is pushed, fetched into the origin or moved: a remote behind is
      never fast-forwarded into the local origin, which would move it backward. With `catch_up` (cli
      `--catch-up`) that choice is made: the push leases at `found` instead (creating the branch when absent),
      carrying the local origin's unpushed commits with the hotfix and its evidence refs, and the push intent
      names `found` as the old value; it is settled and repeated as publish's catch-up is (04 "The details").
      Publish's own catch-up cannot serve a hotfix, since with no landing in flight publish reads no remote.
    - `found` neither contains O nor is behind it: RemoteDiverged {found, expected: O}. Which line stands is a
      person's call, as in publish.
    - `found` contains O: OriginMoved. The remote branch is fetched with its evidence (10, "Where it is checked").
      Every item of the rule's `publish` list, or every item of the hotfix rule's, must hold for the fetched commit
      F; one for which neither does is OriginUnevidenced {found: F, names: the `publish` items that do not hold},
      and nothing is moved. Otherwise one apply_protected op of kind `publish-hotfix-fetched` fast-forwards the
      local origin to F, and integration follows in it as in step 2. The fetched records are created by
      `evidence-fetched` ops, as publish's catch-up creates them (10). Nothing is backed out. The answer is
      OriginMoved {found: F}; next: put the fix on F, then publish it again.
- **Step 2, the local branches**: one apply_protected op of kind `publish-hotfix` moves the local origin O to the
  hotfix, a fast-forward by construction. It lists the origin move, and integration's when integration follows,
  so it is built by hand rather than as a one-move integration op. Integration follows in the same op when no
  landing is in flight (no landing state) and integration stands at O: integration_followed. A landing in flight
  is left as it is, integration and landing state both. Its publish then finds origin moved and answers
  OriginMoved: back out, land again on the new origin (04).
- The push's and the ops' change ID is the hotfix's Wuji-Change-Id when it carries one. A hotfix without one gets
  a fresh change ID (oplog new_change_id), made once per run for that run's push intent and ops; nothing is written
  to the commit. No op key holds a change ID, so a repeat that names another is harmless.
- **Nothing else moves.** No squash ref is deleted and no landing state is written. Origin is never moved backward,
  so undo does not reverse a hotfix: a hotfix is mended by another hotfix.
- **Push off** (cli `--no-push`), as publish's push off (04): step 1 does not run, so `catch_up` changes nothing.
  A push intent of a hotfix still open is refused, nothing changed, next `ccwuji publish-hotfix <commit>`. Step 2
  runs as above.

## after_hotfix(git, refs, zones, actor) -> Result<Vec<ZoneMove>, AfterPublishError>
After a hotfix no zone was published, so every zone the caller names moves as after_publish moves "every other
zone" (05): join's replay(merge_base(zone tip, origin), zone tip, origin), one op per zone, a conflicted zone left
in place and listed. It is after_publish's own zone move (join's replay_mapped), so each op writes and carries the
zone's replay records as 05 "Replay records" says, and a later after_publish finds a replayed squash-of there.
Receipts settle as 05 "Receipts" says, each ZoneMove carrying its own settled list (ADR 0066).
It sits beside after_publish, which is unchanged. Request folders are not moved here: a request reaches the new
origin at its join, as after any publish.

## Tests
- ZUT: the hotfix's read decisions (repeat, not on origin, evidence missing) as data; integration follows or
  stays.
- ZIT (land zone): a hotfix with no batch moves origin and integration and pushes the hotfix's evidence refs to a
  throwaway bare remote; with a batch in flight it moves origin only, and that batch's publish then answers
  OriginMoved and lands again on the new origin; a hotfix whose parent is not origin's tip, or that lacks the hotfix
  names, moves nothing; with no rule, or no hotfix list, it answers NoRule before reading anything and moves
  nothing; a remote moved by someone else is taken in without a back-out; a kill between the steps,
  then a repeat, finishes once; after_hotfix replays a zone onto the new origin. ADR 0059: a remote behind the
  local origin, and one with no origin branch, are RemoteBehind with nothing moved, then with catch_up the hotfix
  is pushed with the unpushed commits and published; a diverged remote is RemoteDiverged with nothing moved;
  neither ends on a Protected refusal.
- RIT (Nagatha): through the binary with the guard installed: `ccwuji publish-hotfix` passes the guard with only the
  hotfix names recorded, and a direct `git push` of the same commit to origin is still refused.
