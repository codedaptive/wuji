use super::{HelpEntry, HelpGroup};

pub const FOLDER_GROUP: HelpGroup = HelpGroup {
    key: "folder",
    heading: "Folder and upkeep verbs (for the harness)",
    entries: &[
        HelpEntry { name: "init", term: "init", line: "write this repository's Wuji config" },
        HelpEntry {
            name: "zone",
            term: "zone set <zone>=<path>[,<path>...]",
            line: "set one zone's paths, and the root files with --root-file, keeping the rest of the config",
        },
        HelpEntry {
            name: "folder",
            term: "folder zone|restart|request|remove|attempts|keep|drop|refresh|release|widen|narrow",
            line: "make, refresh and remove zone, request and attempt folders; release a request from its partners; \
                   widen a folder for one run, then narrow it",
        },
        HelpEntry {
            name: "push",
            term: "push <branch> [--remote <name>]",
            line: "push a branch forward to a remote under a lease and check it is there",
        },
        HelpEntry { name: "snapshot", term: "snapshot", line: "save the folder's state to its hidden ref" },
        HelpEntry {
            name: "overlap",
            term: "overlap <zone>",
            line: "which open requests in a zone change the same files",
        },
        HelpEntry { name: "disk", term: "disk", line: "disk use per folder, the store, and what a sweep frees" },
        HelpEntry {
            name: "sweep",
            term: "sweep",
            line: "clear refs a sweep may drop, and idle build output with --idle-days",
        },
        HelpEntry { name: "log", term: "log", line: "the operation log" },
        HelpEntry { name: "restore", term: "restore <op id> <ref>...", line: "restore refs from the operation log" },
        HelpEntry {
            name: "stats",
            term: "stats",
            line: "how often requests needed paths outside their own, and the tokens saved",
        },
    ],
};
