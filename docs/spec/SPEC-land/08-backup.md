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

## push_checkpoint(git, refs, refname, tip, actor) -> Checkpoint (ADR 0128)
`ccwuji save-push` calls this (SPEC-cli 02) to put one request branch on the remote. `refname` is the branch,
`refs/heads/req/<zone>/<request>`, and `tip` is the commit the save left on it. The remote is the config's `remote`
(`refs.remote`), and the ref keeps the same name there. It takes no lock: the lease below guards the remote, and
oplog takes its own lock for the intent records.
- **Settle first.** On every run, any save-push intent left open on `refs.remote` that names `refname` is closed
  from what ls_remote reads, the way backup settles its own: Done when the remote holds the intent's new id, otherwise
  Failed naming the ref and what the remote holds. Nothing is pushed to repair it.
- **Read the remote.** `ls_remote(refs.remote, [refname])` gives `R`, the remote's id for the ref, or none. A git
  failure here is Failed{reason}, with nothing pushed.
- **Decide.** In order:
  - `R` equals `tip`: AlreadyThere{id}. No intent is opened and nothing is pushed.
  - No `R`: push with lease Absent.
  - `R` is an ancestor of `tip` (gitio is_ancestor): push with lease At(R). This is a fast-forward and loses nothing.
  - `R` is an id this repository's op log once moved `refname` to: some record from oplog history(common,
    Ref(refname)) has a move of `refname` whose new is `R`. Push with lease At(R). This is the request's own earlier
    checkpoint, which a join's replay rewrote (SPEC-join), so its work is in `tip`'s commits.
  - Anything else, including an `R` that is not in this repository: Diverged{remote_id: R}. Nothing is pushed and
    the remote is never overwritten.
- **Push.** A remote intent of kind `save-push`, opened through open_remote_intent with a new op id, names one
  RefMove {refname, old: R or none, new: tip}. Then `push_labelled(refs.remote, [PushRef{refname, new: tip,
  lease}], op_label, atomic: false)` runs with WUJI_OP set. git's own push runs with the lease and never with a bare
  force. The guard's pre-push lets it pass, since `req/` refs are not the origin or integration branch (06).
- **Verify.** After the push answers, `ls_remote(refs.remote, [refname])` is read again. The intent is closed Done
  when the remote holds `tip`, otherwise Failed naming the ref and what the remote holds. The answer:
  - Pushed or UpToDate, and the remote holds `tip`: Pushed{id: tip}.
  - Pushed or UpToDate, and the remote holds something else: NotVerified{remote_id}.
  - Refused(StaleLease) or Refused(NonFastForward): the remote moved after the read. Diverged{remote_id} with the
    second read's id. Nothing of ours is on the remote.
  - Refused(Hook) or Refused(Other(text)): RemoteRefused{why}, with `a remote hook refused it` or the text.
  - The push itself fails (git's error: the remote unreachable, authentication): the intent is closed Failed with no
    refs, and the answer is Failed{reason}, git's error text.
- **Repeat.** A repeat after any answer but Pushed reads the remote again and decides afresh. The commit is already
  `tip`, so the push sends the same commit and makes nothing new.
- Tests. ZUT: the decision over (R, tip, ancestry, op-log ids) as data; the answer over each push outcome and
  second read. ZIT (land, throwaway repository and a bare remote):
  - first push, then a fast-forward;
  - after a replay rewrote the branch, the old checkpoint is replaced;
  - a remote ref moved by another clone is Diverged, and the remote keeps it;
  - a remote whose pre-receive hook refuses is RemoteRefused;
  - an unreachable remote is Failed, and a repeat after fixing it pushes the same id;
  - an intent left open is settled by the next run.

## restore_backup(git, refs, host, actor) -> Vec<ref>
(actor: the op's actor; its one op goes through oplog apply, which requires one)
- Fetches `refs/wuji-backup/<host>/*` and lists what is there against what is here. It creates only refs that
  are absent locally (one op); a ref that exists and differs is listed, not moved.

## Tests
ZUT: the push/delete/skip plan from two ref lists. RIT (Nagatha): backup then a fresh store restores every ref;
a second backup pushes nothing. ZIT (land): an open backup intent whose refs all reached the remote (a deleted
one absent) closes Done on the next backup, also when that backup has nothing to push; one with a ref short closes Failed{that ref} and the
next backup pushes by its own plan, no repair push; recover leaves an open backup intent open.
