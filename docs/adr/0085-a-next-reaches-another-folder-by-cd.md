# 0085: a next reaches another folder by cd

- Date: 2026-12-10
- Decided by: Designer-Wuji, 2026-12-10, from the orchestrator's review of cli's build of ADR 0083 and the zone
  pause (ADR 0079). Bob is away. Each point keeps to SPEC-cli 01's rule that a printed next is a step one can run,
  and adds no capability.
- Spec changed: SPEC-cli 01 (a step in another folder); SPEC-cli 03, 04 and 06 (the zone-paused nexts); SPEC-cli 05
  (`folder refresh` on a request or attempt folder); SPEC-cli 06 (`land --resolution`, the repeat); ADR 0081's
  quoting bullet, worded as SPEC-cli 01 words the rule.

## Why
- **A folder is reached, never passed.** The spec wrote the paused zone's next as `ccwuji resolve in <folder>`, and
  cli printed it as `ccwuji resolve --actor <name> in <folder>`, with the folder quoted as a fill-in word. resolve
  is an agent verb and takes no folder argument (SPEC-cli 01, Folder context). Pasted, that next is a usage error,
  against SPEC-cli 01's rule that a next runs as written. `cd <folder>, then ccwuji resolve --actor <name>` runs as
  written in every shell SPEC-cli 01 writes for. The folder is now a word of a command, so the quoting rule covers it
  with no new case. join's paused-zone next goes back with `cd <request folder>` before its join, since after the
  first `cd` the reader stands in the zone folder, where join is refused.
- **An attempt folder is not brought up by join.** `folder refresh` refused a request or attempt folder with the
  next `ccwuji join`. join is refused in an attempt folder (SPEC-cli 02), so for an attempt folder that step led
  nowhere. The attempt's work reaches its zone only through keep, then the request's join, so its next is the one
  join's own refusal in an attempt folder gives. A request folder's next reaches the folder by `cd`, as above.
- **A landing on a resolution repeats with its resolution** (as cli built it). Its refusals' nexts are the plain
  landing's. A plain repeat would land without the resolution and conflict again, so every next that repeats the
  landing carries `--resolution <resolution>`.
- **ADR 0081's quoting bullet said a next's words are quoted.** SPEC-cli 01 quotes only the words a next fills in:
  each path, ref, id or name it puts in a command. The ADR now says the same, so it cannot be read as quoting a
  next's fixed text.
