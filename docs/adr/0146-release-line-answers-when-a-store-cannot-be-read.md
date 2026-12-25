# 0146: add-release's answers when a store cannot be read, and where a --from id came from

- Date: 2026-12-24
- Decided by: Designer-Wuji, while Bob was away (RD-away), on Coord-land's questions from WO-land-15's reviews. On
  Bob's review list.
- Spec changed: SPEC-land 15 and SPEC-cli 10.
  - A push whose read-back fails: the store's result is the push's failure with the push's git line, and the
    remote intent closes Failed naming no ref.
  - The one answer with no plan: a bare run that cannot read a store before it settles a start id. Its next is the
    command as given.
  - The pinned next's policy commit: `--policy-at`'s when given, else the unfinished plan's, else the origin
    branch's.
  - A role given by `--from` says `<role> takes <id> from --from`.

## Why
- **The read-back.** The push was sent and the read after it failed, so nothing is known of the remote. The push's
  own line is the only fact the store has. Closing the remote intent Failed with no ref says exactly that: SPEC-oplog
  says a failed close names only the refs the caller read, and says nothing of the others.
- **No plan when nothing was settled.** A bare run reads the line's stores before it settles any start id, because
  the line record and an unfinished plan decide the ids (SPEC-land 15, "A run with no --from at all"). When the
  first read fails, there is no id to give and none to pin. Inventing one from the version source would pin an id
  the line record might contradict. So the answer gives no plan, and the retry is the same command.
- **One policy commit in every pinned next.** Giving `--policy-at` is the consent to go on under that policy, even
  when an unfinished plan has another. A pinned next that named the plan's commit instead would undo that consent on
  the retry. So every pinned next names the commit this run goes on under, and LinePartlyOpen, RemoteUnreachable
  and the conflicts agree.
- **A --from id says it came from --from.** The words "new in this run: no earlier id was found" are false for an
  id the person gave, most of all when it overrode an unfinished plan's or the line record's id. A new source is
  clearer than a looser wording for the computed case, which stays true as it is.
