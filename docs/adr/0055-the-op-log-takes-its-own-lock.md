# 0055: the op log takes its own lock

Date: 2026-12-08. Decided by Designer-Mortar (Bob away, RD-long-away), on Orc-Mortar #10694 from Coord-land #10692.

## What changed in the spec
SPEC-oplog WO-oplog-1 "The log's own lock" and WO-oplog-3 "Names": a lock `oplog`. Every writer of the log holds
it from its first record to its last: apply from intent to close, the remote intent's open and close, the
lock-takeover op, and recover for its whole pass. It is taken last, waited for briefly, and never taken by readers,
the guard hook among them.

## Why
The log said it took no lock, since the command layer held `join-<zone>` or `land`. But commands under different
locks share the one log. On ccwuji's second landing, a `ccwuji save` under `join-orc` ran recover while an evidence
record's apply under another lock sat between its intent and its ref transaction. Recover found the ref not at new
and closed the intent as failed. The guard hook then found no open intent and refused the move. Any labelled move
can meet this, a land or a publish among them.

Options weighed:
- (a) one log lock: exact, no pid probe and no map from lock to kind. Its cost is apply holding a short lock around
  one git transaction (and a with-step's step). Chosen.
- (b) recover settles only intents whose writer is gone: needs a pid and host per intent and a probe, and a live
  writer on another host cannot be told from a dead one.
- (c) recover settles only its own lock's intents, as the rename step does: needs each intent's lock recorded, and
  an intent left by a killed holder of another lock waits for that lock's next command.

The guard hook runs inside apply's transaction, so it must take no lock and run no recover, or it would deadlock
on the lock apply holds.
