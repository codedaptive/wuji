# 0095: Why git could not be run

- Date: 2026-12-11
- Decided by: Bob, through creator, required for diagnosis. The orchestrator asked the designer for the spec line
  and asked ccvcslib for the form. Bob is away; whether ccwuji raises its own open-files limit is left for him (below).
- Spec changed: SPEC-gitio "Why git could not be run"; SPEC-cli 01, the git floor's could-not-be-run refusal.

## Why
- **The gap.** Every git that could not be run reads "git could not be run" and nothing more. ccvcslib before v0.7.3
  drops the OS's answer when a spawn fails (v0.7.1 `git_spawn_sets.rs`: `command.spawn().ok()?`). So a
  missing git, a git the OS refused to start for lack of processes or open files, and a stopped call all look the
  same. The floor's next step ("put a working git first on PATH") is wrong advice for the second.
- **The reason comes from ccvcslib.** Every verb runs git through it, so its answer is to carry the step that
  failed, the git path, and the OS error number and text, and to retry a refusal the OS gives for a moment (EAGAIN,
  EMFILE, ENFILE) inside its spawn; v0.7.3 does, in the shape below. gitio passes the reason on unchanged and adds no retries, so there is one place
  that decides how hard to try.
- **No new field.** `GitError` keeps args, code and stderr, as for a killed git (ADR 0082). `is_unavailable()` reads
  the bare text or the prefix, so cli's floor check still tells the case apart without reading the reason itself.
- **The floor keeps its next step.** The cause is added to the line, not used to choose a next step: the reason is
  ccvcslib's text, and cli does not parse it.
- **Not decided: the open-files limit.** The orchestrator asked whether ccwuji raises its soft open-files limit to
  the hard one at start (launchd gives 256 on macOS). Until the reason shows that open files are what fails, Wuji
  changes no limit of its own. The question is on Bob's next-review list.
- **Settled on v0.7.3 (2026-12-11).** ccvcslib gave the reason in a different shape from the one asked. A git found
  that would not start is Failed, not Unavailable: its message is `git could not be started: <program> in <dir>:
  <error>`, then ` (tried <n> times)`, with the OS error number in `VcsFailure::os_error`. It retries EAGAIN, EMFILE
  and ENFILE twice more, except on Windows. Unavailable now means only that no git was found, or that ccvcslib's own
  time limit stopped git. gitio maps a Failed with `os_error` set to the could-not-be-run error with that message as
  its reason (`git could not be run: <message>`), so is_unavailable and cli's floor treat it as before. That is the
  answer this ADR wanted: a refused start told from a missing git, by the floor that already handles both. The
  error keeps no args, so ADR 0098's folder rule adds none, and the message already names the folder. A Failed with
  no OS error, unreadable output among them, stays an ordinary failed git. gitio gains
  `GitError::unavailable_reason()`, so cli takes the cause from gitio without reading the text, as it asks
  signing_failed and is_killed_by_signal (ADR 0081). The pin moves to v0.7.3, which also brings the signing forms
  (ADR 0093) and the config read with scope and file (ADR 0086). From v0.7.2 a missing folder is NotAWorkingCopy,
  where it was Unavailable.
