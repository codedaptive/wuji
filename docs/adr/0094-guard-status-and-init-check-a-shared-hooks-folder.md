# 0094: guard status and init check a shared hooks folder

- Date: 2026-12-10
- Decided by: Bob, through creator, required, from the second round of outside reviews: "automate the shared-hooks
  safety check instead of a warning to read". Written by Designer-Wuji; Bob is away.
- Spec changed: SPEC-land 06 ("guard_status runs the same check"); SPEC-cli 06 (`ccwuji guard status`); SPEC-cli 01
  (`ccwuji init`).

## Why
- **What ADR 0086 already does.** `ccwuji guard install` reads where core.hooksPath is set, and refuses a folder
  set in the global or system config before writing anything. Its refusal gives the two commands that give the
  repository its own hooks folder and keep the shared hooks through `--chain`. That is the check done by the
  program, at the one moment the harm happens. It is on develop as spec; the code waits on ccvcslib's read of a
  config value with its scope.
- **What it left out.** ADR 0086 listed what it did not cover. A guard installed in a shared folder before it, or a
  global core.hooksPath set after the install, was found by nothing: `guard status` did not look at the scope. So
  the README's warning was still the only defence there.
- **Now the program says it, in three places.** init says so in one line the first time the repository is set up,
  so a reader meets it before the guard. install refuses, as before. guard status reports it with install's words
  and next, and says when the guard's hooks are already in the shared folder. None of them refuses work or writes
  anything new: status and init only report.
- **Deleting hooks from a shared folder is the user's step.** Another repository's guard may run from the same
  folder, so the next says to delete Wuji's two hooks there only once no other guarded repository uses them.
- **Order.** It rides on ADR 0086's ccvcslib read, then gitio, land and cli, so it ships in the same release as
  0086's install check. Like ADR 0093, that is not 0.9.5; it is the first release after ccvcslib's. Until then the
  README keeps its warning.
- **Moved into 0.9.5 (2026-12-11).** Bob, through creator, from the third round of outside reviews (six of eight
  reviewers): ship the shared-hooks refusal in 0.9.5, not in the release after. That is ADR 0086's install check
  with this ADR's status and init lines, all riding on ccvcslib's scoped read of core.hooksPath. The spec does not
  change; the order stands, and 0.9.5 waits for ccvcslib's tag. README keeps its warning until the release that
  carries it.
