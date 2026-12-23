# 0122: folders, snapshot and join behind traits (wave 3)

- Date: 2026-12-22
- Decided by: Designer-Wuji, while Bob was away (RD-away), from the house-rule plan Bob set (ADR 0107, wave 3), on
  Orc #18449. On Bob's review list.
- Spec changed:
  - SPEC-api: wuji-types' wave 3 moves; LogOps, FileSystem and Runner in wuji-api; oplog's Log; oplog-memory's
    LogMemory; the new crates wuji-system and system-memory; git-memory's GitFolder; the log_ops, file_system and
    runner suites; wave 3's done line.
  - SPEC-layers: the two new crates' kinds; when a callers' trait comes; a crate not yet converted; wave 3's
    allowlist lines.
  - SPEC-folders, SPEC-snapshot and SPEC-join: a new "Wave 3" section in each.

## Why
- **The case.** folders, snapshot and join are logic. Yet they run git through gitio, the op log through oplog, and
  the disk and other programs through std, libc and windows-sys. So each of their tests is a real-disk, real-git
  test, and the house rule's third point is broken three times. Wave 3 of the plan moves them.
- **Git is wave 1's.** Their git calls go through the git traits, bound per function. join's ReplayGit and
  ReplayGitFake were an early, private cut of the same idea, so they go and their tests move onto git-memory.
  git-memory gains GitFolder, as wave 1 planned, with its folders' files in a FileSystem it is given, so the logic's
  reads and the stand-in's writes see one set of files.
- **The op log through LogOps.** Wave 2's store traits are oplog's own floor. The crates above need a trait over
  oplog's functions, as SPEC-layers' "calls between logic crates" asks. LogOps is that trait: one method per oplog
  twin they call, bound to one store and one repository. oplog's Log is the real one and LogMemory the stand-in.
  LogMemory is far simpler than oplog: no files, no recovery, no waiting. That is the point: folders' tests prove
  folders, and oplog is proven once, by its own tests and the log_ops suite.
- **One file-system trait and one runner, shared.** folders, snapshot and join each wrote JSON files whole by a temp
  file and a rename, read files and folders, and removed them, each in its own copy. One FileSystem trait with one
  real implementation removes the copies (house rule 1). Its methods are low (read, write whole, append a line,
  list, entry, rename, remove) plus the four that are platform code with no decision in them: the build-output
  clone, the tree measure, free space and volumes. Runner is the formatter's child process alone. The decisions
  (record text, presence verdicts, the formatter's verdict) stay in the logic crates.
- **wuji-system in the folders zone.** Most of what moves is folders' (build output, disk, presence), and folders'
  lane wrote it. snapshot's runner moves there too, so one implementation crate holds the platform code. It needs a
  manifest change (creator) and jin.toml's zone paths (orc), as wave 1's and wave 2's new crates did.
- **No path forms in wave 3.** Wave 2 kept oplog's path forms and an allowlist line, and that line is on Bob's
  review list (Q-wave2-allowlist). Path forms here would keep `folders -> oplog` and add lines to oplog-files and
  wuji-system: the opposite of what the wave is for, and shims under the house style. So every caller changes in
  the set. The program builds the real ones. land, not converted until wave 4, builds oplog's Log from oplog's
  re-export of oplog-files' Files, which needs no new line. It takes a FileSystem or a Runner as an argument from
  cli wherever it reaches a converted crate. land may depend on wuji-api, an interface.
- **Callers' traits come with their first users.** The plan says each crate gives its callers a trait in wave 3. Only
  the op log's trait has users in wave 3. join's and snapshot's first user is land, in wave 4, and folders' is
  `verbs`, in wave 5. A trait cut now would have no caller ("no caller, no method", SPEC-api), and would be cut
  again from what land and verbs actually call. So each comes in its first user's wave. The plan's done line for
  wave 3 (stand-ins, depth, allowlist, clean proofs) is unchanged.

## Not chosen
- **One implementation crate per logic crate** (folders-files, snapshot-files, join-files). It would make three
  copies of the same file work, plus three stand-ins.
- **FileSystem methods named for each moved function** (write_folder_record, write_join_state, ...). That would put
  the logic crates' layout and record text into the implementation, which is the wrong level.
- **LogOps as oplog over oplog-memory and git-memory**, with no simpler stand-in. folders' tests would then reach
  through oplog's logic, two levels deep, against house rule 5.
- **Path forms with a temporary allowlist.** Above.

## Settled in the preflights (2026-12-22, Designer-Wuji; Coord-gitio #18487, Coord-oplog #18488)
- **clone_tree answers one build dir's BuildDirClone.** gitio proposed `io::Result<()>` with BuildDirClone kept in
  folders. But the macOS clone is made on descriptors walked from the two roots, so nothing put in place by name
  after the look is cloned; a caller that looked by path and then asked for a clone would lose that. The walk and
  its refusals stay with the clone, in the implementation, as the spec already said ("copy_tree and its
  file-descriptor walk").
- **unix_now is oplog's unix_seconds over the store's clock.** The spec's "oplog-files' unix_now" named the wrong
  function: that one takes no store and reads the system clock for its other callers, and stays as it is.
- **Smaller shapes taken as the coordinators picked them:** FsEntryKind, since EntryKind names git's entries;
  `pids() -> &dyn PidProbe`; the eight trailer keys; read and write_wuji_trailers kept in oplog for land and cli,
  with wave 3's three callers making the git call themselves; OpRecord's JSON and lock_name_is_queued kept in oplog
  (no inherent impl on a foreign type); LogOwner beside StoreOwner; git-memory holding its FileSystem by Arc;
  LogMemory's apply answering stale, held and protected as oplog's does.
- **Depth counts a test's own dev-dependencies as the first link.** A test builds them, so a stand-in it names adds
  its chain; cargo builds no dependency's dev-dependencies, so nothing below that link counts them.
- **join's preflight (Coord-join #18522), all six picks taken.** Paths stay `Path`, not text, as wuji-types
  already carries them, so a non-UTF-8 path is reachable on a stand-in. read and list follow links as std does.
  system-memory can make a file vanish just before remove_file, so the race join puts back is tested without a
  second process. git-memory's replay keeps join's empty-commit rule, and a test can set it to keep what it
  empties as git 2.46.0 does, since join's fall-back exists for that git. tests/join_rit is a RIT. A trace of
  git calls proves how join is built, not what it does, so those asserts become outcomes.
