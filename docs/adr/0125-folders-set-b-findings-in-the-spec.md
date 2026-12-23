# 0125: folders' set B findings in the spec

- Date: 2026-12-23
- Decided by: Designer-Wuji, while Bob was away (RD-away), on the fix-forward findings left on folders'
  wave 3 set B squash (published at develop c7477e265), passed on by Orc-Wuji. On Bob's review list.
- Spec changed:
  - SPEC-folders free disk: DiskProbe's words are one set on every platform. `reason` is free_bytes' error text as
    the system gave it, with no call named and the path not repeated. The free-space reads live in wuji-system.
  - SPEC-folders disk(): the wave 3 form and its answer as built (DiskReport, FolderDisk, SkippedFolder,
    SkipKind). What a sweep frees is figured at disk's own visit. folder_unsaved and UnsavedCounts are written
    down, and UnsavedOrSkipped's Skipped carries a SkipKind (Gone or Unreachable) in place of a Presence.
  - SPEC-folders sweep_build: a folder it cannot measure is left, with why, in a new `unreadable` list, and the
    sweep goes on.
  - SPEC-folders "Three answers": `folder_presence(fs, worktree)`, without the unused git argument.
  - SPEC-cli 05: sweep's `left unreadable folder <path>: <why>` line, JSON `unreadable`, and its next. disk skips a
    folder that only cli's own later read finds gone or unreachable, and leaves the sweep figure as it was.

## Why
- **One set of words for DiskProbe.** Before set B, each platform's free-space read wrote its own words, naming its
  call. Set B moved the reads into wuji-system behind an io::Error, and folders prefixed `statvfs on <path>` on every
  platform, naming a call macOS and Windows never make and repeating the path DiskProbe already carries. The system's
  own error text says what went wrong. The call's name adds nothing a user can act on.
- **sweep_build leaves a folder it cannot read.** disk already skips such a folder as Unreadable, so one folder
  never stops the report. A sweep that fails on the first unreadable folder before any removal frees nothing for the
  rest. Leaving it removes nothing from it, since its age is unknown, so nothing is lost. sweep already answers an
  unreachable folder the same way, with a `left` line and a next.
- **The figure stays disk's.** cli asks disk for a plain sweep's figure, the refs part. So a folder that cli later
  finds gone has no bytes in it. A library caller that asks for a build sweep gets an upper bound, which the figure
  already says it is.
- **Skipped carries a SkipKind.** folder_unsaved never answers Skipped for a present folder, but a Presence admits
  one. That left dead arms in folders and cli that had to invent a why. A SkipKind holds only the skip kinds.
- **folder_presence takes no git.** It reads the record and the folder through the file system. The caller already
  read the worktree entry from git. An argument no code reads is dead code.
- **Written down as built.** folder_unsaved, its counts and disk's answer types were built in an earlier milestone
  and changed in set B, with no spec line. These lines give them one.

## Amendment: AttemptsStopped when the lock release fails (2026-12-23)
- Decided by: Orc-Wuji, as folders built it in WO-folders-ff-attempts-release; spec lines by Designer-Wuji
  (RD-away). On Bob's review list.
- Spec changed (SPEC-folders make_attempts): `refusal` holds the store step's refusal when there is one, and the
  folders lock release's error only when no store step refused. The checkouts of attempts already made always run.
- Why: the store step's refusal came first and is the one the user acts on. Before, a failed release returned
  early, so attempt folders already made were left with no checkout and no record of that.

## Not chosen
- **Per-platform DiskProbe words** in wuji-system. That is three texts to keep and test for one fault, and the
  platform's call name tells the user nothing they can act on.
- **sweep_build failing on an unreadable folder** as built. A read fault in one folder would hold every other
  folder's build output.
- **cli recomputing the sweep figure** after its own read. Its figure holds no folder bytes, so it would change
  nothing.
