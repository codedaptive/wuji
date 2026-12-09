# 0082: a failed git names its args and the signal that ended it

- Date: 2026-12-09
- Decided by: Bob, 2026-12-09, taking the orchestrator's pick relayed by creator: ask team-ccvcslib for git's args
  and signal on VcsFailure, then say `git <args> was stopped by signal <n>`. team-ccvcslib answered in v0.7.0 (its
  section 25). Written by Designer-Wuji, who settled how gitio carries it. gitio builds it; the orchestrator moves
  the pin.
- Spec changed: SPEC-gitio Step 2 ("The pin" to v0.7.0, "A git that could not be run", the new "A git that failed,
  or was killed").

## Why
- **Nothing said which git failed, or that a signal ended it.** A git killed from outside (the OOM killer, a
  `kill`, another watchdog) reached Wuji with git's stderr and no exit status. The error named no git, and gitio
  passed on no args, so an agent saw a bare message with no clue what ran or why it stopped.
- **The question as first put was half wrong.** It said such a git read as "git could not be run". ccvcslib's own
  spec shows it already answered Failed. Only a git that never started, or one ccvcslib itself stopped at its
  stuck or total limit, answers Unavailable, which gitio words "git could not be run". What was missing was the
  args and the signal, and v0.7.0 adds both.
- **GitError carries it as text, not as a field.** gitio fills `args` from the failure and takes the failure's
  Display text as stderr, which ends with `git <args> was stopped by signal <n>` when a signal is set. The wording
  then lives in one place, ccvcslib's Display. No Wuji caller decides anything by the signal: a failed git is
  reported by its text. A new field on GitError would change every place in seven crates that builds one, to carry
  a number nobody reads.
- **Not taken.** A `signal: Option<i32>` field on GitError, for the reason above. It can be added if a caller ever
  needs to branch on the signal. Rewording "git could not be run" for ccvcslib's own stops: not part of the ruling,
  and those stops already say the git did not answer.
