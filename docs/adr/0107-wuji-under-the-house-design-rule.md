# 0107: Wuji under the house design rule: layers, interfaces, stand-ins and conditions

- Date: 2026-12-17
- Decided by: Bob. The house design rule is from 2026-12-13, and the test clean-up was ordered for every team on
  2026-12-17 (BRIEF-test-cleanup-every-team-2026-12-17), through creator (#15469, #15482). Creator approved Wuji's
  plan as written (#15488). The calls below are Designer-Wuji's, while Bob is away, and are on his review list.
- Spec changed:
  - SPEC-layers (new): kinds, the dependency check, stand-ins and contract suites, depth, CONDITIONS.md.
  - SPEC-api (new): wuji-types, the wuji-api git traits, git-memory, the contract suites, wave 1.
  - SPEC-gitio: gitio implements the traits; its types move to wuji-types; `push` and `range_diff` are deleted.

## Why

- **What was measured** on develop at 62e33238:
  - 5,830 tests.
  - 4,003 of them declared `rit`, meaning they reach outside their own crate.
  - Every cli test (2,806) is in a crate four dependency links deep.
  - Behind that, no git interface existed. 317 source files across six crates took the concrete `gitio::Git`
    (Coord-gitio's survey), so every logic test ran git in a throwaway repository.
- **Bob's rule answers it.** Logic depends on traits, and a stand-in that runs no process stands under the logic's
  tests. One contract suite per trait, run on both sides, keeps the stand-in true to git.
- **The traits are cut by subject:** repository facts, refs, objects, history, the folder and the remote. That
  makes each function state what it touches and keeps stand-ins small. They are not cut read from write, because
  most callers read and write the same subject.
- **The traits keep gitio's method names and answers**, and gitio keeps its inherent methods and re-exports the
  types through the waves. So wave 1 changes no caller, and each later wave moves its own crate's imports.
- **git-memory merges path by path.** A line-by-line merge in a stand-in would be a second git to keep true. The
  contract suite holds only the cases where the two agree, and a test that needs more is not a logic test.
- **The kinds live in the program's check (`kinds.txt`), not in each Cargo.toml.** One place states the layout and
  a change to it is one file. Each zone would otherwise need a request for one line.
- **Calls between logic crates go through traits as well.** Otherwise land's tests would still run join and
  snapshot for real, as they do today.
