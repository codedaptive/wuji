# 0058: `save --path` commits only the named paths

- Date: 2026-12-08
- Decided by: creator #11179 (tao #27491, Coord-cli #6383), added to release 0.9.3, passed on by Orc-Wuji #11180
  with its recommendation, which this takes. Written by Designer-Wuji while Bob is away.
- Spec changed:
  - SPEC-cli 02 `ccwuji save`: `--path` names what to commit, not only what to exempt; the refusal's next says to
    name every path to commit.
  - SPEC-snapshot WO-snapshot-3: a SaveRule with `named` paths commits those alone.

## Why
- **A lead could not close one unit per commit.** `ccwuji save --path <file>` saved all eight changed files as one
  commit (b823eb7c), because `--path` only exempted a path from the checks and save always committed every path
  that differed from HEAD. A lead that proves each unit by itself needs each unit's commit by itself.
- **Exemption stays.** A named path still passes both checks (ADR 0031: refused files are saved "unless named"),
  so naming a path still means "save it as it is". Naming now also means "only these".
- **Nothing is lost.** The snapshot is taken of the whole folder before the commit, as always, so the paths left
  out are in the snapshot ref, and stay in the folder as unsaved work. The index is set to the new HEAD, files
  untouched, so status shows them unsaved.
- **Without `--path`, nothing changes**, and join and absorb, which take no `--path`, save as before.
