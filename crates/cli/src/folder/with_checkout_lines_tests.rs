// codechi:test zut
use std::path::{Path, PathBuf};

use folders::FolderError;
use oplog::LockError;

use crate::folder::with_checkout_lines;
use crate::report::{ExitCode, OutValue, Report};

#[test]
fn with_checkout_lines_preserves_the_report_and_names_each_failed_checkout_first() {
    let report = Report {
        verb: "folder attempts".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec!["the attempts were refused".to_string()],
        owner: Some("cli".to_string()),
        next: "try again".to_string(),
        fields: vec![("request".to_string(), OutValue::Text("fix-1".to_string()))],
    };
    let rows = [
        ("no failed checkouts", vec![], vec!["the attempts were refused"]),
        (
            "bad folder lock name",
            vec![(1, FolderError::Lock(LockError::BadName("x/y".into())))],
            vec!["the attempt folder /work/tries/try-1 was made, but its checkout failed: the folder id \"x/y\" cannot name a lock file: folders makes every id within the rule, so this is a Wuji fault; nothing ran", "the attempts were refused"],
        ),
        (
            "two failed checkouts",
            vec![
                (1, FolderError::RemovedMeanwhile { folder: PathBuf::from("/work/tries/try-1") }),
                (2, FolderError::DiskProbe { path: PathBuf::from("/work"), reason: "probe failed".to_string() }),
            ],
            vec![
                "the attempt folder /work/tries/try-1 was made, but its checkout failed: /work/tries/try-1: the folder was removed before this run's checkout; nothing changed",
                "the attempt folder /work/tries/try-2 was made, but its checkout failed: cannot read free disk at /work: probe failed",
                "the attempts were refused",
            ],
        ),
    ];
    for (name, checkouts, lines) in rows {
        assert_eq!(
            with_checkout_lines(report.clone(), Path::new("/work/tries"), &checkouts),
            Report { lines: lines.into_iter().map(str::to_string).collect(), ..report.clone() },
            "row {name}"
        );
    }
}
