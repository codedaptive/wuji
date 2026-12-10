# 0081: spec details settled with the lanes on 2026-12-09

- Date: 2026-12-09
- Decided by: Designer-Wuji, 2026-12-09, from the folders, land and cli lanes' picks while building ADR 0074 and
  ADR 0079, with the orchestrator's correction on the held folder's next step, and from the join and gitio lanes'
  picks on the fixes Kong asked for. Bob is away; each detail stays inside his rulings for ADRs 0074, 0077 and 0079
  and adds no capability.
- Spec changed: SPEC-folders WO-folders-8 (sweep_refs' `held`); SPEC-cli 05 (sweep's held line); SPEC-land 05 (the
  zone pause and its resolve, its public reader); SPEC-cli 03 (the zone resolve's errors); SPEC-cli 01 to 06
  (cli's zone pause as built, and the four points below); SPEC-join WO-join-3 (tree_refusal exported) and WO-join-5
  (RecordedStateCorrupt's text, the restore pre-check); SPEC-gitio (`tree_of`, `is_killed_by_signal`); SPEC-folders
  WO-folders-5, 6 and 8 (trees compared through `tree_of`); SPEC-cli 01 (the floor asks gitio; a next's quoting)
  and 04 (the pre-check's refusal); SPEC-platforms (On Windows 12); SPEC-folders WO-folders-6 and SPEC-cli 05
  keep and drop (an unsaved attempt's next); SPEC-land 03 and 07 and SPEC-cli 06 (ADR 0083 as land built it).

## Why
- **A gone folder whose commit gitio cannot read is held, not swept and not a failed sweep** (refines ADR 0074).
  sweep_refs compares a gone, joined folder's snapshot tree with its branch tip's through gitio's commit read, which
  refuses a commit whose author, committer or message is not UTF-8. Failing the whole sweep for one such folder
  would stop every other sweep. Tearing it down would delete a snapshot nobody has compared. So the folder is held,
  with gitio's refusal as its why, and the sweep goes on.
  - Its line gives no next step: remove and `--drop` read the same commit and refuse too. The folder stays held
    until Wuji reads such commits. That question waits on Bob with the other non-UTF-8 commit items.
  - A gone, joined folder with no snapshot ref reads no tip, so no such refusal can hold it. Nothing is there to
    keep and its branch is joined, so it is torn down as before.
  - Later the same day gitio gained `tree_of`, which reads a commit's tree and nothing else. The compare reads its
    trees with it, as does cli's check of a folderless attempt, so a commit that is not UTF-8 no longer holds a
    folder or fails a keep or drop: a comparison needs only the trees. A folder is now held only when git cannot read a
    tree at all, such as a missing object. The other non-UTF-8 commit items, a message replayed or shown, still
    wait on Bob.
- **A gone, unjoined folder whose snapshot differs is refused as unsaved, not as unjoined** (refines ADR 0074).
  The differing snapshot is checked before the join, so the answer points to `--drop`, which keeps both the branch
  and the snapshot. A gone folder cannot join, so "join first" would be a next step nobody can take.
- **The zone pause's details** (refine ADR 0079).
  - A conflicted replay maps nothing past its conflict. So the pause holds the record deletes and the records for
    the commits replayed so far, and the resolve adds the rest as it replays them.
  - The `_pausing` twins answer the moves and the pauses as two lists. A zone left in place stays its
    ZoneMove::Conflicted, so callers that match ZoneMove keep building.
  - `wuji-zone-replay.json` is one JSON object, as landing.json is. It is written atomically, so a kill never leaves
    half a pause for resolve to misread. A later pause of the same zone replaces it.
  - The zone resolve follows a request's resolve wherever it can. Its folder tree takes every round's resolved
    paths, and the pause carries them on as a request's state carries `all_files`. The paths a run settled stand
    beside every answer, a pause included, so cli reports receipts alike for both resolves. Its state stays one file
    that a repeat can finish from.
  - The zone move's record deletes expect the values the pause stored. A record that changed since makes the op
    StateStale, rather than deleting what another op wrote.
  - The zone resolve's error, as land built it, wraps join's and gitio's own errors rather than renaming them. So
    cli answers each one as a request's resolve answers the error it wraps. Only the answers a zone has that a
    request lacks get lines of their own. Their next steps lead back to after-publish, which replays the zone again
    once its pause is gone.
- **A word a next fills in is quoted when it needs it** (from ADR 0017: a next must be a step one can run). A next
  that prints a path with a space, pasted, ran as two words. cli's own rule is taken once for every next, and it
  covers the words a next fills in: each path, ref, id or name it puts in a command (SPEC-cli 01), not its fixed
  text. Plain words print as they always have, so no next changes for a path that needs no quotes, and any other
  such word goes in single quotes, which no shell expands. JSON stays raw, since a program reads it, not a shell. Windows doubles an embedded
  quote, as PowerShell does: cmd reads no single quotes, so no form serves every Windows shell, and Windows' own
  shell is the one written for. Only a path holding a single quote reads differently in Git for Windows' bash.
- **cli's zone pause, four points settled from its build.**
  - A printed next carries `--actor <name>` wherever its verb requires one. Without it the step is a usage error,
    and a next must be a step one can run (ADR 0017). cli already prints them so. The spec keeps writing the short
    form, and SPEC-cli 01 says once that the printed next adds it.
  - The zone resolve's first run widens only the conflicted paths the zone's tip holds. Widen refuses a path its
    commit lacks. A path the tip lacks has no skip-worktree entry to hide it, so land's written file is in plain
    view without widening.
  - The resolved zone folder's index is set to folder_tree before its move, files untouched, as a request's resolve
    passes folder_tree as the index tree. Staging in a zone folder carries no meaning a move must keep; the contents
    stay, and an edit in the way still refuses the move.
  - When the move fails and the index may be off the zone's old tip, the next restores the index at every
    conflicted path from that tip, files untouched (`git restore --staged --source=<old>`, checked on git 2.56 to
    keep skip-worktree bits), then refresh. Refresh finds a zone folder only at a value the zone has held, and
    without this step it could not finish.
- **Each shared rule is read through its owner** (SPEC-land 05, SPEC-join WO-join-3, SPEC-folders WO-folders-8).
  cli had copied three rules that other crates own: the pause file's reader, the resolved tree's refusal, and
  which why a held folder carries. Each owner now exports its own, and cli calls it, so the rule cannot drift
  between two copies.
  - cli takes land's strict decoder, not its own lenient one. The file has one writer, so a file in another
    layout is not a pause, and a resolve must not act on it.
  - The decoder's error stays a String: cli prints it and decides nothing by it.
  - HeldFolder gains a reader, not a field, so sweep's answer and JSON are unchanged.
  - The floor check's test for a killed git is gitio's too. cli had parsed ccvcslib's signal tail itself; gitio
    now answers it with `GitError::is_killed_by_signal`, a method like `is_unavailable`, so GitError still gains no
    field.
- **Undo refuses an unreadable record before anything moves** (refines ADR 0077). A resolve's op records the paused
  join's state and the remembered resolutions it wrote. Either may fail to decode, and either way undo cannot put
  that resolve back, so one refusal serves both, RecordedStateCorrupt, with a text that names no cause. join's
  pre-check decodes every recorded value, so cli refuses before its snapshot and op. A new variant would only widen
  every match on join's error for an answer cli gives alike.
  - Its next sends the agent to the zone's coordinator, as an evidence record in the way does. A bad value in the
    op log is not the agent's to mend, and neither a repeat nor new work clears it. "ccwuji undo" would refuse
    again forever. "Change the files, save, join", as for a resolve recorded before the paused join was, would
    work around a value nothing in Wuji should ever write, and nobody who can look into it would hear of it. The
    coordinator decides whether the op must still be undone.
- **A try branch with no folder that keep or drop refuses as unsaved gets a next one can run** (from ADR 0017).
  The old next, "make its folder again on its try branch and ccwuji save there", named a step no Wuji verb takes:
  `folder attempts` makes new attempts from the request's tip, and a worktree made by hand has no Wuji record, so
  `ccwuji save` is refused there. "Repeat once saved" can never come true for an attempt whose files are gone, and
  `ccwuji folder drop` refuses the same attempts, so it is no way out either. Renaming the branch is a step git
  takes as it stands: it keeps every commit the attempt made and takes the attempt out of keep's and drop's reach.
  Its trysnap ref stays as a dropped attempt's does. An attempt folder keeps cli's next as built, since its agent
  can still save it.
  - The rule that refuses such an attempt is unchanged: it refuses one whose try tip holds no work beyond the
    request's tip and that never took a snapshot, even though keep and drop keep every trysnap ref and log every try
    tip they delete. Whether a folderless attempt should be refused at all went to Bob. He said no the same day
    (ADR 0084), so this next lasts only until that is built.
- **A landing on a resolution, as land built it** (refines ADR 0083). cli builds BatchMember and Culprit with struct
  literals, so a new field would break cli. Land therefore keeps both types and names the resolution through
  two new readers: read_landing_resolutions for the batch, and culprit_resolution for a culprit. cli's land line
  drops the resolved files, since no land answer carries them. The lead's open points were settled so:
  - A gitlink in the resolution at a conflicted path is a Git error. As built, land read those entries after it
    wrote the landing state. A repeat then resumed into the same error until a back-out, against every landing
    refusal's "nothing written". So the read moves before the state. A landing takes no gitlink resolution; join's
    resolve does, so that conflict goes back to the zone.
  - A folder there is OutsideConflicts, because the outside check runs first. Its files lie outside the
    conflicted files, and that refusal gives its maker exit 3 and a step to take. A Git error would give only a
    failure whose repeat fails again. land had first built the entry read before the outside check.
  - An empty folder passes the outside check as a gitlink does, since changed_files lists only that path, so it is
    a Git error too. Only a tree written by hand can hold one, which is rare enough that no refusal of its own is
    needed (as land probed it).
  - A `resolution` value that is not a commit id is an error, not None. Wuji wrote it, and Wuji does not read a
    record it cannot read back as absent: the landing state's Corrupt and join's RecordedStateCorrupt do the same.
    None would tell bisect's reader the landing was plain. The error names the op and the commit it landed, so
    cli's failure answer still says which landing it was.
  - Kept as built:
    - BisectError gains no arm, so an op-log failure is a Git refusal naming it.
    - A clean merge's NotConflicted leaves its commit object on no ref.
    - The answers that land nothing carry the paths the merge settled, as plain land's Conflicted does.
    - The lossy write of a path that is not UTF-8 is never reached, because gitio's merge_tree refuses such a
      path first.
- **A refused folder move resets the index only when the move had a resolved tree.** move_folder's fallback sets
  the index to the resolve's folder_tree before its second try, and a refusal then leaves the index at a tree the
  branch never held. So the cli puts it back at the old tip, where status and the next verb find the move. A plain
  move has no fallback: git refuses its two-tree move with the index as it was. Resetting that index changes nothing
  the next verb needs, and only unstages what the agent had staged, so staging that differs from the files would be
  lost. cli first built the reset for every refused move; its change review found this cost, and the reset narrowed
  to the folder_tree case.
