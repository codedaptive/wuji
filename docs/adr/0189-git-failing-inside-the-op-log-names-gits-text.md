# 0189: git failing inside the op log names git's text

- Date: 2026-12-26
- Decided by: Designer-Wuji under RD-away, taking cli's pick (#30001, Kong's FIX-FORWARD ztxovsol#2). For Bob's
  review.
- Spec changed: SPEC-cli/06-landing-verbs.md, "git failing inside the op log".

## Why
- **Some reports hid git's text.** The landing reports printed `git failed inside the op log` and then a line of
  their own making, `git <args> exited <code>: <first stderr line>`. snapshot, sweep and folders sent an
  OplogError::Git to their catch-all arm, `the op log could not be read or written`, which names no git at all.
  The spec covered only the landing reports.
- **The line of their own making lost the signal.** ADR 0082 (Bob) has a stopped git name its args and the signal
  that ended it, written as the last line of GitError's stderr: `git <args> was stopped by signal <n>`. Taking the
  first stderr line dropped it.
- **One format, in one place.** GitError's Display already prints the args, the exit code and the whole stderr.
  cli's own `git_failure_line` was a second format beside it (Kong's ztxovsol#3, house design rule 1). Every
  report now prints `git failed inside the op log: <GitError's Display>`, on one line.
- **What stays.** Exit 5; the report never says nothing moved, since the intent may stay open for recover. The
  other arms of these reports are unchanged. undo's `git failed while undoing` and the bare sentences in Kong's
  ztxovsol#4 are not covered here.
