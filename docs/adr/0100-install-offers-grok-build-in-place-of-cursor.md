# 0100: install offers Grok Build in place of Cursor

- Date: 2026-12-11
- Decided by: Bob, through creator. Written by Designer-Wuji while Bob is away.
- Status: accepted, not built. Bob queued it for when the stop on new work lifts; the cli work order is cut then.
- Spec changed: SPEC-cli 07 "ccwuji install" items 3 and 4; SPEC-platforms "Install and uninstall on Windows",
  the harness skill row.

## What changed
- install's harnesses are claude, codex and grok. cursor is gone from the list.
- grok is detected by `~/.grok` in HOME. Its skill file is `~/.grok/skills/ccwuji/SKILL.md`, or
  `<project>/.grok/skills/ccwuji/SKILL.md` with `--location local`.
- `--target cursor` becomes an unknown name (exit 2), under the existing rule for unknown names. install never
  writes `.cursor`.
- A skill file an earlier install wrote under `.cursor` stays in install's record, and uninstall removes it by the
  record as before. install does not go looking for it.

## Why
- **Bob's pick.** Bob dropped Cursor and added Grok Build, both its CLI and its desktop app. install still asks
  about each harness and changes nothing without a yes (item 3 already says so).
- **One harness name covers both Grok Build apps.** On this Mac the CLI is `~/.local/bin/grok`, a link to
  `~/.grok/bin/grok` (grok 2.0.15). Its README lists the skill folders it reads as `./.grok/skills/`,
  `<repo_root>/.grok/skills/`, `~/.grok/skills/` and `~/.claude/skills/`. The desktop app is
  `/Applications/Grok Build.app`, whose bundle still calls itself Cursor (3.34.8). Its workbench code lists
  `.grok/skills` among the skill folders it reads. That was read from the code, not seen in a run; the work order's
  check on this Mac (SPEC-cli 07 "Done") is where it is proven. The global and local paths above are those
  folders.
- **Only the skill file.** Wuji wires a harness with a skill file and nothing else: it has no MCP server, so
  `grok mcp add` does not apply. install writes nothing into `~/.grok/config.toml`, `~/.grok/commands` or
  `~/.grok/trusted_folders.toml`.
- **`.cursor` would now detect the wrong app.** The Grok Build desktop app writes `~/.cursor` itself (on this Mac
  it wrote `agents`, `skills-cursor` and `argv.json` there today). Detecting cursor by that folder would wire a
  harness Bob no longer offers.
- **Not chosen:** skipping grok when claude is wired, on the grounds that Grok also reads `~/.claude/skills`.
  Bob asked for Grok as a harness of its own. The two copies hold the same compiled text under the same name.
