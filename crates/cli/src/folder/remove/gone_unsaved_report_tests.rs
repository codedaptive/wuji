// codechi:test zit
//! gone_unsaved_report: the gone folder named, nothing changed, the request as owner, its --drop as next, the path one
//! word of it (compared as a POSIX shell prints it: fill_next_words with shell_word_for for POSIX).

use std::path::Path;

use super::gone_unsaved_report;
use crate::report::shell_word_for;
use verbs::report::{fill_next_words, ExitCode, Report};

#[test]
fn gone_unsaved_report_names_the_folder_the_request_and_the_drop() {
    let rows = [
        ("/w/core-task", "ccwuji folder remove /w/core-task --drop --actor <name>"),
        ("/w/core task", "ccwuji folder remove '/w/core task' --drop --actor <name>"),
    ];
    for (path, next) in rows {
        let expected = Report {
            verb: "folder".to_string(),
            exit: ExitCode::Refused,
            outcome: "refused".to_string(),
            lines: vec![
                format!("{path} is gone, and its last snapshot holds work its branch lacks"),
                "nothing changed".to_string(),
            ],
            owner: Some("core/task".to_string()),
            next: next.to_string(),
            fields: Vec::new(),
        };
        let report = gone_unsaved_report(Path::new(path), "core/task".to_string());
        let printed = fill_next_words(&report.next, |word| shell_word_for(word, false));
        assert_eq!(Report { next: printed, ..report }, expected, "{path}");
    }
}
