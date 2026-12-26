use super::{HelpEntry, HelpGroup};

pub const LANDING_GROUP: HelpGroup = HelpGroup {
    key: "landing",
    heading: "Zone and landing verbs (they leave once every caller has cut over; SPEC-separation)",
    entries: &[
        HelpEntry {
            name: "zone",
            term: "zone set <zone>=<path>[,<path>...]",
            line: "set one zone's paths, and the root files with --root-file, keeping the rest of the config",
        },
        HelpEntry {
            name: "folder",
            term: "folder zone|restart|request|attempts|keep|drop|refresh|release",
            line: "make and refresh zone, request and attempt folders; keep or drop attempts; release a request from \
                   its partners",
        },
        HelpEntry {
            name: "overlap",
            term: "overlap <zone>",
            line: "which open requests in a zone change the same files",
        },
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
            name: "bisect",
            term: "bisect <last pass> <failed> --timeout <s> -- <command>...",
            line: "find the first landing where the given command fails",
        },
    ],
};
