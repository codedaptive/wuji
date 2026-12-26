// codechi:test rit
//! widen_narrow_report: widen and narrow, each changed and not, with their outcome, lines, next and fields; the
//! folder is one word of widen's next (compared as a POSIX shell prints it: fill_next_words with shell_word_for for
//! POSIX).

use std::path::Path;

use wuji_types::ConeSet;

use super::widen_narrow_report;
use crate::report::shell_word_for;
use verbs::report::{fill_next_words, ExitCode, OutValue, Report};

/// sub, folder, changed, outcome, lines, next.
type Row<'a> = (&'a str, &'a str, bool, &'a str, Vec<&'a str>, &'a str);

#[test]
fn widen_narrow_report_cases() {
    let widen_next = "ccwuji folder narrow /w/f --actor <name> sets the cone back after the run";
    let rows: Vec<Row> = vec![
        ("widen", "/w/f", true, "widened", vec!["widened the cone of /w/f to: docs, src"], widen_next),
        (
            "widen",
            "/w/f",
            false,
            "already-widened",
            vec!["the cone of /w/f already holds those paths", "nothing changed"],
            widen_next,
        ),
        ("narrow", "/w/f", true, "narrowed", vec!["narrowed the cone of /w/f to: docs, src"], "nothing to do"),
        (
            "narrow",
            "/w/f",
            false,
            "already-narrowed",
            vec!["the cone of /w/f is already what its record asks", "nothing changed"],
            "nothing to do",
        ),
        (
            "widen",
            "/w/f g",
            true,
            "widened",
            vec!["widened the cone of /w/f g to: docs, src"],
            "ccwuji folder narrow '/w/f g' --actor <name> sets the cone back after the run",
        ),
    ];
    let paths = vec!["docs".to_string(), "src".to_string()];
    for (sub, folder, changed, outcome, lines, next) in rows {
        let report = widen_narrow_report(sub, Path::new(folder), &ConeSet { paths: paths.clone(), changed });
        let report = Report { next: fill_next_words(&report.next, |word| shell_word_for(word, false)), ..report };
        let expected = Report {
            verb: "folder".to_string(),
            exit: ExitCode::Done,
            outcome: outcome.to_string(),
            lines: lines.iter().map(ToString::to_string).collect(),
            owner: None,
            next: next.to_string(),
            fields: vec![
                ("folder".to_string(), OutValue::Text(folder.to_string())),
                ("paths".to_string(), OutValue::Texts(paths.clone())),
                ("changed".to_string(), OutValue::Bool(changed)),
            ],
        };
        assert_eq!(report, expected, "{sub} {folder} {changed}");
    }
}
