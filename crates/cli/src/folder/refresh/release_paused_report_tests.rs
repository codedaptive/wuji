// codechi:test zit
//! release_paused_report: a paused join refuses the release, nothing moved, next the release once it is resolved,
//! the folder one word of it (compared as a POSIX shell prints it: fill_next_words with shell_word_for for POSIX).

use std::path::Path;

use super::release_paused_report;
use crate::report::shell_word_for;
use verbs::report::{fill_next_words, ExitCode, Report};

#[test]
fn release_paused_report_names_the_pause_and_the_repeat() {
    let rows = [
        ("/w/task", "ccwuji folder release /w/task --actor <name> once that join is resolved"),
        ("/w/my task", "ccwuji folder release '/w/my task' --actor <name> once that join is resolved"),
    ];
    for (folder, next) in rows {
        let report = release_paused_report(Path::new(folder));
        let printed = fill_next_words(&report.next, |word| shell_word_for(word, false));
        assert_eq!(
            Report { next: printed, ..report },
            Report {
                verb: "folder".to_string(),
                exit: ExitCode::Refused,
                outcome: "refused".to_string(),
                lines: vec!["its join is paused on a conflict".to_string(), "nothing moved".to_string()],
                owner: Some(format!("the request in {folder}")),
                next: next.to_string(),
                fields: Vec::new(),
            },
            "{folder}"
        );
    }
}
