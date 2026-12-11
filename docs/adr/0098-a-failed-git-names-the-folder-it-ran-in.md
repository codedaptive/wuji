# 0098: a failed git names the folder it ran in

- Date: 2026-12-11
- Decided by: Designer-Wuji while Bob is away, taking the gitio coordinator's pick. The orchestrator ordered the
  work after folders asked for it.
- Spec changed: SPEC-gitio Step 2, the new "A failed git names the folder it ran in".

## Why
- **The error did not say where git ran.** ccvcslib runs git with the folder as its working directory (its
  `git_command.rs`), so the args a failure carries never name it. A failed status in one of thirty request folders
  read the same as in any other, and nobody could run it again to see.
- **`-C <folder>` at the front of the args.** `git -C <folder> <args>` is the same command, and every caller
  already prints a GitError's args (Display, cli's op-log report), so each of them names the folder with no change,
  in a form that can be run again as written.
- **No field.** A field would change every place in seven crates that builds a GitError, as ADR 0082 and ADR 0093
  found for theirs.
- **What reads the error is kept whole.** ccvcslib's text is left as it is, so the signal tail has no `-C`, and
  is_killed_by_signal also matches with the leading pair left out. Errors with no args gain none, so
  is_unavailable and the refusal form are as they were.
- **Scope.** Every call given a folder, writes as well as reads, since a failed write in a folder is just as hard
  to place. A call in the `Git`'s own repository folder is left as it is: that is the folder the caller is in.
- **Not taken.** A folder named in `stderr` (as `in <folder>: ...`): it would break is_unavailable's exact text,
  signing_failed's prefix and the signal tail. Naming the repository folder on every call: it adds a long path to
  every error for a folder the caller already knows.
