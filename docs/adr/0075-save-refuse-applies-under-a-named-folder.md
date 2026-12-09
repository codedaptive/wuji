# 0075: the save rule applies under a named folder

- Date: 2026-12-09
- Decided by: Bob, 2026-12-09, taking Designer-Wuji's recommendation, relayed by creator. Written by Designer-Wuji.
  snapshot builds it; cli's 02 row says it.
- Spec changed: SPEC-snapshot WO-snapshot-3 ("Named paths only"); SPEC-cli 02 (`ccwuji save`, "Named paths").

## Why
- **`--path .` skipped the secrets check.** ADR 0058 exempted each named path from both of save's checks, and
  ADR 0062 made `.` name the whole tree. Together, `ccwuji save "<sentence>" --path .` committed every changed
  path with save_refuse unread, a `.env` or a private key included.
- **A path named exactly still passes; one under a named folder does not.** Naming a path is how an agent says it
  means to save that file as it is, so the exact name keeps its exemption from the save rule. A named folder
  speaks for its paths' place, not their content: everything under it stays exempt from the outside check, and
  each path under it still meets save_refuse. A refused path's next names it exactly, as before.
- **Not taken.** Refusing a named `.`: ADR 0062 made it a plain form, and its lifting of the outside check is
  still of use; the hole was only the pattern check. Keeping both exemptions: that is the hole.
