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

## push_checkpoint(git, log, remote, refname, tip, actor) -> Checkpoint (ADR 0128)
`ccwuji save-push` calls this (SPEC-cli 02) to put one request branch on a remote. `log` is the op log the intent
records and the last verified checkpoint are read from (00 "Argument order"). `remote` is the config's
`checkpoint_remote` (SPEC-cli 01 "Config"). `refname` is the branch, `refs/heads/req/<zone>/<request>`, and it keeps
the same name on the remote. `tip` is the commit the save left on it. The function takes no lock: the leases below
guard the remote, and oplog takes its own lock for the intent records.
- **A ref that is not a request branch.** A `refname` that is not `refs/heads/req/<zone>/<request>`, with both
  parts non-empty, answers Failed{reason: `<refname> is not a request branch`}. Nothing is read or pushed. cli
  always passes the folder's own branch, so only a fault reaches this.
- **Settle first.** On every run, any save-push intent left open on `remote` that names `refname` is closed from
  what ls_remote reads, the way backup settles its own: Done when the remote holds every ref the intent named at its
  new id, otherwise Failed naming each ref that is not, with what the remote holds. Nothing is pushed to repair it.
- **An op-log error.** One reading the log or closing an intent while settling, or reading the last verified
  checkpoint below, answers Failed{reason: the error's text}. Nothing is pushed.
- **Read the remote.** `ls_remote(remote, [refname, <kept>])` gives `R`, the remote's id for `refname` (or none),
  and whether the kept ref below is there. `<kept>` is `refs/wuji/checkpoints/<zone>/<request>/<R in full hex>`, so
  it is read only once `R` is known: two reads, or one read with the prefix `refs/wuji/checkpoints/<zone>/<request>/`.
  A git error here is answered as the push's own error is (below), and nothing is pushed.
- **Decide.** In order:
  - `R` equals `tip`: AlreadyThere{id}. No intent is opened and nothing is pushed.
  - No `R`: push `refname` with lease Absent. This is a request's first checkpoint, the first push after a clean
    cut included.
  - `R` is an ancestor of `tip` (gitio is_ancestor): push `refname` with lease At(R). This is a fast-forward and
    loses nothing. An `R` this repository does not hold is not an ancestor, and the tests below go on.
  - `R` is this request's last verified checkpoint. That is the newest done record in the op log (read_marked_log)
    of kind `save-push`, marked with `remote`, that has a move of `refname`; its new for `refname` must equal `R`.
    No other record counts: not an older checkpoint, not a save or join that moved the branch, and not a record of
    another remote. This is the request's own checkpoint, which a join's or a resolve's replay rewrote (SPEC-join).
    Both histories are kept: one atomic push moves `refname` to `tip` with lease At(R), and sets `<kept>` to `R`
    with lease Absent. When the remote already holds `<kept>` at `R` (a repeat), only `refname` is pushed.
    - When `R` is the last verified checkpoint but this repository no longer holds that commit (pruned after the
      replay), it cannot be kept: Diverged{remote_id: Some(R), missing_here: true}. Nothing is pushed.
  - Anything else, including an `R` that is not in this repository: Diverged{remote_id: Some(R), missing_here:
    false}. Nothing is pushed and the remote is never overwritten.
- **Push.** A remote intent of kind `save-push`, opened through open_remote_intent with a new op id, names one
  RefMove per ref pushed: {refname, old: R or none, new: tip}, and {<kept>, old: none, new: R} when it is pushed.
  Then `push_labelled(remote, refs, op_label, atomic)` runs with WUJI_OP set. `atomic` is true when two refs are
  pushed and false for one. Every push is leased, never a bare force. The guard's pre-push lets it pass: neither ref
  is the origin or integration branch (06), whatever remote `checkpoint_remote` names.
  - When open_remote_intent answers Repeated or AlreadyOpen, the op log already holds that intent: Failed{reason:
    `the op log already holds save-push <op id> for <refname>, <open, done or failed>; nothing was pushed`}.
    Nothing is pushed.
- **Verify.** After the push answers, the remote is read again for every ref pushed. The intent is closed Done when
  the remote holds each at its new id, otherwise Failed naming each ref that is not, with what the remote holds. The
  answer:
  - Every ref Pushed or UpToDate, and the remote holds each at its new id: Pushed{id: tip, kept: <kept> or none}.
  - Every ref Pushed or UpToDate, and the remote holds something else: NotVerified{remote_id}, the id the remote
    holds for `refname`, or none.
  - Refused(StaleLease) or Refused(NonFastForward) on any ref: the remote moved after the read.
    Diverged{remote_id, missing_here: false}, with the second read's id for `refname`: None when the ref was
    deleted meanwhile. An atomic push moved neither ref.
  - Refused(Hook) or Refused(Other(text)) on any ref, the atomic push's own `atomic push failed` aside:
    RemoteRefused{why}, with `a hook on the remote refused it` or the text.
  - The push or a read fails with a GitError: the intent, when one is open, is closed Failed with no refs. The
    answer comes from gitio's readings of that error (SPEC-gitio "Reading a remote's failure"):
    - is_unreachable: Unreachable{reason}, git's stderr as given, trimmed of its last line break;
    - is_pre_push_refusal: LocalHookRefused{output}, the hook's stderr lines before git's own last line;
    - anything else: Failed{reason}, the error's text.
  - A push that answers a number of outcomes other than one per ref pushed: Failed{reason: `expected one outcome
    per pushed ref`}.
  - **When closing the intent fails.** The answer is still the one above, from what the remote holds, so a
    verified push answers Pushed. The intent stays open, and the next run's settle closes it from the remote before
    it decides. So the last verified checkpoint is read only after that settle.
- **Repeat.** A repeat after any answer but Pushed reads the remote again and decides afresh. The commit is already
  `tip`, so the push sends the same commit and makes nothing new. A kept ref that is already there is not pushed
  again.
- **Failed, whatever its reason,** is one answer to the caller: save-push gives it as `push-failed`, exit 5, with
  the reason (SPEC-cli 02).
- Tests. ZUT: the decision over (R, tip, ancestry, the last verified checkpoint, kept ref present) as data, with
  an R that an older checkpoint or a plain save held answering Diverged, and the answer over each
  push outcome, second read and error reading. ZIT (land, throwaway repository and a bare remote):
  - a first push from a branch with no remote ref, then a fast-forward;
  - after a replay rewrote the branch, a second checkpoint moves the branch and keeps the old one at `<kept>`, and a
    repeat pushes nothing more;
  - a remote ref moved by another clone is Diverged, and the remote keeps it;
  - a remote whose pre-receive hook refuses is RemoteRefused;
  - a local pre-push hook that refuses is LocalHookRefused;
  - a remote path that does not exist is Unreachable, and a repeat after fixing it pushes the same id;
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
