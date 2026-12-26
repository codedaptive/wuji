# SPEC cli: index

Crate `cli` is the one binary,
run as `ccwuji` (SPEC-cli 01 "Names"); it depends on every crate and is the only place that joins implementations
to logic. From wave 5 each verb's logic is crate `verbs` (below): it reads folder records, holds locks, runs
recover, takes snapshots and moves folders for join and land, each through a trait. This spec's files say what each
verb does; "the cli" in them means the binary and verbs together, and "Wave 5" says which crate holds which part.
Neither holds version-control logic of its own: each verb is a sequence of calls into the crates.

## Wave 5: the verbs over the traits (ADR 0142)
- **What verbs is.** A logic crate holding every verb's logic: for each verb, the function that runs it from its
  parsed command, and every function cli holds today that decides, orders calls or builds an answer. That covers
  the folder context (01: which folder, its record, zone, request and actor), the config's reading and its
  decisions, the locks and recover, the finishers of killed moves (03 item 3), the refusals and their next steps,
  and the answer each verb gives. It reaches git through the git traits, the op log through LogOps, folders through
  FoldersOps, snapshot through SnapshotOps, join through JoinOps, land through LandOps, and the disk and other
  programs through FileSystem and Runner (SPEC-api). It holds no `std::fs`, `std::process`, `std::env`, clock,
  `libc` or `windows-sys` call, and depends on wuji-types and wuji-api only.
- **What stays in cli, the program.** A function stays in cli only when it does one of these:
  - `main` and the dispatch: reading the words into a typed command, with the usage refusals (exit 2) and
    `--help` (01, 08). The verb table it reads them by (each verb's spec, kind and lock need) and the usage refusal's
    type and report live in verbs, since verbs decides the actor and the lock from the same table; the program
    calls them (Coord-cli #23433);
  - reading the environment and the process's own state (the working directory, the temp folder, this binary's
    path, `HOME`, `PATH` and the other variables 01 and 07 read, the actor variables, the guard hook's stdin and
    whether stdin and stdout are a terminal) and passing the values to verbs as data. The folders wait is one: the
    program reads it, applies its default when none is given (SPEC-oplog's 120 seconds), and passes verbs the
    Duration, so verbs holds no default of its own. A verb that asks the person
    something mid-run (install's prompts) is given the asking as a closure that writes the prompt and reads one
    line, so the terminal stays in the program;
  - building the implementations and passing them in (SPEC-layers "A crate not yet converted", wave 5),
    including the guarded origin's handles by land's `local_origin` and `origin_guarded` (SPEC-land "Wave 4");
  - rendering a verb's answer as text or JSON and exiting with its code (01 "Output");
  - the MOOT-aware mode (01, ADR 0087): its record is one more rendering of a verb's answer, built after the answer
    is written, and its `mootx01` started through wuji-system's start_detached. verbs knows nothing of MOOT; its
    answer carries what the record reads (ADR 0147);
  - parsing `config.toml`'s TOML (01 "Config"), the one format verbs has no reader for: the program reads the file
    and hands verbs its `merge.union_tables` entries as (file, table) text pairs in the file's order, None when
    there is no file, or the read's or the parse's refusal text. verbs judges each entry, as it judges the config's
    JSON `merge` (an entry's form, a duplicate file), and builds the Config, so its config decisions have one home
    and verbs needs no TOML parser (ADR 0147);
  - `--version` and the build's own facts (07), and help's text (08).

  Every other function in cli moves to verbs. A pure one that a lower crate's callers also need moves instead to
  the lowest crate that covers them (house rule 1).
- **The answer.** The value a verb answers (its lines, outcome, owner, next, JSON fields and exit code) is data that
  verbs builds and cli renders, so its type lives in verbs: today's `Report` with its exit code, and every function
  that builds one (a failure's report among them). Rendering stays in cli: the plain and JSON renderers and the
  rule for an answer that prints nothing (ADR 0147). A word a next names (a path, a folder) is marked in the answer
  wherever it stands, in `next` or inside a line, and the program fills each mark when it renders: quoted for this
  platform's shell in plain text, as the bare word in JSON. So the shell quoting stays in cli, and no verb quotes
  for a shell (Coord-cli #23433). The pure test of whether a word needs no quoting, `bare_word`, is called both by
  verbs when it marks a word and by cli's quoting, so it lives in verbs, the lowest crate both reach (house rule 1);
  the quoting itself (`shell_word`) stays in cli (Coord-cli #28533). For the MOOT record the answer also carries the verb's folder,
  zone, request and actor and the intents its start-up recover closed (01 "The MOOT-aware mode").
- **What has no trait method yet.** A need verbs meets with no method on any trait, such as a file write, a
  process, or the time of day, is a method added to the trait whose subject it is (FileSystem, Runner, LogOps).
  Wave 4 added write_whole_executable and runnable by this rule. The trait's implementation holds the platform code,
  and verbs keeps the decision. Wave 5's own are in SPEC-api "Wave 5" (FileSystem and Runner, from cli's platform
  calls). The time and the process id a verb needs outside a repository come through wave 2's Clock and
  ThisProcess, which the program passes in with the other handles.
- **Handles.** verbs takes the handles as land does (SPEC-land "Wave 4", argument order). It may bundle them in
  one value of its own type, built by cli. The process probe comes through LogOps' pids(): only the program builds
  KillPidProbe, into the store it makes. The program builds the guarded origin's Log over that origin's store as
  today, with no folder step there: an origin is guarded only when its `wuji/guard.json` is there, so its store
  folder has its new name (ADR 0147).
- **No path forms.** Every caller changes in the wave's set; nothing is kept for a caller that has not moved.
- **Tests.**
  - verbs' own tests, zut and zit, reach everything below it only through the stand-ins: git-memory, LogMemory,
    system-memory, FoldersMemory, JoinMemory, SnapshotMemory and LandMemory.
  - cli keeps only the program's end-to-end tests and the dependency check (SPEC-layers "Depth and levels"). The
    end-to-end tests run each verb once through the binary, plus the cases a verb's file in this spec names as
    end-to-end, or as needing real git, real processes or a kill with its worker.
  - Every test in cli today is one of three kinds:
    - a check of a verb's decision moves to verbs, on the stand-ins;
    - an end-to-end case as above stays;
    - anything else is deleted once verbs' and cli's CONDITIONS.md are written and no line names it (SPEC-layers
      "CONDITIONS.md").
  - The RITs stay Nagatha's.
- **The set.** One set, as waves 3 and 4, because every caller changes in it. Its members:
  - wuji-api's new traits and methods with their contract cases, and wuji-types' moves (SPEC-api "Wave 5"). gitio's
    inherent methods and its `repo` field go private (SPEC-gitio).
  - oplog: Log's new methods, LogMemory's, and the path forms and the oplog-files dependency gone (SPEC-oplog
    "Wave 5").
  - folders: `Folders` over FoldersOps, folders-memory, and wuji-system's and system-memory's new methods (SPEC-folders
    "Wave 5").
  - snapshot and join: their new methods and their stand-ins' (SPEC-snapshot and SPEC-join "Wave 5").
  - land: `Land` over LandOps, and land-memory (SPEC-land "Wave 5").
  - cli: crate verbs, and cli cut down to the program. It may be several requests in the set, a group of verbs
    each, as long as the set lands whole.
- **The method lists come from a survey.** Each trait's new methods are what verbs calls, on the wave's base, and
  nothing else ("no caller, no method"). Each lower lane's preflight lists the public functions of its crate that
  cli calls today, outside cli's tests, as Coord-gitio's survey did for wave 1. A function that only tests call
  gets no method. The lists go into SPEC-api's tables, and the designer writes them from the surveys before the
  members build.

| Order | File | Needs first |
|---|---|---|
| WO-cli-1 the shell: arguments, config, folder context, output, exit codes | 01-shell.md | nothing: can start now |
| WO-cli-2 save | 02-status-save-need.md | WO-cli-1 |
| WO-cli-2s status, need | 02-status-save-need.md | WO-cli-2; WO-join-6, WO-snapshot-7, WO-gitio-16 (path_kind) |
| WO-cli-2a absorb (ADR 0049) | 02-status-save-need.md | WO-cli-2; WO-join-10, gitio tree_with_blobs, snapshot's saved_paths and refused_paths made public |
| WO-cli-2p save-push (ADR 0128) | 02-status-save-need.md | WO-cli-2; WO-land-8c push_checkpoint; init's `--checkpoint-remote` (01 "Config") comes with it |
| WO-cli-3 join, resolve | 03-join-resolve.md | WO-cli-1, WO-join-3 |
| WO-cli-4 undo | 04-undo.md | WO-cli-2 |
| WO-cli-5 folder and upkeep verbs | 05-folder-verbs.md | WO-cli-1 (attempts: WO-folders-6) |
| WO-cli-6 landing verbs | 06-landing-verbs.md | WO-cli-1 and each SPEC-land order as it lands |
| WO-cli-install: install, uninstall, --version | 07-install.md, 07-install-skill.md (the skill's words) | nothing: started 2026-11-18 |
| WO-cli-help: ccwuji help, --help, -h | 08-help.md | nothing; touches the shell's dispatch as WO-cli-install does |
| WO-cli-uninit: ccwuji uninit (ADR 0096) | 09-uninit.md | WO-cli-1; land guard_uninstall (SPEC-land 06) on ADR 0086's scoped read; folders remove_every_folder (SPEC-folders WO-folders-5) |
| WO-cli-10 add-release, releases (ADR 0131) | 10-releases.md | WO-land-15 |
| WO-cli-checkout: `folder new`, the agent verbs in a checkout, the attached-parent refusal, init's optional keys (standalone Wuji, ADR 0158) | ../SPEC-checkouts.md | WO-folders-checkout, WO-join-checkout |
| WO-cli-push: `ccwuji push`, and save-push in a checkout (ADR 0162) | ../SPEC-checkouts.md "Publishing a branch", 02-status-save-need.md | WO-land-push-branch, WO-cli-checkout |

Tests: ZUT for argument parsing, output rendering and exit-code mapping in cli; each verb's decision as data in
verbs ("Wave 5").
RIT (Nagatha, cli_rit): the built binary run as a child process against throwaway repositories.
