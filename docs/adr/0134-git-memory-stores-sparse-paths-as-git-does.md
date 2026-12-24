# 0134: git-memory stores sparse paths as git does

- Date: 2026-12-23
- Decided by: Designer-Wuji, while Bob was away (RD-away), from gitio's sparse-normalize work (a wave 4 member) at
  the orchestrator's request.
- Spec changed:
  - SPEC-api, git-memory "Sparse paths": the stored form, the refusals, and what a stored path covers.
  - SPEC-folders: "`.` is the whole tree" says how git stores a lone `.`; ConeSet's `["."]` for a whole folder is
    folders' own answer.
  - SPEC-gitio: this Mac's git is 2.54.0.

## Why
- **The stand-in must keep the list git keeps.** gitio's probes on git 2.54.0 showed that `git sparse-checkout set`
  and `add` do not store a path as they are given it:
  - they trim it and resolve its `.` and `..` parts;
  - a last `.` or `..` part leaves a trailing `/`;
  - a path that resolves to the top is dropped, as is a path under a listed one.
  A stand-in that stored the paths as given would list what git never lists, and a folders test would pass on a
  list the real git never holds. So git-memory now stores the same form.
- **A trailing `/` changes what a path covers.** In cone mode, git reads a stored `a/` as the folder `a`'s own files
  only, not the folders below it. SPEC-api said a path covers a listed path and everything below it, which does not
  hold for `a/`. So the coverage is written out as cone mode has it: the top-level files, everything at or below a
  listed path, and the files directly in each folder that holds a listed path.
- **sparse_add keeps what is stored.** git adds to the list without storing the old entries again, so a stored `a/`
  stays `a/`. git-memory does the same.
- **folders' `["."]` stands.** git stores a lone `.` as nothing, but folders never hands `.` to git (ADR 0054): a cone
  holding `.` makes the folder whole, and folders answers `["."]` for a whole folder itself. Only the spec's wording,
  which put that value on gitio's list, changes.
- **The version.** This Mac's git is 2.54.0, and gitio's probes ran on it. The older spec lines on other git behaviour
  stay as they were checked.

## Not chosen
- **Keeping the stand-in's list as given and leaving the stored form to gitio's own tests.** That is how a stand-in
  drifts from the real thing: every sparse case folders runs on git-memory would rest on a list git cannot hold.
