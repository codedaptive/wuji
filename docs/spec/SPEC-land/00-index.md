# SPEC land: index

Crate `land` depends on join and snapshot, and on gitio and oplog below them. One file per order here.

Rules for every order:
- `LandRefs {origin_branch, integration_branch, remote}` comes from the caller on every call. Wuji holds
  no default names. The protected branches are the origin branch and each branch guard.json's `protected` list
  names (06, ADR 0103); integration is guarded but may go back to origin. The origin branch moves by publish, and
  a listed branch only by promote (14).
- The caller (cli) holds lock `land` and has run oplog recover, reads folder records, and moves folders.
  land moves refs only, every move through oplog apply or apply_protected, with its expected old value.
- Who may land and in what order are the caller's. Whether a squash is approved and the
  integration commit proven is the caller's to decide and to record; land and publish refuse a commit that lacks
  the evidence the repository's rule names (10-evidence.md, ADR 0031). land checks only what git can show: the
  evidence records are git refs.
- Tests: ZUT for decisions and parsers on data; RIT (Nagatha) on throwaway repositories, with a throwaway
  bare repository as the remote.

| Order | File | Needs first |
|---|---|---|
| WO-land-1 squash, would-it-merge | 01-squash.md | nothing new: can start now |
| WO-land-2 re-review diff | 02-rereview.md | nothing new |
| WO-land-3 land, back out | 03-land.md | WO-land-1 |
| WO-land-4 publish | 04-publish.md | WO-land-3, WO-gitio-13 (push, fetch) |
| WO-land-5 after a publish | 05-after-publish.md | WO-land-4 |
| WO-land-6 the guard | 06-guard.md | WO-oplog-9 (WUJI_OP), WO-gitio-13 (hooks path) |
| WO-land-7 bisect | 07-bisect.md | WO-gitio-13 (first_parent_list); a gitio fill of the probe worktree; snapshot's exported runner (WO-snapshot-5) |
| WO-land-8 backup to the remote | 08-backup.md | WO-gitio-13 |
| WO-land-8c push_checkpoint, for ccwuji save-push (ADR 0128) | 08-backup.md | WO-gitio-push-unreachable (GitError is_unreachable, is_pre_push_refusal); gitio ls_remote, push_labelled, is_ancestor and oplog's remote intents and history are built |
| WO-gitio-13, WO-oplog-9 | 09-below.md | - |
| WO-land-10 evidence: the record, the rule, the checks in land, publish and the guard (ADR 0031) | 10-evidence.md | WO-land-3, WO-land-4, WO-land-6 |
| WO-land-11 a hotfix publish, and the zones after it (ADR 0048) | 11-hotfix.md | WO-land-4, WO-land-5, WO-land-6, WO-land-10 |
| WO-land-12 a squash of part of a zone: a fix folded in, or a request held back (ADR 0050) | 12-squash-part.md | WO-land-1, WO-land-5; join's replay_mapped_by_id (SPEC-join WO-join-8) |
| WO-land-13 a squash of one request on its own ref, landed without its zone's squash (ADR 0101) | 13-squash-request.md | WO-land-1, WO-land-3, WO-land-4, WO-land-5, WO-land-12 |
| WO-land-14 protected branches: the guard's list, and promote, their one move (ADR 0103) | 14-promote.md | WO-land-4, WO-land-6 |
