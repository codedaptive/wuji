# WO-land-8: in-flight work backed up to the remote

## backup(git, refs, actor) -> Backup {pushed, unchanged}
- Pushes every `refs/heads/zone/*`, `refs/heads/req/*`, `refs/wuji/snap/*`, `refs/wuji/squash/*` and
  `refs/wuji/request-squash/*` (13, ADR 0101) to
  `refs/wuji-backup/<host>/<same path>` on the remote, forced (the backup mirrors; it is nobody's history).
  A ref gone locally is deleted from the backup. Refs already equal are not pushed.
- First, on every run (one with nothing to push too), a backup closes any open land-backup intent of this host
  from what it reads on the remote: Done when every named ref is at its new value (a deleted ref: absent; an intent
  naming none is Done), otherwise Failed naming each ref not at its new value with what the remote holds (None:
  absent). The push is not all-or-nothing (each backup ref is leased on its own), so the refs a Failed close does
  not name did reach the remote (SPEC-oplog WO-oplog-1, remote intents). It never pushes to repair them: the backup
  mirrors again. A killed backup whose pushes
  all landed leaves nothing to push, so a settle tied to opening a new intent would leave it open for good.
- Then the push runs inside a remote intent opened through oplog's remote-intent entry point (WO-oplog-13); backup
  closes it with close_intent from the push's answer: Done once the push answered, a ref it refused included (the
  answer names it); Failed with no refs when the push itself failed, when which refs reached the remote is not
  known. The intent names each pushed ref as a RefMove; a delete's
  `new` is git's null id (all zeros, as RefMove already carries a delete and as git's pre-push shows one). A run
  with nothing to push opens no intent.
- Never touches the remote's origin or integration branch; the guard's pre-push allows the backup namespace.

## restore_backup(git, refs, host, actor) -> Vec<ref>
(actor: the op's actor; its one op goes through oplog apply, which requires one)
- Fetches `refs/wuji-backup/<host>/*` and lists what is there against what is here. It creates only refs that
  are absent locally (one op); a ref that exists and differs is listed, not moved.

## Tests
ZUT: the push/delete/skip plan from two ref lists. RIT (Nagatha): backup then a fresh store restores every ref;
a second backup pushes nothing. ZIT (land): an open backup intent whose refs all reached the remote (a deleted
one absent) closes Done on the next backup, also when that backup has nothing to push; one with a ref short closes Failed{that ref} and the
next backup pushes by its own plan, no repair push; recover leaves an open backup intent open.
