# WO-land-7: name the squash that broke the suite

## bisect(git, refs, last_pass, failed, test_command, timeout) -> Culprit {commit, change_id: Option, zone: Option} | NotFound
- Candidates: `rev-list --first-parent last_pass..failed` on the origin branch, oldest first: each landing, and each
  commit-files commit on it (03, commit_files_with_commit_hooks), probed like any other commit.
- Wuji's own binary search: for each probe, a detached throwaway worktree at that commit (gitio
  worktree_add --detach, in the folder the caller gives as `wuji-bisect-<op id>`, the id from the op log's
  new_op_id, new for each probe; cli gives the system temp dir, wave 4), the caller's command run in it with the timeout and in
  its own process group, exit 0 = pass. The worktree is removed after each probe, also on failure; a test
  that checks nothing is left behind looks for that prefix. On Windows
  the probe runs in a job object of its own instead, and a probe past its timeout has the whole job ended
  (SPEC-snapshot, SPEC-platforms On Windows 3, ADR 0029).
- No `git bisect` state is written in any folder or the store. No ref moves.
- Answers the first failing commit, with the change ID and zone from its squash's trailers (through the merge's
  second parent when the landing was a merge). failed passes, or last_pass fails: NotFound saying which.
- A landing made on a resolution (03, ADR 0083) is named with it by `culprit_resolution(git, commit) ->
  Result<Option<Oid>, BisectError>` (as built), which the caller asks for the culprit. Culprit keeps its three
  fields, since cli builds it. It answers the commit that the newest done `land` op whose last move ends at
  `commit` records as its `resolution` value, read from the op log (oplog read_valued_log). That op alone decides:
  one with no `resolution` value answers None, even when an older op for the same commit holds one, and so does a
  log holding no such op. The landing message is a plain landing's, so the log is where a resolved landing is told
  apart. It reads only.
  - A `resolution` value that is not a commit id is an error, never None: Wuji wrote that value, and a record it
    cannot read back is refused, not read as absent (as join's RecordedStateCorrupt is, SPEC-join WO-join-5).
    BisectError::Git, with gitio's refusal `the land op <op id> that landed <commit> records a resolution that is
    not a commit id: <value>`.
  - BisectError gains no arm, since cli matches it exhaustively. An op-log failure is BisectError::Git: git's own
    as it is, and any other as gitio's refusal `reading the op log failed: <why>` (as built).
- A probe that times out is a fail (not exit 0); the report says "timed out" for that probe.
- last_pass not on failed's first-parent line: refused before any probe, naming both commits.
- change_id and zone are each an Option: a commit with no squash trailers is still named as the culprit, and the
  report says it carries no squash trailers. A commit-files commit is such a commit: one parent, so it is read
  as itself, and a message with no Wuji trailers reads as all absent (oplog read_wuji_trailers), not as
  CulpritError::Trailers, which is only git failing or a malformed Wuji-Change-Id. It is named as itself, never
  as the landing below it: that landing passed when probed, so the committed files changed the outcome.
- Wuji picks no tests: the command is the caller's.

## Tests
ZUT: the search over a pass/fail table; reading the change ID from a fast-forward and a merge landing; a one-parent
commit with no trailers named with neither; the resolution read from the newest land op's values, None without
one, and a value that is not a commit id refused.
RIT (Nagatha): five landings, the third breaks a script; bisect names it and leaves no worktree behind.
