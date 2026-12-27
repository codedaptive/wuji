use super::{HelpEntry, HelpGroup};

const BACKUP_TERM: &str = "backup, restore-backup <host>";
const BACKUP_LINE: &str = "make a backup; restore from one";

pub const FOLDER_GROUP: HelpGroup = HelpGroup {
    key: "folder",
    heading: "Making folders, publishing and upkeep",
    entries: &[
        HelpEntry { name: "init", term: "init", line: "write this repository's Wuji config" },
        HelpEntry {
            name: "folder",
            term: "folder new <path> --parent <branch> --branch <branch> --paths <path>...",
            line: "make a sparse checkout on a new branch from its parent",
        },
        HelpEntry {
            name: "push",
            term: "push <branch> [--remote <name>]",
            line: "push a branch forward to a remote under a lease and check it is there",
        },
        HelpEntry {
            name: "folder",
            term: "folder remove|widen|narrow",
            line: "remove a folder; widen a folder for one run, then narrow it back to its recorded paths",
        },
        HelpEntry { name: "snapshot", term: "snapshot", line: "save the folder's state to its hidden ref" },
        HelpEntry { name: "disk", term: "disk", line: "disk use per folder, the store, and what a sweep frees" },
        HelpEntry {
            name: "sweep",
            term: "sweep",
            line: "clear refs a sweep may drop, and idle build output with --idle-days",
        },
        HelpEntry { name: "log", term: "log", line: "the operation log" },
        HelpEntry { name: "restore", term: "restore <op id> <ref>...", line: "restore refs from the operation log" },
        HelpEntry {
            name: "guard",
            term: "guard install|status",
            line: "the git hooks that let only Wuji's own operations move the guarded branches; install's \
                   --protect <branch> lists a protected branch",
        },
        HelpEntry {
            name: "guard-hook",
            term: "guard-hook <name>",
            line: "run by git's hooks, not by hand; a refusal is exit 3, and git stops the push or the ref update it was preparing",
        },
        HelpEntry { name: "backup", term: BACKUP_TERM, line: BACKUP_LINE },
        HelpEntry { name: "restore-backup", term: BACKUP_TERM, line: BACKUP_LINE },
        HelpEntry {
            name: "add-release",
            term: "add-release (--feature|--major|--version <X.Y>) [--from ...]... [--policy-at <commit>] [--dry-run]",
            line: "open a release line's branches from .wuji/release.toml, locally and on its remotes; it never moves \
                   an existing branch (ADR 0131)",
        },
        HelpEntry {
            name: "releases",
            term: "releases",
            line: "list the release lines found, locally and on the policy's remotes (ADR 0131)",
        },
        HelpEntry {
            name: "stats",
            term: "stats",
            line: "how often requests needed paths outside their own, and the tokens saved",
        },
    ],
};
