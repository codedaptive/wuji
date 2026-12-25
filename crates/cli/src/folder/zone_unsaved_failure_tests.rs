// codechi:test zut
use std::path::PathBuf;

use wuji_types::StatusPaths;

use super::zone_unsaved_failure;
use crate::report::{ExitCode, Report};

#[test]
fn zone_unsaved_failure_reports_sorted_unique_unsaved_paths() {
    let rows = [
        ("empty", vec![], vec![], vec![], None),
        ("untracked", vec![], vec![], vec!["src/a"], Some(vec![
            "Wuji cannot snapshot a zone folder's unsaved work, so nothing was removed", "src/a",
        ])),
        ("changed", vec!["src/b"], vec![], vec![], Some(vec![
            "Wuji cannot snapshot a zone folder's unsaved work, so nothing was removed", "src/b",
        ])),
        ("conflicted", vec![], vec!["src/c"], vec![], Some(vec![
            "Wuji cannot snapshot a zone folder's unsaved work, so nothing was removed", "src/c",
        ])),
        ("sorted and unique", vec!["src/b", "src/a"], vec!["src/b"], vec!["src/a"], Some(vec![
            "Wuji cannot snapshot a zone folder's unsaved work, so nothing was removed", "src/a", "src/b",
        ])),
    ];
    let mut failures = Vec::new();
    for (name, changed, conflicted, untracked, lines) in rows {
        let result = std::panic::catch_unwind(|| {
            let status = StatusPaths {
                changed: changed.into_iter().map(PathBuf::from).collect(),
                conflicted: conflicted.into_iter().map(PathBuf::from).collect(),
                untracked: untracked.into_iter().map(PathBuf::from).collect(),
            };
            let expected = lines.map(|lines| Report {
                verb: "folder".into(),
                exit: ExitCode::Failure,
                outcome: "failed".into(),
                lines: lines.into_iter().map(String::from).collect(),
                owner: None,
                next: "move its unsaved work out of the folder, then repeat".into(),
                fields: vec![],
            });
            assert_eq!(zone_unsaved_failure(&status), expected, "{name}");
        });
        if result.is_err() { failures.push(name); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
