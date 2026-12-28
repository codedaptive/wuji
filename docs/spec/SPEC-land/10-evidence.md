# WO-land-10: evidence leaves Wuji (ADR 0191; ADR 0031 for what it was)

Wuji judges no evidence. Whether a commit may land, publish or be hotfixed is the caller's policy, evaluated by
ccwkolib from the caller's own results (SPEC-separation "Evidence and promotion policy leave develop now"). Wuji
still runs no tests and reviews no code, and it never interprets a result.

## What is gone
- The record: record_evidence, evidence_for, decode and encode of `evidence.json`, the name rule
  (is_evidence_name), EvidenceRecord, EvidenceEntry, EvidenceFile, RecordEvidenceAnswer and EvidenceError. Wuji
  writes no ref under `refs/wuji/evidence/` and makes no op of kind `evidence-record` or `evidence-fetched`.
- The rule: the config keys `evidence` and `hotfix`, EvidenceRule, HotfixRule, EvidenceStage, EvidenceGap,
  missing_evidence, missing_names and their text forms.
- The checks: EvidenceChecked and CheckedPublish with NoRule, EvidenceMissing and OriginUnevidenced, in land (03),
  publish (04) and publish-hotfix (11).
- The transport: no push carries an evidence ref; no fetch takes one into `refs/wuji/fetched/`; no evidence ref goes
  under `refs/wuji/incoming/` (publish's and publish-hotfix's incoming commit ref stays with those verbs, 04, 11).
- The verbs `ccwuji evidence add` and `ccwuji evidence list` (SPEC-cli 06), and init's rule options (SPEC-cli 01).

## What stays
- **Records already written** stay as written: plain git refs under `refs/wuji/evidence/`, readable with git. No
  verb reads, rewrites or deletes them; `uninit` treats them as SPEC-cli 09 says.
- **The guard's record rule** (06): every line on a ref under `refs/wuji/evidence/` is refused, except a pack's.
- **Undo's refusal** of any op that moves a ref under that prefix (SPEC-oplog), so an old `evidence-record` or
  `evidence-fetched` op in the log is still never undone.
- wuji-types' `EVIDENCE_PREFIX` (`refs/wuji/evidence/`) is the one name both read. Nothing else of the record's format
  stays.
- **A config that still holds an `evidence` key** (SPEC-cli 01 "Config"): the reader still accepts the key, whatever
  its value, and ignores it, so no verb refuses a repository a caller set up. A config rewrite (init `--replace`,
  zone set) keeps its value exactly as read, since it is the caller's record (ADR 0191: no record deleted). Nothing
  else reads it. Every other unknown key is still refused, as now.

## Tests
- The evidence tests go with their code (global rule 1: a test whose code is gone is deleted).
- ZIT (land zone): land, publish and publish-hotfix run in a repository with no `evidence` key, and in one whose
  config still holds one, with the same answers, writing nothing under `refs/wuji/evidence/`.
- The guard's and undo's rows are 06's and SPEC-oplog's.
