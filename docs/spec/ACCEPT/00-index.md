# ACCEPT: `make accept`, the Done list

Done: `make accept` passes, and Bob reads its report. It runs the Done list below on throwaway repositories, in
minutes; moot-sized runs only when Bob says.

## What it is
- Kind: validation. It runs the shipped binary after landing, never in the landing check.
- A black-box drive of the built binary, run as `ccwuji` (the hooks it installs run it by the same name), child
  processes only: it links no Wuji crate and calls no
  library function. Plain `git` is used only where a Done step needs someone other than Wuji (a direct
  `git update-ref` the guard must refuse, a push to origin from a second clone) and to read state.
- Every step makes its own throwaway repositories under a temp dir and removes them: a working repo, a bare
  repository as the remote `origin`, and a second clone of the remote for "someone else". Never a real team's repo.
- Every git the tests and the drive run gets `GIT_CONFIG_GLOBAL=/dev/null`, `GIT_CONFIG_NOSYSTEM=1` and
  `GIT_ATTR_NOSYSTEM=1`, so no global or system git config, and no system attributes file, reaches it (land's
  finding: a global core.hooksPath leaks in; a system attributes file would bring merge rules no test wrote): make
  exports the three for every target, and the drive sets them again on the children it starts with a cleared
  environment. Wuji itself still reads the system attributes file in its merges (SPEC-gitio WO-gitio-2, ADR 0052);
  only the tests shut it out.
- Kills use the testkit crate's PATH kill shim (`write_git_path_kill_shim`, at a ref update; first on the PATH of
  `ccwuji`, before the drive's own PATH) and `run_with_kill_gate`: a real SIGKILL of the Wuji process, reaped before
  the next command; no timers, no product hook, no Wuji environment variable.
- Each step asserts outcomes, never timing.
- The steps' commands are shorthand: the drive passes `--actor` wherever the cli requires it, and reads outcomes
  by the code's own names (`origin-moved`, `after-published`, rereview's diff in `lines`, the op log's `reason`),
  saying so in the report where the text here words them otherwise.

## Where it lives, how it runs
- The drive is the binary's black-box test: `crates/cli/tests/accept/` (one file per Done step, below), each case
  `#[ignore = "acceptance: make accept"]` so no ZUT, ZIT or RIT run picks it up. It is neither a ZIT nor a RIT:
  it is acceptance, run only by `make accept`.
- `make accept` (root Makefile, Orc's): builds the binary, runs `cargo test -p cli --test accept -- --ignored
  --test-threads=1`, and writes the report. It makes no run on Windows or Linux and adds no
  line for one (SPEC-platforms, ADR 0045).
- **The drive run on Windows** (by hand, outside `make accept` and outside Done; cli #28616). A step or a check that
  needs what Windows lacks is gated, never failed: its block or line reads NOT RUN with the reason, which names the
  lacking thing as SPEC-platforms "Platform gates" asks ("needs unix" is not a reason). Today: step 3, its kill-path
  check and its kills (a SIGKILL: Windows has no signals), step 4 (the agent runs through
  `sh -c`), and step 6 only where it cannot be made portable: it keeps its git symlink where symlinks work, and on
  Windows it puts git's own folder on its restricted PATH when that folder holds none of the tools 06 keeps off it,
  else NOT RUN naming the tool found there (cli #28638). Step 0's portable checks run; its killed check (the drive's
  kill path, a SIGKILL of `sh` at an update-ref) is not a step of its own but step 3's first check, since it proves
  the path step 3 kills by and takes step 3's gate. No step is added to the Done list (cli #28638). Each gate is listed
  in its squash, as every platform gate is.
  Done stays `make accept` on macOS: a Windows NOT RUN neither meets nor fails it.
- The report: plain text, one block per Done step: PASS / FAIL / NOT RUN, then per check one line (what was done,
  what was seen), and for step 3 the op log lines of the killed op and its repeat. Written to
  `$ACCEPT_REPORT` (`make accept` always sets it; unset, the drive falls back to
  `$CARGO_TARGET_DIR/accept/report.txt`) and printed. The drive exits 0 only when every step that ran passed.
- Steps 1-3 always run, and step 6 (standalone Wuji, ADR 0158) once it is built. Step 4 runs when `ACCEPT_AGENT` names an agent command; step 5 only when Bob says
  (`ACCEPT_MOOT_COPY`). Unset: the step's block reads NOT RUN with the variable to set. Done is a report Bob reads
  with 1-4 PASS (and 5 when he asks for it).

## Orders
| Order | File | Needs first (verbs the drive calls) |
|---|---|---|
| ACCEPT-0 the drive's shell: temp repos, bare remote, second clone, `ccwuji` runner, report writer; Makefile target | 00-index.md | nothing |
| ACCEPT-1 the flow | 01-flow.md | WO-cli-5 folder verbs; WO-cli-6 squash, would-merge, rereview, land, back-out, publish, after-publish |
| ACCEPT-2 the guard | 02-guard.md | WO-cli-6 guard install |
| ACCEPT-3 nothing lost, nothing twice | 03-kill.md | ACCEPT-1's verbs; `ccwuji log` (built) |
| ACCEPT-4 the agent test | 04-agent.md | WO-cli-4 undo; the agent verbs |
| ACCEPT-5 disk | 05-disk.md | `ccwuji disk`, `ccwuji snapshot` (WO-cli-5); Bob's word |
| ACCEPT-6 standalone Wuji: sparse checkouts sharing dependencies, either order, immediate parent only, no Dan or Ting | 06-standalone.md | WO-cli-checkout, WO-cli-config-optional and WO-cli-push (SPEC-checkouts "Orders"; case 6 needs push) |

Every verb the Done list needs is on main (WO-cli-4, -5 and -6 published by 2026-11-17); Steps 0-4 pass on main
eabaf943. Step 5's drive is WO-cli-accept-5.
