# 0147: wave 5's preflight gaps, FileSystem's write_link, and a folder that cannot be reached

- Date: 2026-12-24
- Decided by: Designer-Wuji, while Bob was away (RD-away). The questions came from:
  - wave 5 preflights: Coord-land, Coord-oplog, cli and Coord-gitio;
  - cli, on SPEC-cli 05 keep and drop;
  - folders, on write_link;
  - Director-Wuji, on Folders' three picks.

  On Bob's review list.
- Spec changed: SPEC-api, SPEC-oplog, SPEC-gitio, SPEC-folders WO-folders-8, and SPEC-cli 00, 01 and 05.
  - folders-memory and land-memory are set and read as JoinMemory is: `set_answer(<Crate>MemoryAnswer::<Method>(..))`
    queued per method, and `calls()`.
  - gitio's member writes each moved item in wuji-types with its tests. The crate the item leaves deletes its copy
    and the copy's tests. A zit case that calls only moved pure functions moves with them. A case that drives the
    crate's own functions stays.
  - A moved type takes the types it holds with it (folders' BelowFloor with FolderError). gitio's MergeRules moves,
    because verbs' Config holds it.
  - LandOps' guard_install_chained takes `chain: Option<&str>`, as the function does.
  - OplogStore gains `old_folder_left`, which oplog-files fills at `Files::at`. move_old_refs reads it from there.
  - LogMemory's lock_path answers lock_file_name's relative path, as its Held `path` does.
  - undo's and restore's pure steps move to wuji-types, so that Log and LogMemory share them.
  - check_restore_ref_names and read_ref_value are calls over the Log's git, since they have no twin.
  - `Git::with_merge_rules` stays a public constructor beside `Git::new`.
  - ChildExit and ChildEnd stay two types.
  - FileSystem gains write_link, with its Windows form, its refusal of a folder, and system-memory's times.
  - cli's program keeps the TOML parse of config.toml and hands verbs the entries as text. verbs judges them and
    builds the Config.
  - The MOOT-aware mode stays in the program as a rendering of the answer, and verbs' answer carries what it reads.
  - The answer type is verbs' `Report` with its exit code, and the renderers stay in cli.
  - The process probe reaches verbs through LogOps' pids(). The guarded origin's Log needs no folder step.
  - An unreachable folder is never taken as gone. keep and drop refuse an unreachable attempt folder, and so does
    remake_orphans; cli answers both as remove answers one. make's path check treats an unreadable entry as an
    error, never as empty.

## Why
- **The stand-ins' setters.** SPEC-api said "the answers, per method" without a shape. JoinMemory already has one
  that the land tests use, and a second shape for the same job would only add a pattern to learn.
- **Who deletes.** SPEC-api already moved the sibling tests and removed the re-exports. With no re-export, a copy left
  in the crate would be a duplicate (house rule 1). A test of a pure function is a zut of that function wherever it
  sits. A test of the crate's own work through the stand-ins is that crate's zit.
- **What a type holds.** An enum cannot move without its variants' payloads. The list named the enums, and the rule
  now names the payloads too, so the gitio member needs no list of its own.
- **The Option.** Each method takes its function's own shapes (SPEC-api "One method per function verbs calls"). The
  table row had dropped the type.
- **The old folder in the store.** verbs cannot call oplog-files, and only oplog-files knows the store's layout
  (SPEC-api oplog-files "Files"). The program builds Files after it runs move_store_folder, so a value read when
  Files is made sees what the refs step must refuse on. That keeps the order of folders first, then refs. A LogOps
  argument would make verbs find a path it cannot know.
- **lock_path on the stand-in.** LogMemory has no common folder. SPEC-api already gives its Held `path` as
  lock_file_name's relative answer, so lock_path answers the same way, and the suite compares only what both can
  give.
- **undo's steps.** LogMemory answers undo and restore as the real one does (SPEC-oplog "Wave 5"). It cannot do that
  without the same decisions, and a copy in oplog-memory is a duplicate. This follows wave 3, where the apply checks
  moved for LogMemory for the same reason.
- **The constructors.** Making the implementation and setting its merge rules is the program's work of building
  handles (SPEC-cli 00). It is no git operation, so a trait method would make every stand-in carry merge rules it
  never uses.
- **Two child answers.** Both types are answers. ChildExit answers a run that is captured and time-limited (stderr,
  TimedOut). ChildEnd answers an attached run with no limit and no capture (a signal, or no code). One merged type
  would make each caller match variants its call never gives. House rule 1 forbids two homes for one thing, and
  these are two things.
- **write_link.** A link is written as a file is: replaced whole, and never by deleting a folder in the way, which
  would lose work. On Windows, git for Windows makes a link with backslashes and picks the folder or file kind by
  what the target is, so the real implementation does the same. Times in system-memory follow its existing rule for
  a write, so that no new rule enters for one method.
- **The config's TOML.** verbs may depend on wuji-types and wuji-api only, and the TOML syntax needs a third-party
  parser. Parsing syntax is the same kind of work as reading the words into a typed command, which is the program's.
  The entry checks are shared with the JSON config's `merge`, so they stay in verbs, where the rest of the config is
  judged. If the program decoded the whole Config, those checks would need two homes.
- **MOOT.** The record is built only from the answer after the answer is written, so it is a rendering, and
  rendering is the program's. Keeping it there leaves SPEC-cli 01's "no other crate learns of MOOT" true.
- **The origin's store.** origin_guarded reads `<common>/wuji/guard.json`, so a guarded origin has already been
  renamed. Moving its folder would change behaviour in a wave that changes none.
- **Unreachable.** WO-folders-8 says an error other than not found is never taken as gone, and that only a teardown
  on evidence removes anything. keep and drop already refuse through the teardown's presence read. remake_orphans
  sets an index inside the folder, and reading an unreachable folder as missing would act on a guess. make's check
  read an unreadable entry as "nothing there" and would then make a folder at a path it could not read. Each
  therefore refuses with nothing changed, as remove refuses.
