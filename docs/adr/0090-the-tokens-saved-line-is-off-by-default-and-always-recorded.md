# 0090: the tokens-saved line is off by default, and every estimate is recorded

- Date: 2026-12-10
- Decided by: Bob, through creator, marked required. Written by Designer-Wuji. The names of the variable and of the
  report's fields are the designer's.
- Spec changed: SPEC-cli 01 "The tokens-saved record"; SPEC-cli 05 `ccwuji stats` (`--since`, the tokens-saved
  section); SPEC-cli 08 (the program help's lines about tokens saved, and stats' line).

## Bob's words
- "Off by default. It prints only when switched on: a setting in the tool's own config, or a public environment
  variable named for the tool (for example CCTAO_TOKENS_SAVED=1); CODETEAM_SESSION keeps switching it on for our
  teams so nothing changes for them."
- "Remove every instruction to the agent ('At the end of your reply, tell the user...', the 🌱 sign-off): the line
  is a plain output string, for example '[cctao] saved ≈ 128 tokens (estimate)'."
- "A savings report command ... that sums the tokens saved for a period (--since, default 7 days), per repository
  and in total, plain text and --json, from the record the tool already keeps on the machine; it works whether the
  line is on or off, and says the figures are estimates and how they are counted."
- Refined the same day: "(a) the report is part of the tool's stats command ... not a separate verb; (b) the tool
  always records the tokens-saved estimate for every call, on or off; (c) the toggle (tool config setting or the
  tool's public environment variable, CODETEAM_SESSION still on for our teams) controls only whether the savings
  line is printed in the output."

## Why
- **Readers outside our teams saw a line they never asked for.** Four outside reviewers, in two rounds, called the
  savings text a reason not to adopt the tools. Wuji's line has carried no instruction to the agent since ADR 0031;
  what changes here is that it is off unless switched on.
- **Three switches, read in one order.** The variable for one run, then the user's config file, then
  `CODETEAM_SESSION`. A user who set `savings_line` keeps their choice. Our teams see no change unless they set
  the variable or the key. The variable reads `1` and `0` as `CCWUJI_MOOT` does (ADR 0087).
- **The record no longer depends on a team session.** Until now a line was written only with `CODETEAM_SESSION`
  set, so a user outside a team had nothing to report on. Every estimate is now recorded on the user's machine. It
  goes in the same file under the user's state folder and is never sent anywhere. `session` stays, null outside a
  team, so codeteam's deck still totals its own lines.
- **Per repository needs the repository.** Each line gains `repo`, the common git dir. `folder` alone cannot group
  the folders of one repository. Older lines read as one row, "repository not recorded".
- **The report is in `stats`.** `stats` already reports how a repository is used. The tokens-saved section covers
  every repository in the user's record, so it also works outside a repository. `--since` changes only that
  section; the needs report stays as it was.
- **The documents follow the code.** README, AI_START_HERE, llms.txt and the skill keep describing the line as it
  ships today until the release that builds this. Then they say it is off by default and how to turn it on.
