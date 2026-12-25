// codechi:test zit
//! refresh_not_a_folder: exit 3 not-a-folder, nothing changed, owned by whoever put the path there, next ccwuji
//! folder zone with the path one word of it (compared as a POSIX shell prints it: fill_next_words with shell_word_for
//! for POSIX); the line and the owner show the path raw.

use std::path::Path;

use super::refresh_not_a_folder;
use crate::report::shell_word_for;
use verbs::report::{fill_next_words, ExitCode, Report};

#[test]
fn refresh_not_a_folder_names_the_path_and_the_zone_folder_next() {
    let rows = [
        (
            "/w/plain",
            "/w/plain is not a Wuji folder: the worktree has no Wuji record",
            "whoever put /w/plain there",
            "ccwuji folder zone <zone> /w/plain --actor <name> makes a zone folder there",
        ),
        (
            "/w/my plain",
            "/w/my plain is not a Wuji folder: the worktree has no Wuji record",
            "whoever put /w/my plain there",
            "ccwuji folder zone <zone> '/w/my plain' --actor <name> makes a zone folder there",
        ),
    ];
    for (path, line, owner, next) in rows {
        let report = refresh_not_a_folder(Path::new(path), "the worktree has no Wuji record");
        let printed = fill_next_words(&report.next, |word| shell_word_for(word, false));
        assert_eq!(
            Report { next: printed, ..report },
            Report {
                verb: "folder".to_string(),
                exit: ExitCode::Refused,
                outcome: "not-a-folder".to_string(),
                lines: vec![line.to_string(), "nothing changed".to_string()],
                owner: Some(owner.to_string()),
                next: next.to_string(),
                fields: Vec::new(),
            },
            "{path}"
        );
    }
}
