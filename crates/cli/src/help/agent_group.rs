use super::{HelpEntry, HelpGroup};

pub const AGENT_GROUP: HelpGroup = HelpGroup {
    key: "agent",
    heading: "Agent verbs (run in your request folder)",
    entries: &[
        HelpEntry {
            name: "status",
            term: "status",
            line: "where you are, what you changed, whether your zone moved, anything conflicted, and the next step",
        },
        HelpEntry { name: "save", term: "save \"<sentence>\"", line: "keep your work as a commit" },
        HelpEntry {
            name: "save-push",
            term: "save-push [\"<sentence>\"]",
            line: "push your request's branch to the checkpoint remote and check it is there; with a sentence, save first",
        },
        HelpEntry { name: "join", term: "join", line: "join your request to its zone; rebased if the zone moved" },
        HelpEntry {
            name: "resolve",
            term: "resolve",
            line: "write the conflicted files into your folder with markers; run again when fixed",
        },
        HelpEntry { name: "need", term: "need <path>...", line: "add paths to your folder" },
        HelpEntry { name: "undo", term: "undo", line: "take back your own last step" },
        HelpEntry {
            name: "absorb",
            term: "absorb",
            line: "fold your unsaved fixes into your saved commits that last touched those lines",
        },
    ],
};
