// codechi:test zit
//! refresh_conflict_report: exit 3 naming the partner and each conflicting file, the folder unchanged, the
//! coordinators of both zones as owner, and the fields partner and files. The partner after --with is a fill-in
//! word: each next is compared as a POSIX shell prints it (fill_next_words with shell_word_for for POSIX); the prose
//! names it raw.

use std::path::{Path, PathBuf};

use super::refresh_conflict_report;
use crate::report::shell_word_for;
use verbs::report::{fill_next_words, ExitCode, OutValue, Report};

/// name, partner, files, lines, printed next.
type Row<'a> = (&'a str, &'a str, &'a [&'a str], &'a [&'a str], &'a str);

#[test]
fn refresh_conflict_report_cases() {
    let rows: Vec<Row> = vec![
        (
            "two files",
            "web",
            &["web/w.txt", "src/core/c.txt"],
            &[
                "the merge of zone core with partner web conflicts on these files:",
                "  web/w.txt",
                "  src/core/c.txt",
                "nothing changed: the zone folder /w/zone-core is as it was",
            ],
            "refresh the zone folder without --with web, or repeat once zones core and web agree on these files",
        ),
        (
            "one file",
            "web",
            &["Cargo.toml"],
            &[
                "the merge of zone core with partner web conflicts on these files:",
                "  Cargo.toml",
                "nothing changed: the zone folder /w/zone-core is as it was",
            ],
            "refresh the zone folder without --with web, or repeat once zones core and web agree on these files",
        ),
        (
            "spaced partner",
            "web b",
            &["Cargo.toml"],
            &[
                "the merge of zone core with partner web b conflicts on these files:",
                "  Cargo.toml",
                "nothing changed: the zone folder /w/zone-core is as it was",
            ],
            "refresh the zone folder without --with 'web b', or repeat once zones core and web b agree on these files",
        ),
    ];
    for (name, partner, files, lines, next) in rows {
        let paths: Vec<PathBuf> = files.iter().map(PathBuf::from).collect();
        let expected = Report {
            verb: "folder".to_string(),
            exit: ExitCode::Refused,
            outcome: "refused".to_string(),
            lines: lines.iter().map(ToString::to_string).collect(),
            owner: Some(format!("the coordinators of zones core and {partner}")),
            next: next.to_string(),
            fields: vec![
                ("partner".to_string(), OutValue::Text(partner.to_string())),
                ("files".to_string(), OutValue::Texts(files.iter().map(ToString::to_string).collect())),
            ],
        };
        let mut got = refresh_conflict_report("core", Path::new("/w/zone-core"), partner, &paths);
        got.next = fill_next_words(&got.next, |word| shell_word_for(word, false));
        assert_eq!(got, expected, "row {name}");
    }
}
