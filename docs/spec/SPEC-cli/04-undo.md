# WO-cli-4: undo

## ccwuji undo   (the agent's own last step, in its own folder only)
- Scope: the last done op whose actor is this folder's `<zone>/<request>` and whose refs are all this
  request's own (`req/<zone>/<request>...`, `refs/wuji/snap/<zone>/<request>`). A record marked with a remote is
  never that op, whatever its kind: a save-push's moved the branch on the checkpoint remote, not here (SPEC-oplog
  WO-oplog-2, ADR 0136). So undo after a save-push takes back the save (02), and the push is not "moved since".
  An op that moved the zone
  branch (a completed join) is not in scope: exit 3, saying the zone owns it and what to ask for. While the zone is
  paused (06, ADR 0079), that answer is the zone-paused refusal instead (06), `nothing was undone`, next `cd
  <folder>, then ccwuji resolve --actor <name>` (01): backing the join out waits on the zone's resolve.
- Before anything, a snapshot is taken, so the state being left can be restored (`ccwuji restore`, WO-cli-5).
- oplog undo for that op; then the folder:
  - undo of a save: files untouched, index set to the restored HEAD (gitio set_index); the work shows as unsaved.
  - undo of an absorb (02, ADR 0049): as a save's. The request branch goes back to the tip before the absorb,
    files untouched, index set to it; the folded fixes show as unsaved again. A kill after the undo op is finished
    by set_index as 03 item 3 says.
  - undo of a rebase: folders move_folder_with_receipts back to the old tip, and the folder record's base is put back to the
    base it had before the rebase. Undo chooses its target first (a log read only);
    a refused target changes nothing. Then it finishes any pending folder move, as join does
    (refused: exit 3, nothing undone, the folder's index as 03 item 3 says of a refused move), then acts. The target is the same in either order. A refusal or kill after the undo op
    leaves a pending move the detector knows (the undo names the join-rebase it reversed): status reports it
    with next `ccwuji undo`; undo, join, resolve and save finish it first.
  - undo of a resolve step: the paused join's state restored with the refs, and the remembered resolutions that
    the join's resolves wrote, every round of it, put back with join's call (SPEC-join WO-join-5 "What a join's
    resolves record", ADR 0077, ADR 0078), so a later join fills nothing from an answer the agent took back. A key
    written since by a later resolve is left, one line each, `remembered resolution <key> was changed since, so it
    is kept`. The store is put back after the undo op is written, with the paused join; the repeat that answers
    already undone runs both again.
    A restore refused after the undo op is written: exit 3, lines `op <X> was undone by op <Y>; the paused join
    was not put back` and the refusal's why, next `ccwuji undo`; the repeat answers already undone and runs the
    restore again, so it finishes once the cause is gone. A RecordedStateCorrupt refusal there (an undo op an
    older binary wrote before this check) is the exception: its cause never goes, so its next is the one below,
    never `ccwuji undo`.
    Refused before any snapshot or op (exit 3, `nothing was changed`): a resolve recorded without the
    paused join's state (older format): `op <X> resolved a join before Wuji recorded the paused join, so undo
    cannot put it back`, next `change the files, ccwuji save, then ccwuji join`. A value the resolve's op recorded
    that cannot be read back, its paused join's state or a remembered resolution's (join's RecordedStateCorrupt,
    which join's check_restore_join_state gives before anything moves, SPEC-join WO-join-5): `the values op <X>
    recorded cannot be read back: <why>`, next `leave the files as they are; ask the zone's coordinator if op <X>
    must still be undone`, as for an evidence record in the way (below). The op log holds a value Wuji wrote and
    cannot read, so neither a repeat nor new work in the folder clears it, and it is not the agent's to mend. A
    paused-join file Wuji cannot read:
    `<path> is not a paused-join file Wuji wrote: <why>`, `the file is kept`, next `mend or remove that file by
    hand, then ccwuji undo`; the file is never overwritten or removed.
- A ref moved since by someone else: exit 3, naming the op and actor (SPEC-oplog WO-oplog-2).
- An evidence record in the way (SPEC-oplog WO-oplog-2, ADR 0043): exit 3, `<ref> is an evidence record, which is
  never moved`; undo's next `leave <ref> as it is; ask the zone's coordinator if the op must still be undone`;
  restore's next `restore without <ref>: an evidence record is never moved`.
- Nothing to undo: exit 0, says so. `next:` as status would give. It finishes no pending folder move: "first"
  above means before undo acts, after its target is chosen. So a keep's pending move stays, and status's next for
  it is `ccwuji save` (03 item 3).

## Tests
ZUT: the scope filter over a history; which folder step follows which op kind.
RIT (Nagatha, cli_rit): save then undo keeps the files; undo after a rebase; undo of a joined request is refused.
