# 0136: a remote-marked record is not a local step

- Date: 2026-12-24
- Decided by: Designer-Wuji, while Bob was away (RD-away), from SPEC-cli 02's "undo after a save-push takes back
  the save" and SPEC-oplog's remote intents, which record "a move on a remote" with "no local transaction".
- Spec changed:
  - SPEC-oplog WO-oplog-2: "A remote-marked record is not a step here". Undo never takes a remote-marked record
    as its op, the "moved since" check does not count one, and restore reads local records only. The record's
    shape is unchanged. A ZIT is added.
  - SPEC-cli 04: undo's scope passes over a remote-marked record, whatever its kind.
  - SPEC-cli 02: the undo line names the mark. Added: a ZIT for save, save-push, undo; and the answer to a git
    failure that reads the tip or the unsaved paths after the save step (exit 5, `failed`, next `ccwuji
    save-push`).
  - SPEC-cli 01: a config file holding a `checkpoint_remote` that init would refuse (empty, or starting with `-`)
    is bad-config, exit 2.

## Why
- **The fault.** When save-push succeeds, land closes a remote intent of kind `save-push` as Done. Its RefMove
  names the request branch, `refs/heads/req/<zone>/<request>`, because the branch keeps that name on the remote
  (SPEC-land 08). oplog's undo-target search and its moved-since check, and cli's choice of the op to undo, read
  every done record by the refs it names. So they took the push as the last local move of the branch, and undo
  after a save-push refused, contrary to SPEC-cli 02.
- **Why oplog's readers change, not land's record.** The record is right as it stands. SPEC-land 08 reads the
  last verified checkpoint from these records: kind `save-push`, marked with the remote, with a move of the
  branch. SPEC-oplog already says a remote intent records a move on the remote with no local transaction.
  Nothing in this repository moved, so a reader that treats the record as a local move has misread it. The mark
  is the line between the two. Since any kind of remote intent can carry it, every local reader passes over it
  by the mark, not by kind `save-push`.
- **The read failure after the commit.** A git failure is exit 5 (SPEC-cli 01). The line says the commit stands,
  and the next is the repeat with no sentence, because the commit is already made. This keeps cli's choice and
  adds the line and the next.
- **An empty or `-`-led `checkpoint_remote` in the file.** init refuses both. A file holding one was not written
  by Wuji, and a name starting with `-` would reach git's command line as an option. So such a file is a config
  that cannot be read, which every verb refuses as bad-config.
- **Order.** oplog and cli change after wave 4 publishes, because both are wave 4 members. Land does not change.

## Not chosen
- **Changing land's record shape**, for example a different ref name in the RefMove, or no RefMove at all. That
  would break SPEC-land 08's last-verified-checkpoint read and the settle. It would also leave the same misreading
  open for every other remote intent.
- **cli skipping kind `save-push` alone.** oplog's own undo and moved-since check would still misread the record,
  and so would a backup intent, or any later remote intent, that names a local ref.
