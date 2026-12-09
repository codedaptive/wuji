# 0068: open_intent reads the log from the end

- Date: 2026-12-09
- Decided by: Orc-Wuji #11387 (creator #11377), Designer-Wuji #11397, with oplog's text (#11418), taken. Written
  by Designer-Wuji while Bob is away.
- Spec changed: SPEC-oplog WO-oplog-1 (torn lines; "open_intent reads from the end"); SPEC-land 09 WO-oplog-9.

## Why
- **The guard hook's cost grew with the log forever.** Every ref update inside a Wuji op runs the guard hook,
  which asked open_intent for one op, and open_intent decoded the whole log to find it. wuji's log was 1.27 MB and
  nothing trims it; on a loaded machine that read helped push a publish's update-ref past ccvcslib's 10 s stall
  limit, and git was killed mid-write twice.
- **The answer is the same from the end.** Records are appended in order and op ids are unique, so the newest
  record of an op settles whether its intent is open. Reading back from the last line and stopping there gives the
  answer the whole read gave, for every log recover accepts.
- **The one difference, accepted.** A bad line older than the stop is no longer read, so it no longer fails the
  hook. recover and history still read the whole log and refuse such a line at the start of every command, so no
  command runs on it; the hook only stops being a second, slower check. A bad line met before the stop is still
  refused, as Malformed without a line number, since a read from the end does not count lines from the start.
- **Torn lines, as built.** An append after a torn tail starts on a line of its own, so a torn line can sit
  mid-file. The spec said a torn last line; it now says torn lines are skipped wherever they are, as the decoder
  does.
- **No format change and no timing test.** The proof is the same answers on a long log, torn and bad lines
  included, never how fast.
