// codechi:test zit
//! partner_of_report: each holder named in a line, in the owner and in partner_of, its next by presence, the moved
//! line first and "nothing else changed" last when a snapshot moved. Each holder's path is a fill-in word of the
//! next, so nexts are compared as a POSIX shell prints them (fill_next_words with shell_word_for for POSIX).

use std::path::PathBuf;

use super::partner_of_report;
use crate::report::shell_word_for;
use verbs::report::{fill_next_words, ExitCode, OutValue, Report};

#[test]
fn partner_of_report_names_each_holder_and_its_step() {
    let holders = [(PathBuf::from("/w/a"), true), (PathBuf::from("/w/b"), false)];
    let next = "ccwuji folder release /w/a --actor <name> or ccwuji folder remove /w/a --drop --actor <name>; \
                ccwuji folder remove /w/b --drop --actor <name>; then repeat this drop";
    let moved = "the snapshot ref moved as the work was saved first";
    let rows: [(Option<&str>, &[&str]); 2] = [
        (None, &["web/other is a partner of /w/a", "web/other is a partner of /w/b", "nothing changed"]),
        (
            Some(moved),
            &[moved, "web/other is a partner of /w/a", "web/other is a partner of /w/b", "nothing else changed"],
        ),
    ];
    for (moved, lines) in rows {
        let expected = Report {
            verb: "folder".to_string(),
            exit: ExitCode::Refused,
            outcome: "refused".to_string(),
            lines: lines.iter().map(ToString::to_string).collect(),
            owner: Some("the folders holding web/other as a partner: /w/a, /w/b".to_string()),
            next: next.to_string(),
            fields: vec![("partner_of".to_string(), OutValue::Texts(vec!["/w/a".to_string(), "/w/b".to_string()]))],
        };
        let report = partner_of_report("web", "other", &holders, moved);
        let next = fill_next_words(&report.next, |word| shell_word_for(word, false));
        assert_eq!(Report { next, ..report }, expected, "{moved:?}");
    }
}

#[test]
fn a_holder_path_that_needs_quoting_is_one_word_in_each_step() {
    let holders = [(PathBuf::from("/w/a b"), true), (PathBuf::from("/w/c d"), false)];
    let report = partner_of_report("web", "other", &holders, None);
    assert_eq!(
        fill_next_words(&report.next, |word| shell_word_for(word, false)),
        "ccwuji folder release '/w/a b' --actor <name> or ccwuji folder remove '/w/a b' --drop --actor <name>; \
         ccwuji folder remove '/w/c d' --drop --actor <name>; then repeat this drop"
    );
}
