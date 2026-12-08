# 0052: merge attributes include the repository's info/attributes

- Date: 2026-12-08
- Decided by: the ninth gap in codeteam's move to ccwuji, sent by Designer-CodeteamJJ (#10136) and passed on by
  Orc-Mortar (#10137) first in the queue: Wuji must honour merge attributes in `$GIT_DIR/info/attributes` as git
  does, not only those in the committed `.gitattributes`. codeteam's install writes `merge=union` there for
  CHANGELOG.md and DECISIONS.md, and jj and git honour it. Written by Designer-Mortar while Bob is away; the form
  below is the designer's.
- Spec changed:
  - SPEC-gitio WO-gitio-2 "Merge attributes": merge_tree and replay pass `--attr-source=<commit>` and shut out no
    attribute file, so git reads all of them in its own order, from the system file, lowest, to the repository's
    `info/attributes`, highest, read from the common directory by every folder.
  - SPEC-join WO-join-1 and WO-join-5: merge attributes from a commit are read that way, `info/attributes` among
    them; a join ZIT proves it from a linked folder.
  - SPEC-land 01: squash, would_merge and every landing merge read them the same way; a land ZIT proves it for
    would_merge and squash.

## Why
- **It already works; the spec said less than git does.** gitio runs merge-tree and replay through ccvcslib with
  the global `--attr-source=<commit>` option. That option replaces only where `.gitattributes` is read, the
  commit's tree in place of the folder's; git still reads `info/attributes` above it. ccvcslib's runs set no
  `GIT_ATTR_NOSYSTEM` or `core.attributesFile` (only its fixed-diff runs do), so nothing is shut out. Orc-Mortar's
  probe on git 2.56 showed `merge=union` written only in `info/attributes` merges clean in merge-tree and replay,
  from the main folder and from a linked one, and conflicts without it. The spec said "merge attributes from onto",
  which reads as the committed file alone, so codeteam asked. No code changes; the two ZITs hold it in place.
- **git's order, not a new one.** Wuji makes the merges git would make. A team that writes a rule where git reads
  it gets that rule in Wuji's merges too, from the same files and with the same precedence. Wuji names no attribute
  file of its own.
- **One file for the whole repository.** `info/attributes` lives in the common directory, so every folder of a
  repository, the main one and each linked one, merges by the same rules. Two folders cannot merge one change
  differently.
- **A merge reads local rules.** A merge's result can now depend on a file no commit holds, as git's own merges
  do. make_partner_merge is still deterministic for the same rules, and the rules are the repository's setup, which
  every folder shares.
- **Not chosen:**
  - Committing the rules into each team's `.gitattributes` at the move. This was codeteam's fallback. It would
    add a file to every team's history for a rule git already reads where it is.
  - Reading only `.gitattributes`, by shutting the other files out. Wuji's merges would then differ from git's and
    jj's in the same repository, and codeteam's logs would conflict on their first landing.
