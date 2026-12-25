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

## publish_hotfix_recorded
`publish_hotfix_recorded(git, refs, actor, push, catch_up, rule: Option<&EvidenceRule>, hotfix_rule:
Option<&HotfixRule>, hotfix: &Oid) -> Result<HotfixJudged, PublishRecordedError>`, the one hotfix entry point, which
cli calls (the names as built; the earlier form is gone). The caller holds lock `land` and has run recover.
`HotfixJudged` is `Checked(CheckedPublish<HotfixOutcome>)`, `RemoteBehind {found, expected}`, `RemoteDiverged
{found, expected}`, `expected` being O: step 1's judging, as publish's PublishJudged (04, ADR 0059), or
`PushRefused {refname, refusal}` (below, ADR 0106), `refusal` a HotfixRefusal: `Push` carrying the remote's
refusal (git's reason), or `Guard` carrying a guarded local origin's guard or rule text as is (ADR 0114).
`HotfixOutcome` is `Published {origin, integration_followed, pushed}`, `OriginMoved {found}` or `NotOnOrigin
{parents, origin}`. CheckedPublish's NoRule, EvidenceMissing and OriginUnevidenced are as publish's (10).
PublishRecordedError is publish's (04 "A push not recorded").
- **Read.** The local origin branch O, integration, the landing state and the hotfix's parents.
  - Local origin already at the hotfix: the repeat of a run whose step 2 ran. It finishes as publish's repeat does
    (its push intent closed Done: pushed; none: a push-off run) and answers Published.
  - The hotfix's parents not exactly [O]: NotOnOrigin, nothing read further and nothing moved. Putting the fix on
    origin's tip is the caller's.
  - rule None, or hotfix_rule None: NoRule, before anything is read, as every checked entry answers (10). The
    config never gives a hotfix list without a rule, since `hotfix` sits inside `evidence`. The hotfix lacking a
    name of the hotfix rule: EvidenceMissing {commit, names}, nothing pushed, nothing moved, no push intent opened.
  - **An attached checkout** of the origin branch (04 "An attached checkout of a branch that moves", ADR 0157):
    after the evidence check and before the first write, on every run, a repeat included, the same check as
    publish's, here and, into a guarded origin, in the origin under its `land`. Any path: `CheckedOut {branch,
    paths}`, nothing pushed, no intent opened, nothing moved. Integration, which follows the hotfix, is not
    checked: its folder follows it (SPEC-cli 06).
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
- **Step 1 into a guarded origin on this machine** (ADR 0106, ADR 0121; publish's step 1 is the same, 04). When the config's `remote` is a local repository and
  that repository has Wuji's guard installed, the atomic push of step 1 cannot work: the origin's own guard lets
  its origin branch move only under an intent in the origin's own op log, and lets an evidence ref be created only
  by an op there (06, 10), so a push from the clone is refused on both. In that case Wuji writes into the origin
  itself, and step 1 is this, still inside the clone's remote intent, which names the same move:
  - **Which remote.** `remote`'s push URL (`git remote get-url --push`, the first) is local when it is a path
    (absolute, or relative to the clone's top as git reads it) or a `file://` URL: git's local transport. The
    origin is guarded when `<its common dir>/wuji/guard.json` exists. Any other URL (ssh, https, git) is pushed as
    above, branch and evidence refs in one atomic push: Wuji cannot write into a repository it cannot open, and a
    remote that refuses is answered as PushRefused (below). An unguarded local origin is pushed as above too.
  - **The origin's lock, then its rule** (ADR 0121, Kong #18419). Before the clone's remote intent is opened and
    before anything is pushed, Wuji opens the origin as its own repository (its store, its op log, its config's
    evidence rule), takes its lock `land` and runs its recover, as any verb that moves its refs does. It holds that
    lock through the rest of step 1. Under it, Wuji reads the origin's evidence rule and judges the hotfix by it as
    the guard does (missing_names over its `publish` and `hotfix` lists, 06), over the records the hotfix will hold
    there: those step 1 carries and those already in the origin. When neither list holds, the answer is PushRefused
    with `refname` the origin branch and `refusal` Guard `the origin's rule lacks <items>` (10 "In text"), or `the
    origin has no evidence rule` when it has none. The lock is released; nothing is pushed, no intent is opened, and
    nothing is written in either repository, so the reason never has to be read from a hook's output.
  - **The objects**, under the origin's lock. One atomic gitio push_labelled to `remote` carries the hotfix to
    `refs/wuji/incoming/<hotfix>/commit` and each evidence ref of the hotfix to
    `refs/wuji/incoming/<hotfix>/evidence/<name>`, each with lease absent; a ref already there holding the same
    object is left (a repeat). The guard lets these through: they are neither a guarded branch nor an evidence ref.
  - **In the origin**, still under its lock `land`:
    1. For each incoming evidence ref whose record is absent from the origin, one op of kind `evidence-fetched`
       creates `refs/wuji/evidence/<hotfix>/<name>` at it (10), as publish's catch-up creates fetched records. A
       record already there stands.
    2. One apply_protected op of kind `publish-hotfix-received` moves the origin's `refs/heads/<origin_branch>`
       from O to the hotfix, O being the lease step 1 would have used. The origin's guard decides the op as any
       move of its origin branch: under this op's intent, and only when the origin's rule holds for the hotfix. The
       rule was judged under this same lock, so the guard refuses here only when the origin's config.json is
       rewritten while step 1 holds the lock (no config write takes `land`: init takes no lock, and zone set takes
       `folders`, SPEC-cli 05). That is PushRefused
       (Guard, the guard's why as is). The incoming refs are cleared (3). The records made in 1 stand: the guard
       lets no one delete an evidence ref (06), and each is a true record of the hotfix's evidence. This is the one
       refusal that leaves anything in the origin. This is no origin verb and no hook of
       the origin's: it is the clone's own ccwuji acting in a store it can open, as `ccwuji` acts in any repository
       it runs in. Its
       integration branch, landing state and folders are the origin's and are not touched.
    3. One op of kind `incoming-cleared` deletes `refs/wuji/incoming/<hotfix>/`.
    Then the origin's `land` is released and the clone's remote intent is closed from what the origin's branch
    holds, as from a push's answer: Done when it is the hotfix.
  - **The origin's branch is not O** when the origin is read under its lock: nothing is moved there, the incoming
    refs are cleared, and the value found is judged as a refused lease is (RemoteBehind, RemoteDiverged,
    OriginMoved, above).
  - **The origin's `land` held**: exit 4, naming the holder and since when. On a first run nothing is opened or
    pushed yet. On a repeat the clone's open intent is left open for the next repeat.
  - **A kill** anywhere in step 1 is finished by the repeat as above: it finds the clone's open intent, then keeps
    step 1's order: it takes the origin's `land`, runs the origin's recover, and only then reads the origin's branch.
    When the branch holds the hotfix, the repeat closes the intent and skips step 1; otherwise step 1 runs again,
    and each of its ops is repeat-safe (records already there stand, incoming refs already there are left).
- **PushRefused** (ADR 0106). A push of step 1 that the remote refuses for a reason other than its lease (a hook,
  its guard, git's own words) answers `PushRefused {refname, refusal}`, with promote's name and fields (14; promote's `refusal` stays gitio's
  PushRefusal, this one is a HotfixRefusal): `refname` the first
  ref git reports refused, `refusal` git's reason for it with the remote's own lines (`remote: ...`), which the
  push's answer carries through gitio from ccvcslib (the hook's stderr; today only git's summary line is kept, and
  until both carry it `refusal` is that line). So is a move
  in a guarded local origin that its guard refuses (`refusal` Guard, the guard's why as is). Only a guarded local
  origin gives Guard; a guard hook on an ssh, https or git remote is a Push refusal (ADR 0114). Nothing local is moved; step 2 does
  not run; the clone's intent is closed Failed. cli: exit 3, the line `<remote> refused <refname>: <refusal>`.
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

## after_hotfix_settling(git, refs, zones, actor, receipts) -> Result<Vec<Settled<ZoneMove>>, AfterPublishError>
The entry points (as built) are `after_hotfix_settling` and its twin `after_hotfix_pausing` (05), each zone a
ZoneRequests; the plain `after_hotfix` is gone, and "after_hotfix" here names the step both run.
After a hotfix no zone was published, so every zone the caller names moves as after_publish moves "every other
zone" (05): join's replay(merge_base(zone tip, origin), zone tip, origin), one op per zone, a conflicted zone left
in place and listed. It is after_publish's own zone move (join's replay_mapped), so each op writes and carries the
zone's replay records as 05 "Replay records" says, and a later after_publish finds a replayed squash-of there.
Receipts settle as 05 "Receipts" says, each ZoneMove carrying its own settled list (ADR 0066).
It sits beside after_publish_settling, which is unchanged. Request folders are not moved here: a request reaches the new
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
- Through the binary, in cli's across-kits tests (gap_verbs hotfix; ADR 0106, since the guard is the cli's hook),
  a clone of a throwaway origin with the guard installed in the origin: a hotfix from
  the clone moves the origin's branch, creates its evidence records there by `evidence-fetched` ops and leaves no
  `refs/wuji/incoming/` ref; the same hotfix lacking a name of the origin's rule is PushRefused naming
  `refs/heads/<origin_branch>` and the items it lacks, with nothing pushed and nothing written in either repository
  (no incoming ref, no record, no op in the origin's log, no intent in the clone's; ADR 0121); the origin's branch moved
  by someone else is judged as a refused lease; a kill after the incoming push, then a repeat, finishes once; an
  origin without the guard is pushed as before. A bare remote whose hook refuses a ref is PushRefused naming it.
- RIT (Nagatha): through the binary with the guard installed: `ccwuji publish-hotfix` passes the guard with only the
  hotfix names recorded, and a direct `git push` of the same commit to origin is still refused.
