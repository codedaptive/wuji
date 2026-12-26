use super::{HelpEntry, HelpGroup};

pub const AGENT_GROUP: HelpGroup = HelpGroup {
    key: "agent",
    heading: "Folder verbs (run in your folder)",
    entries: &[
        HelpEntry {
            name: "status",
            term: "status",
            line: "where you are: your branch, its parent, what you changed, whether the parent moved, anything \
                   conflicted, and the next step",
        },
        HelpEntry { name: "save", term: "save \"<sentence>\"", line: "keep your work as a commit" },
        HelpEntry {
            name: "save-push",
            term: "save-push [\"<sentence>\"]",
            line: "push your branch to the checkpoint remote and check it is there; with a sentence, save first",
        },
        HelpEntry {
            name: "join",
            term: "join",
            line: "join your work into its parent branch; rebased if the parent moved",
        },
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
