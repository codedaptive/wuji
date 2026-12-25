# SPEC layers: the house design rule in Wuji (ADR 0107)

Wuji follows the fleet's house design rule (Bob, 2026-12-13):
- every function lives in the lowest crate that covers its callers, and nothing is duplicated;
- a crate is reached only through its interface;
- logic depends on interfaces, never on implementations;
- a unit test proves one level.

This spec says how Wuji's crates are laid out to keep that rule, and how the layout is checked. The conversion runs
in waves, bottom up (ADR 0107):
1. gitio, with `wuji-types`, `wuji-api` and `git-memory` (SPEC-api);
2. oplog;
3. folders, snapshot and join;
4. land;
5. cli.

Until its wave, a crate keeps its old dependencies, and the allowlist below names them.

## Kinds

Every workspace crate has exactly one kind.

| Kind | Holds | May depend on (workspace crates, `[dependencies]`) |
|---|---|---|
| data | plain types and their pure methods: parsing, display, comparison | nothing |
| pure | functions with nothing behind them: no git, file, process, clock or environment | data, pure |
| interface | traits, and their contract suites (below) | data |
| logic | decisions and orchestration over interfaces | data, pure, interface |
| implementation | the real adapters behind the traits, and the stand-ins | data, pure, interface |
| program | the binary: arguments, joining implementations to logic, printing | any |

- **What the table judges.** Only dependencies on workspace crates, and only in `[dependencies]`.
  - External crates are not judged by kind. That covers std, ccvcslib, tempfile and the JSON and TOML readers.
    Only gitio depends on ccvcslib (SPEC-gitio).
  - `[dev-dependencies]` are not judged: tests name the stand-ins and testkit.
  - `[build-dependencies]` belong to the program alone: cli's build.rs reads HEAD through gitio.
- **The crates and their kinds:**

  | Crate | Kind |
  |---|---|
  | wuji-types | data |
  | wuji-api | interface |
  | gitio | implementation |
  | git-memory | implementation |
  | oplog-files | implementation |
  | oplog-memory | implementation |
  | wuji-system | implementation |
  | system-memory | implementation |
  | join-memory | implementation |
  | snapshot-memory | implementation |
  | folders-memory | implementation |
  | land-memory | implementation |
  | testkit | implementation |
  | oplog, folders, snapshot, join, land, verbs | logic |
  | cli | program |

  - Wave 2 splits oplog's files, locks, processes, clock and random source into `oplog-files`, with `oplog-memory`
    its stand-in (SPEC-api).
  - Wave 3 moves folders' and snapshot's disk, space, volume and process work into `wuji-system`, with
    `system-memory` its stand-in (SPEC-api, ADR 0122).
  - Wave 4 adds `join-memory` and `snapshot-memory`, the stand-ins of join's and snapshot's traits for land's tests
    (SPEC-api, ADR 0132).
  - Wave 5 moves cli's verb logic into `verbs`, which is logic, and adds `folders-memory` and `land-memory`, the
    stand-ins of folders' and land's traits for verbs' tests (SPEC-api, SPEC-cli "Wave 5", ADR 0142).
  - Each new crate is named here in its wave.
- **Calls between logic crates go through a trait.** verbs calls folders, snapshot, join, land and the op log; land
  calls join and snapshot; folders, snapshot and join call the op log. Each call goes through a trait in
  `wuji-api` that the lower crate implements. Only the program joins them. Each such trait comes with its first
  users (ADR 0122): LogOps in wave 3; join's and snapshot's in wave 4, when land moves; folders' and land's in
  wave 5, when `verbs` does. A trait that exists already grows by what its new users call.
- **A crate not yet converted** that calls a converted one passes what the converted one asks for, with no new
  allowlist line: land, until wave 4, builds oplog's Log from what oplog gives it (SPEC-api), and takes a FileSystem
  or Runner it needs from its own caller as an argument (`&dyn`, from wuji-api, which land may depend on). There
  are no path forms in wave 3: every caller of folders, snapshot and join changes in the wave's set.
  In wave 4 the program builds what land is given: the git handles, a Log for each repository land moves refs in
  (the guarded origin's included), the Join, the Snapshot and the System. land builds none of them, and has no path
  forms; every caller of land changes in the wave's set (SPEC-land "Wave 4").
  In wave 5 the program builds what verbs is given: the git handles, the op log's store from oplog-files and the
  Log over it, the guarded origin's handles as land's two functions find it, the System, and the Folders, Join,
  Snapshot and Land over those. verbs builds none of them. No crate keeps a path form or a form kept for an
  unconverted caller, since none is left (SPEC-cli "Wave 5").

## The dependency check

A test of the program, in `crates/cli/tests/layers/`, keeps the table true.
- **Inputs.**
  - The kinds come from `kinds.txt` beside it, one `<crate> <kind>` per line. Every workspace crate is named once.
  - The dependencies come from `cargo metadata --format-version 1 --no-deps --offline --locked`, run at the
    workspace root: each workspace package's normal dependencies on workspace packages.
    - Its JSON is parsed with serde_json, a cli `[dev-dependencies]` entry only, so it never ships in the binary
      (Coord-cli #15715). The test holds no JSON or TOML reader of its own.
- **It fails, naming each, on:**
  - a workspace package missing from `kinds.txt`;
  - a `kinds.txt` line that names no package, or an unknown kind;
  - a package named on more than one `kinds.txt` line;
  - an `allowlist.txt` whose lines are not in sorted order;
  - a dependency `<from> -> <to>` the table forbids that `allowlist.txt` does not hold;
  - an `allowlist.txt` line that is no longer a dependency, or is now allowed. So the list can only shrink.
- **The allowlist** is `allowlist.txt` beside the test, one `<from> -> <to>` per line, sorted, with no other text.
  - The check and its first allowlist are written in wave 2's set (WO-cli-layers; wave 1's was never built), with
    every breach standing when that set lands. Each later wave removes its crates' lines.
  - So the first allowlist holds `oplog -> oplog-files` and no `oplog -> gitio` (ADR 0120). That line carries oplog's path
    forms, which build the store from `<git-common-dir>` for the callers that have not moved yet (SPEC-oplog "Wave
    2"). It goes with the path forms, when the last of those callers moves (wave 5 at the latest).
  - Wave 3 removes `folders -> gitio`, `folders -> oplog`, `join -> gitio`, `join -> oplog`, `snapshot -> gitio`
    and `snapshot -> oplog`, and adds none. land's lines stay until wave 4.
  - Wave 4 removes `land -> gitio`, `land -> join`, `land -> oplog` and `land -> snapshot`, and adds none. Only
    `oplog -> oplog-files` is left (ADR 0132).
  - It is empty when wave 5 ends: wave 5 removes `oplog -> oplog-files` with oplog's path forms (SPEC-oplog "Wave
    5"), and adds none. cli, the program, may depend on any crate, so its own lines were never on it.
- **Level.** The test runs cargo, so it is a zit of the cli zone.

## Stand-ins and contract suites

- **One stand-in per trait.** Each trait in `wuji-api` has one stand-in: an implementation crate whose name ends in
  `-memory`. A stand-in holds its state in memory, and runs no process and touches no file or clock.
- **One contract suite per trait.** It lives in `wuji-api`, behind the cargo feature `contract`.
  - Each case is a public function. It takes a factory that makes a fresh, empty instance, sets up its state only
    through the traits' own methods, asks, and checks the answer.
  - The cases are listed once, in a macro of `wuji-api`. Every implementation and every stand-in runs that list
    from one test file, one `#[test]` per case.
  - On the real side, the factory makes its own throwaway repository (testkit), as every Wuji test does.
  - A case the stand-in cannot honour is not a case of the suite. It is a test of the real implementation alone.
- **Logic tests use stand-ins.** A logic crate's tests, zut and zit, reach what lies below the crate only through
  stand-ins. A test that needs the real implementation belongs to one of two places: the implementation's contract
  case or own test, or the program's end-to-end tests.

## Depth and levels

- **Depth.** A test is deeper than 3 links when its crate has a chain of more than 3 dependency links among
  workspace crates. That is the measure Ting's refactor candidates use (SPEC-ting-server, "deep"). A test builds
  its own crate's `[dev-dependencies]`, so a chain may start with one; below that first link only `[dependencies]`
  count, since cargo builds no dependency's dev-dependencies. So a stand-in a test names adds its own chain, and a
  stand-in keeps its normal dependencies to wuji-api and wuji-types. Under the table,
  only the program can be that deep. The measure goes by crate, not by what a test calls: every cli test is deep by
  it, the dependency check included. A wave's "no test deeper than 3 links" covers the crates that wave converts,
  so cli's tests are judged at wave 5.
- **When wave 5 ends, the program's end-to-end tests and the dependency check are the only deep tests.** By then
  cli holds no other tests: its verb logic and their tests have moved to `verbs`. Until then cli's other tests are
  deep too, and are judged at wave 5. The end-to-end tests run each verb once through the binary, plus the cases a
  verb's spec names as end-to-end.
- **Levels.** Each test file keeps its `codechi:test <level>` line.

## CONDITIONS.md

- **What it holds.** Each crate has `crates/<crate>/CONDITIONS.md`, in the form Dan's use.
  - Each public function or method has a heading naming it (`## <name>`).
  - Under the heading, one line per condition the function must meet: each class of input, each boundary, each
    error. Each line has the form `- <condition> — <test file>::<test name>`. A table test, one test whose cases
    are rows, may check several conditions: each line then names the test and its row, `<test file>::<test name>
    [<row>]`. A scenario test, one test whose steps check several conditions in turn on one setup, may be named
    by several lines, each naming the bare test. It stays one test, since splitting it would repeat its setup in
    each part.
  - A path form, a public function that is one call of its twin, has its heading with no lines (as SPEC-oplog's
    path forms carry none). A test that calls it proves the twin's conditions, so its lines sit under the twin's
    heading.
  - A worker, an `#[ignore]` test that a parent test starts as a child process, is named on its parent's line, after
    the parent: `<test file>::<parent> (worker <test file>::<worker>)`. It is kept while its parent is, and goes with
    it.
  - A trait method's conditions are its contract cases, written as `wuji-api contract::<trait>::<case>`.
  - The dependency check tests no function. Its conditions sit in `crates/cli/CONDITIONS.md` under the heading
    `## the dependency check`: one line for each failure it names, and one for a clean pass. The file starts with
    that heading, in wave 2's set, and cli's own functions get their headings in wave 5.
- **It is written before any test is rewritten.**
  - A test that no line names is deleted. Jin is told with `ccjin forget <test> --because <reason>`.
  - A condition that no test checks gets one.
- **The count.** The number of lines is the crate's condition total: the number of checks the crate needs, a table
  test's rows and a scenario test's lines counted one each. It goes to creator as the crate converts.
- **When a wave ends**, `ccjin prove --level zut` and `ccjin prove --level zit` are clean on the crates it touched.
