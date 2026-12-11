# 0092: the Rust floor, `--key` as built, and what the snapshot leaves out

- Date: 2026-12-10
- Decided by: Designer-Wuji, on the orchestrator's recommendations and the lanes' findings from the claims check of
  the 0.9.4 documents. Bob is away. Two of the three write down what is built. The third is a new status line,
  cli's own pick.
- Spec changed: SPEC-platforms (the Rust floor); SPEC-cli 01 "Operation key"; SPEC-cli 02 status ("What the snapshot
  leaves out"); SPEC-snapshot WO-snapshot-1 (`left_out_by_folder`). README and llms.txt: the `--key` line.

## Why
- **The Rust floor had no spec line.** The workspace sets `rust-version = "1.95"`, and CONTRIBUTING says Rust 1.95
  or newer. Reviews of four lanes asked where that floor is written and how it is proven. It is proven by
  `cargo +1.95.0 check --workspace --all-targets`, kept as a ccjin receipt. No make target runs it, so the spec
  says when it is run again by hand, and that a change raising the floor changes the line with it.
- **`--key` did less than the spec said.** SPEC-cli 01 said `--key` is passed to oplog as the op key, with save and
  the landing verbs as exceptions. In the code, folders, join, snapshot, land and evidence build their own op keys.
  undo's key is `undo:<op id>`. Only restore, and commit-files in a zone folder, record the key a caller gives.
  Everywhere else it names the lock's holder. The spec now says what is built, and so do README and llms.txt,
  which had said only restore records it. Making every verb record the caller's key would be a new decision; it is
  on Bob's next-review list, not here.
- **status said two things about the same files.** In a repository that tracks files under `target` or
  `node_modules`, an edit there showed in status's changed line, and status then said `everything is saved`. The
  snapshot leaves those folders out, so a save could not keep the edit, and no answer said why. status now names
  those paths and says `everything else is saved`. The names of the left-out folders live in one snapshot function,
  so status and the snapshot cannot drift apart.
- **Corrected the same day.** The config's build folders may have several parts, such as `build/out`, and gitio's
  exclude matches them as a run of parts. left_out_by_folder now matches the same way, so status and the snapshot
  agree for those folders too.
