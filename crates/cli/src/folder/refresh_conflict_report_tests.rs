//! refresh_conflict_report: exit 3 naming the partner and each conflicting file, the folder unchanged, the
//! coordinators of both zones as owner, and the fields partner and files.

use std::path::{Path, PathBuf};

use super::refresh_conflict_report;
use crate::report::{ExitCode, OutValue, Report};

#[test]
fn refresh_conflict_report_cases() {
    let rows: Vec<(&str, &[&str], &[&str])> = vec![
        (
            "two files",
            &["web/w.txt", "src/core/c.txt"],
            &[
                "the merge of zone core with partner web conflicts on these files:",
                "  web/w.txt",
                "  src/core/c.txt",
                "nothing changed: the zone folder /w/zone-core is as it was",
            ],
        ),
        (
            "one file",
            &["Cargo.toml"],
            &[
                "the merge of zone core with partner web conflicts on these files:",
                "  Cargo.toml",
                "nothing changed: the zone folder /w/zone-core is as it was",
            ],
        ),
    ];
    for (name, files, lines) in rows {
        let paths: Vec<PathBuf> = files.iter().map(PathBuf::from).collect();
        let expected = Report {
            verb: "folder".to_string(),
            exit: ExitCode::Refused,
            outcome: "refused".to_string(),
            lines: lines.iter().map(ToString::to_string).collect(),
            owner: Some("the coordinators of zones core and web".to_string()),
            next: "refresh the zone folder without --with web, or repeat once zones core and web agree on these files"
                .to_string(),
            fields: vec![
                ("partner".to_string(), OutValue::Text("web".to_string())),
                ("files".to_string(), OutValue::Texts(files.iter().map(ToString::to_string).collect())),
            ],
        };
        assert_eq!(refresh_conflict_report("core", Path::new("/w/zone-core"), "web", &paths), expected, "row {name}");
    }
}
