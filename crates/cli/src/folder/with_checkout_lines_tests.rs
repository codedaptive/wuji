// codechi:test zut
use std::path::{Path, PathBuf};

use folders::FolderError;
use wuji_types::LockError;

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
    let probe = FolderError::DiskProbe { path: PathBuf::from("/work"), reason: "probe failed".into() };
    let bad_name = FolderError::Lock(LockError::BadName("x/y".into()));
    let fault = "the attempt folder /work/tries/try-1 was made, but its checkout failed: the folder id \"x/y\" cannot name a lock file: folders makes every id within the rule, so this is a Wuji fault";
    let rows = [
        (
            "bad refusal after checkout",
            Some(&bad_name),
            vec![(1, FolderError::RemovedMeanwhile { folder: PathBuf::from("/work/tries/try-1") })],
            1,
            vec![
                "the attempt folder /work/tries/try-1 was made, but its checkout failed: /work/tries/try-1: the folder was removed before this run's checkout; nothing changed",
                "the attempts were refused",
            ],
            ExitCode::Failure, "failed", None, "report this line",
        ),
        (
            "no failed checkouts", Some(&probe), vec![], 0, vec!["the attempts were refused"],
            ExitCode::Refused, "refused", Some("cli"), "try again",
        ),
        (
            "bad name, nothing made", Some(&bad_name), vec![], 0, vec!["the attempts were refused"],
            ExitCode::Refused, "refused", Some("cli"), "try again",
        ),
        (
            "bad name after clean made folders", Some(&bad_name), vec![], 2, vec!["the attempts were refused"],
            ExitCode::Failure, "failed", None, "report this line",
        ),
        (
            "other refusal after clean made folders", Some(&probe), vec![], 2, vec!["the attempts were refused"],
            ExitCode::Refused, "refused", Some("cli"), "try again",
        ),
        (
            "bad folder lock name", Some(&probe),
            vec![(1, FolderError::Lock(LockError::BadName("x/y".into())))], 1,
            vec![fault, "the attempts were refused"],
            ExitCode::Failure, "failed", None, "report this line",
        ),
        (
            "no refusal, bad name checkout", None,
            vec![(1, FolderError::Lock(LockError::BadName("x/y".into())))], 3,
            vec![fault, "the attempts were refused"],
            ExitCode::Failure, "failed", None, "report this line",
        ),
        (
            "two failed checkouts",
            Some(&probe),
            vec![
                (1, FolderError::RemovedMeanwhile { folder: PathBuf::from("/work/tries/try-1") }),
                (2, FolderError::DiskProbe { path: PathBuf::from("/work"), reason: "probe failed".to_string() }),
            ],
            2,
            vec![
                "the attempt folder /work/tries/try-1 was made, but its checkout failed: /work/tries/try-1: the folder was removed before this run's checkout; nothing changed",
                "the attempt folder /work/tries/try-2 was made, but its checkout failed: cannot read free disk at /work: probe failed",
                "the attempts were refused",
            ],
            ExitCode::Refused, "refused", Some("cli"), "try again",
        ),
    ];
    for (name, refusal, checkouts, made, lines, exit, outcome, owner, next) in rows {
        assert_eq!(
            with_checkout_lines(report.clone(), Path::new("/work/tries"), refusal, &checkouts, made),
            Report {
                lines: lines.into_iter().map(str::to_string).collect(),
                exit,
                outcome: outcome.to_string(),
                owner: owner.map(str::to_string),
                next: next.to_string(),
                ..report.clone()
            },
            "row {name}"
        );
    }
}
