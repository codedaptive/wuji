# 0087: a MOOT-aware mode hands MOOT the events agents meet

- Date: 2026-12-10
- Decided by: Bob, 2026-12-10, through creator: "all the tools should become moot aware mode that can log agentic
  trends and states into moot". The orchestrator's brief set the frame: off by default, on by config or an
  environment variable, never blocking or failing a verb, Wuji the same without MOOT, tests that need no MOOT. The
  designer wrote the spec within it; Bob is away.
- Spec changed: SPEC-cli 01 (the config key `moot` and init's `--moot` and `--moot-off`; the new section "The
  MOOT-aware mode").

## Why
- **What MOOT gets.** A trend is what a team keeps meeting, so Wuji logs the events that cost a team work: a
  conflict, a zone's replay paused, a resolve that finished, two open requests changing the same paths, a killed run
  recovered, an undo or a restore, and every refusal. Each is already in an answer Wuji gives, so the record holds
  only what that answer and its folder say, in fixed fields MOOT can count: kinds, verb, outcome, exit, zone,
  request, actor, the first line, owner, next, paths, closed ops and the codeteam session. Routine answers are left
  out, so the journal holds the trouble, not the traffic.
- **Off unless asked, both ways.** A repository turns it on in its config (`ccwuji init --moot`), and a run turns it
  on or off with `CCWUJI_MOOT=1` or `0`, so a harness can try it without touching the config and silence it for one
  run. Without either, nothing in Wuji's behaviour changes.
- **Through MOOT's command line, not its library.** `mootx01 query write_journal` files one journal entry, with
  tags, through MOOT's resident server when it runs and its stdio server otherwise. The designer ran that call on a
  throwaway estate and read the entry back. Linking a MOOT library would add a dependency to every build of Wuji;
  starting MOOT's program adds nothing to the build and needs nothing when MOOT is absent.
- **Never in the way.** The record is built after the answer is written, and `mootx01` is started with nothing
  attached and never waited for, so an agent's answer, exit and timing do not depend on MOOT at all. A fault on
  MOOT's side loses that one record and nothing else. At most one process per answer keeps a burst of verbs cheap.
- **cli alone.** Only cli holds every fact a record needs: the answer, the folder record, the config, and the
  intents recover closed. Its lock helpers already run recover and drop what it returns; they now keep it. No crate
  below cli learns of MOOT, so the layering (a crate depends only on crates below it; only gitio runs git) is kept.
- **Tests without MOOT.** A fake `mootx01` on PATH records the arguments it was started with, so every case,
  including a MOOT that hangs or fails, is proved in a throwaway repository with no MOOT installed and no timers.

## Not covered
- Routine answers, exit 4 (busy) and exit 5 (git or the disk failed) are not logged. Either can be added as a kind
  if the trend is wanted.
- What MOOT does with the entries (summaries, trends, lenses) is MOOT's.
- The documents say only what a release ships. The README, AI_START_HERE and llms.txt sections on MOOT, SECURITY.md
  (with the mode on, Wuji starts `mootx01` from PATH) and the list of what Wuji writes change in the release that
  ships this mode, not before.
