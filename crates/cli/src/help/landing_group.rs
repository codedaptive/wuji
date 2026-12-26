use super::{HelpEntry, HelpGroup};

/// backup and restore-backup share one row of the spec's table.
const BACKUP_TERM: &str = "backup, restore-backup <host>";
const BACKUP_LINE: &str = "make a backup; restore from one";

pub const LANDING_GROUP: HelpGroup = HelpGroup {
    key: "landing",
    heading: "Landing verbs (for the landing script)",
    entries: &[
        HelpEntry { name: "squash", term: "squash <zone> [--message <text>]", line: "make a zone's squash" },
        HelpEntry {
            name: "withdraw",
            term: "withdraw <zone> [--only <request>]",
            line: "withdraw a zone's squash, or one request's, before it lands",
        },
        HelpEntry {
            name: "would-merge",
            term: "would-merge <commit or change ID> [--with ...]...",
            line: "say whether it would merge into integration",
        },
        HelpEntry {
            name: "rereview",
            term: "rereview <reviewed commit> <new commit>",
            line: "the diff since a reviewed squash",
        },
        HelpEntry {
            name: "land",
            term: "land <commit> [--resolution <commit>]",
            line: "land a squash on integration; with --resolution, a conflicting one on a commit that resolves only \
                   its conflicted files",
        },
        HelpEntry {
            name: "commit-files",
            term: "commit-files <path>... [--message <text>]",
            line: "commit named files onto the zone, or onto integration inside a landing",
        },
        HelpEntry { name: "back-out", term: "back-out", line: "put integration back on origin" },
        HelpEntry {
            name: "publish",
            term: "publish [--no-push] [--catch-up]",
            line: "push integration to origin; with --no-push, move the local origin only",
        },
        HelpEntry {
            name: "publish-hotfix",
            term: "publish-hotfix <commit> [--no-push] [--catch-up]",
            line: "publish one commit on origin's tip, outside the batch",
        },
        HelpEntry {
            name: "evidence",
            term: "evidence add|list",
            line: "record that a piece of evidence holds for a commit; list a commit's evidence and what the rule \
                   still needs",
        },
        HelpEntry {
            name: "after-publish",
            term: "after-publish [<zone>] [--move <zone>]...",
            line: "bring zones onto the new origin",
        },
        HelpEntry {
            name: "promote",
            term: "promote <branch> <commit>",
            line: "move a protected branch forward to a commit and push it",
        },
        HelpEntry {
            name: "guard",
            term: "guard install|status",
            line: "the git hooks that keep integration, origin and the protected branches to Wuji; install's \
                   --protect <branch> lists a protected branch",
        },
        HelpEntry {
            name: "guard-hook",
            term: "guard-hook <name>",
            line: "run by git's hooks, not by hand; a refusal is exit 3, and git stops the push or the ref update it was preparing",
        },
        HelpEntry {
            name: "bisect",
            term: "bisect <last pass> <failed> --timeout <s> -- <command>...",
            line: "find the first landing where the given command fails",
        },
        HelpEntry { name: "backup", term: BACKUP_TERM, line: BACKUP_LINE },
        HelpEntry { name: "restore-backup", term: BACKUP_TERM, line: BACKUP_LINE },
    ],
};
