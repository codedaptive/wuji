# 0142: the verbs over the traits (wave 5)

- Date: 2026-12-24
- Decided by: Designer-Wuji, while Bob was away (RD-away), from the house-rule plan Bob set (ADR 0107, wave 5), at
  the orchestrator's request once wave 4 was published (develop 26c05c0c0). On Bob's review list.
- Spec changed:
  - SPEC-cli: a "Wave 5" section in the index says what crate `verbs` holds, what stays in cli, the answer type,
    the tests, the set's members, and that the method lists come from a survey.
  - SPEC-layers: verbs, folders-memory and land-memory and their kinds. Land's trait joins folders' as wave 5's.
    What the program builds for verbs. The allowlist is empty when wave 5 ends.
  - SPEC-api: FoldersOps and LandOps, and the growth of JoinOps, SnapshotOps, LogOps, FileSystem and Runner, by
    rule, with the tables to follow from the survey. folders' Folders and land's Land. The stand-ins folders-memory
    and land-memory. gitio's inherent methods and `repo` field in wave 5. The folders_ops and land_ops suites.
    Wave 5's done line.
  - SPEC-oplog: a "Wave 5" section (LogOps' growth, the path forms and the oplog-files dependency gone).
    SPEC-folders, SPEC-join, SPEC-snapshot and SPEC-land: a "Wave 5" section in each. SPEC-gitio: wave 5's line.
- Lanes (the manifest's owns entries are creator's and Bob's): verbs to the cli lane, folders-memory to the folders
  lane, land-memory to the land lane.

## Why
- **The case.** cli is the program, yet it holds every verb's logic: the folder context, the locks and recover, the
  finishers, the refusals and the answers, over direct calls into gitio, oplog's path forms, folders, snapshot,
  join and land. On develop 26c05c0c0, folders is named in 238 of cli's source files and land in 123. Every cli test
  is deeper than 3 links, and oplog keeps its path forms and the allowlist's last line for cli alone. Wave 5 of the
  plan moves cli.
- **verbs is the verb logic; cli keeps only what a program does.** The kinds table already says what a program
  holds: arguments, joining implementations to logic, printing. So the rule for what moves is short. A function
  stays in cli only when it reads the words, reads the environment, builds the implementations, renders the
  answer, or gives the version and help. Everything else moves. A list of a thousand functions would be out of date
  before it landed. The rule decides each one.
- **Land gets a trait too.** SPEC-layers named only folders' trait for wave 5, but its own rule says calls between
  logic crates go through a trait, and verbs calls land throughout the landing verbs. A verbs that called land
  directly would put land's whole stack under every verbs test, the breach wave 4 removed from land. So LandOps
  and land-memory come with verbs, as JoinOps and join-memory came with land.
- **The traits grow by what verbs calls, found by a survey.** Wave 4's traits were cut to land's nine calls, a list
  short enough to write by hand. verbs calls far more, across five crates. The method lists are therefore what the
  lower lanes' preflights find cli calling today, outside its tests, as Coord-gitio's survey did for wave 1. The
  rule "no caller, no method" holds as before, and the tables go into SPEC-api before the members build.
- **Stand-ins as in wave 4.** FoldersMemory and LandMemory answer what the test set, and answer themselves only the
  shapes whose decision is pure and lives in wuji-types. Anything more would copy folders' or land's logic into a
  stand-in, which house rule 1 forbids, as ADR 0132 found for join.
- **What verbs meets with no trait method** (a file, a process, the time) becomes a method on the trait of that
  subject, with the platform code in the implementation, as wave 4 added write_whole_executable. verbs keeps the
  decision. The program reads the environment and passes values, since the environment is a side effect.
- **gitio and oplog finish.** cli was the last caller of gitio's inherent methods and oplog's path forms. With cli
  calling only `Git::new` and building the store from oplog-files, both go, and the allowlist is empty.
- **One set.** As in waves 3 and 4, every caller changes in the set, so nothing needs a path form. cli's member
  may be several requests, a group of verbs each, as long as the set lands whole.

## Not chosen
- **Only folders' trait, as SPEC-layers first said.** verbs would then depend on land, a logic crate depending on
  logic, against house rule 3 and SPEC-layers' own rule.
- **verbs over the real crates, with traits later.** That is the shape wave 4 removed from land, and every verbs
  test would build the stack.
- **A hand-written method list in this ADR.** Without the survey it would hold guesses. The survey is cheap,
  since each lane knows its crate, and the spec takes its result.
- **Splitting wave 5 into several sets** (traits first, then verbs, then the removals). A set that lands traits
  with no caller breaks "no trait before a caller". A set that moves verbs before the path forms go would need
  them kept for the rest of cli. One set keeps every step whole.
