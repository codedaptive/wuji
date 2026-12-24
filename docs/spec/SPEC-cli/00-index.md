# SPEC cli: index

Crate `cli` is the one binary,
run as `ccwuji` (SPEC-cli 01 "Names"); it depends on every crate and is the only place that joins siblings: it reads
folder records, holds locks, runs recover, takes snapshots and moves folders for join and land.
The cli holds no version-control logic of its own: each verb is a sequence of calls into the
crates.

| Order | File | Needs first |
|---|---|---|
| WO-cli-1 the shell: arguments, config, folder context, output, exit codes | 01-shell.md | nothing: can start now |
| WO-cli-2 save | 02-status-save-need.md | WO-cli-1 |
| WO-cli-2s status, need | 02-status-save-need.md | WO-cli-2; WO-join-6, WO-snapshot-7, WO-gitio-16 (path_kind) |
| WO-cli-2a absorb (ADR 0049) | 02-status-save-need.md | WO-cli-2; WO-join-10, gitio tree_with_blobs, snapshot's saved_paths and refused_paths made public |
| WO-cli-2p save-push (ADR 0128) | 02-status-save-need.md | WO-cli-2; WO-land-8c push_checkpoint; init's `--checkpoint-remote` (01 "Config") comes with it |
| WO-cli-3 join, resolve | 03-join-resolve.md | WO-cli-1, WO-join-3 |
| WO-cli-4 undo | 04-undo.md | WO-cli-2 |
| WO-cli-5 folder and upkeep verbs | 05-folder-verbs.md | WO-cli-1 (attempts: WO-folders-6) |
| WO-cli-6 landing verbs | 06-landing-verbs.md | WO-cli-1 and each SPEC-land order as it lands |
| WO-cli-install: install, uninstall, --version | 07-install.md, 07-install-skill.md (the skill's words) | nothing: started 2026-11-18 |
| WO-cli-help: ccwuji help, --help, -h | 08-help.md | nothing; touches the shell's dispatch as WO-cli-install does |
| WO-cli-uninit: ccwuji uninit (ADR 0096) | 09-uninit.md | WO-cli-1; land guard_uninstall (SPEC-land 06) on ADR 0086's scoped read; folders remove_every_folder (SPEC-folders WO-folders-5) |
| WO-cli-10 add-release, releases (ADR 0131) | 10-releases.md | WO-land-15 |

Tests: ZUT for argument parsing, output rendering, exit-code mapping and each verb's decision as data.
RIT (Nagatha, cli_rit): the built binary run as a child process against throwaway repositories.
