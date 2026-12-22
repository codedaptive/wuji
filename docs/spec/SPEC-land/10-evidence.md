# WO-land-10: evidence, bound to the exact commit (ADR 0031)

"Keeps the main branch clean" must be true in Wuji itself.
Land and publish take a configured evidence rule and refuse without it, bound to the exact integration commit
being published; the guard enforces the same. Wuji still runs no tests and reviews no code: the caller proves and
reviews, then records that it did, and Wuji refuses to move the origin branch without that record. The protected
branches beyond it (14, ADR 0103) carry no evidence rule: promote checks none.

## An evidence record
- One record says that one named piece of evidence holds for one commit: `name` (lowercase letters, digits and
  `-`, 1 to 40 characters, e.g. `approval`, `ccjin-proven`), `commit` (full object ID), `tree` (that commit's tree),
  `actor`, `time` (UTC, RFC 3339), `detail` (one line of text, may be empty) and `file` (the attached file's name
  and size, or null).
- Stored in git, so plain git can read it: ref `refs/wuji/evidence/<commit>/<name>` points to a commit object with
  no parent whose tree holds `evidence.json` (the record, written as oplog's JSON writer writes) and, when a file
  was attached, that file as `attachment`. Its message is `evidence <name> for <commit>`.
- A record is written once and never moved. Writing the same name for the same commit again: the same `detail`
  and the same attachment bytes is already done (exit 0); anything else is refused (exit 3), naming the record
  that stands. There is no replace and no delete verb; sweep leaves these refs alone.
- `record_evidence(git, name, commit, actor, detail, file: Option<&EvidenceFile>) -> Result<RecordEvidenceAnswer,
  EvidenceError>`. `EvidenceFile {name, bytes}`: the name goes in the record's `file`, the bytes into the tree as
  `attachment`. It writes the objects (gitio `write_blob` for `evidence.json` and the attachment, `tree_of_files`,
  then `commit_tree` with no parent), then creates the ref through one oplog op of kind `evidence-record`, key
  `evidence-record:<ref>:<record commit>`, with expected old value "absent", so two writers racing for one name and
  commit cannot both win.
  - `RecordEvidenceAnswer`: `Recorded {refname}`; `AlreadyRecorded {refname}` (the same detail and attachment
    bytes stand, nothing written); `Differs {refname, standing}` (the entry that stands, nothing moved).
  - `EvidenceError`: `BadName` (not the name rule) and `BadDetail` (a line break) before git runs; `Git` (reading the
    commit or the standing record, or writing the objects); `Oplog` (creating the ref).
- `evidence_for(git, commit) -> Result<Vec<EvidenceEntry>, GitError>` reads every ref under
  `refs/wuji/evidence/<commit>/`. `EvidenceEntry` is `Record(EvidenceRecord)` or `Unreadable {name, refname, why}`.
  A record whose `commit` or `tree` does not match its ref's commit and that commit's tree is not evidence: it is
  Unreadable and counts as missing. Each record's objects are read with their own gitio `object_bytes` call, so a
  record whose objects are gone, or whose `evidence.json` cannot be parsed, is that record Unreadable (counted as
  missing), never a failure of the whole answer.

## The rule
- Repository config (SPEC-cli 01 "Config") key `evidence`: `{"land": [<item>...], "publish": [<item>...]}`.
  - **An item** is one name, or two or more names joined by `|` with no spaces, such as
    `ccjin-proven|g7-passed|comments-only` (ADR 0051). Each name follows the name rule above, so `|` is never part
    of a name. An item holds for a commit when any one of its names has a readable record for it; a plain name
    holds when that name does. Every item of a list must hold. So a list asks for all of its items, and an item for
    any one of its names. The caller records which name applies; Wuji asks only that one does.
  - `land`: each item must hold for every squash commit land_batch_checked takes, before it touches integration.
  - `publish`: each item must hold for the exact integration commit publish would push (the batch tip), and each
    `land` item must still hold for every member squash of that batch.
  - Example, Bob's: `{"land": ["approval"], "publish": ["ccjin-proven"]}`: a reviewer approves each squash, and
    ccjin's proof is recorded for the integration commit the tests ran on.
  - `hotfix` (optional; 11-hotfix.md, ADR 0048): each item must hold for a hotfix commit before
    a hotfix publish (11) moves origin to it. It is read as its own `HotfixRule {names}`, so EvidenceRule is
    unchanged. With no `hotfix` key, a hotfix is refused (NoRule); `--require-none` writes it empty too.
  - The types are unchanged: EvidenceRule's `land` and `publish` and HotfixRule's `names` hold the items as written,
    `|` and all. Every reader of a list judges an item by the one rule above: missing_names (so missing_evidence,
    land, publish and the hotfix's checks), and the guard (06).
  - **An empty name** never holds, since no record has one (the name rule). So an item written `a|` holds by `a`
    alone, and a lone `|` never holds. init refuses such an item (SPEC-cli 01); the config's reader takes an item
    as written, so in one put in the config by hand an empty name is never what lets a commit through.
  - **In text** (the guard's refusal, 06; cli's texts, SPEC-cli 06): a missing item with alternatives reads `one of
    <a>, <b>`, a plain name reads as itself. The items a text lists are separated by `, `, or by `; ` when any of
    them has alternatives: `approval; one of ccjin-proven, g7-passed`. A list of plain names reads as before
    (`approval, ccjin-proven`). JSON keeps each item as written.
    - An item's empty names are left out of its text, since none can hold. What is left decides how it reads: two
      or more names read `one of <a>, <b>` and count as alternatives; one name reads as that plain name (`a|`
      reads `a`, with no `one of` and no `; ` on its account); none (a lone `|`, or `||`) reads as written.
- `missing_evidence(git, rule: &EvidenceRule, stage: EvidenceStage, commits) -> Result<Vec<EvidenceGap>,
  GitError>`, `EvidenceRule {land, publish}`, `EvidenceStage::{Land | Publish}`, `EvidenceGap {commit, name}`:
  the stage's items each commit lacks, read with `evidence_for`; `name` is the item as written. missing_names
  answers the items that do not hold, in rule order, each as written.
- With no `evidence` key in the config, land and publish refuse (exit 3): no evidence rule is set; next: set one
  with `ccwuji init --require-land <name> --require-publish <name> --replace`, or `--require-none`. Both lists
  empty is the operator's explicit choice to require nothing; land, publish and `ccwuji guard status` then say
  "no evidence required by this repository's rule" on every answer. A missing key never means "none".

## Where it is checked
- **The checked entries.** `land_batch_checked` answers `EvidenceChecked<T>::{Done(T) | NoRule | EvidenceMissing
  {commit, names}}`; `publish_with_push_judged_recorded` (push on or off) answers, inside its `Checked` (04),
  `CheckedPublish<T>::{Done(T) | NoRule | EvidenceMissing {commit, names} | OriginUnevidenced {found, names}}`.
  Each takes `rule: Option<&EvidenceRule>`: None (no `evidence` key) is NoRule before anything is read. `names` are
  the items that do not hold, as written, in the rule's order (a "missing name" below is such an item). cli calls
  only these entries for land and publish.
- land_batch_checked (03): after Repeat and Resume are decided and before any write, a squash missing a `land` name is
  refused: `EvidenceMissing {commit, names}`, nothing written. Repeat and Resume are not re-checked: they finish a
  landing already allowed.
- publish, in both its forms (04): before step 1 (before step 2 with push off), the batch tip
  missing a `publish` name, or a member squash missing a `land` name, is refused: `EvidenceMissing` for the first commit lacking any (the tip's `publish`
  names first, then each member's `land` names in landing order), nothing pushed, nothing moved, no push intent
  opened. A repeat that finds its push intent open and the push
  landed finishes step 2 without re-checking: the evidence was checked before that push.
- The push (04 step 1) carries the evidence refs of the batch tip and of each member squash with the branch, in one
  atomic push, so the remote holds the same binding. A publish or a hotfix into a guarded origin on this machine is
  the exception (04 and 11, ADR 0106, ADR 0121): its records reach the origin as incoming refs, and the origin's own
  `evidence-fetched` ops create them there, since the origin's guard lets only its own op create a record.
- The guard (06) refuses a move of the origin branch, local or pushed to `remote`, to a commit that is not an
  ancestor of its old value unless the `publish` rule holds for that commit; and it refuses any move of a ref under
  `refs/wuji/evidence/` except its creation by Wuji's own op (WUJI_OP, as for the branches).
- publish's catch-up after OriginMoved (04 step 1) fetches the evidence refs of the remote's commit F with the
  branch, to `refs/wuji/fetched/evidence/<F>/<name>`; each record absent locally is then created at
  `refs/wuji/evidence/<F>/<name>` by one oplog op of kind `evidence-fetched`, never by the fetch itself, since the
  guard lets only Wuji's own op create a record. A local record already there stands. A remote commit without the
  `publish` evidence is not taken in: `OriginUnevidenced {found, names}` (ADR 0038), exit 3. The local origin
  branch stays and nothing is backed out, so the landing stays in flight. The answer names `found` as published
  without evidence and the `publish` names it lacks; next: record them (`ccwuji evidence add <name> <found>`) once
  it is proven, or ask whoever pushed it, then `ccwuji publish` again, which meets the moved remote with its
  evidence and answers OriginMoved as usual.
- Nothing else is gated: squash, would-merge, rereview and after-publish read and write as before.

## Tests
- ZUT: `missing_evidence` over records and rules (names missing, a record whose tree does not match, both stages);
  the record's JSON; the name rule. Items (ADR 0051): `a|b` holds with only `b` recorded and is missing, as written,
  with neither; an unreadable record of `a` does not hold it; a list of a name and an item needs both.
- ZIT (land zone): record, repeat, a differing repeat refused; land refused without `approval` and allowed with it;
  publish refused without `ccjin-proven` on the batch tip, and refused when a member's approval is missing; the
  push carries the evidence refs to a throwaway bare remote.
- RIT (Nagatha): through the binary, a guarded repository: `git update-ref` of the origin branch to an evidenced
  commit is still refused (only Wuji moves it); `git update-ref refs/wuji/evidence/...` is refused; publish without
  the rule's evidence exits 3 with nothing pushed.
