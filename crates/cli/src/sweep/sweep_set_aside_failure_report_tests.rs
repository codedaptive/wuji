// codechi:test zut
use wuji_types::{FolderError, GitError, SweepBuildOutcome, SweptRefs};

use super::sweep_set_aside_failure_report;
use verbs::report::{ExitCode, OutValue, Report};

#[test]
fn sweep_set_aside_failure_report_cases() {
    let error = FolderError::Git(GitError { args: vec!["rev-parse".to_string()], code: Some(128), stderr: "fatal".into() });
    let swept = SweptRefs {
        deleted: vec!["refs/t3/old".into()],
        gone: vec![],
        unreachable: vec![],
        held: vec![],
    };
    let build = SweepBuildOutcome { removed: vec!["/w/target".into()], freed_bytes: 2048, unreadable: Vec::new() };
    for (case, build, lines, removed, freed) in [
        (
            "with build",
            Some(&build),
            vec![
                "deleted refs/t3/old".into(),
                "removed build dir /w/target".into(),
                "freed 2048 bytes of build dirs".into(),
                "ccwuji sweep: a git run failed".into(),
            ],
            vec!["/w/target".into()],
            OutValue::Number(2048),
        ),
        (
            "without build",
            None,
            vec![
                "deleted refs/t3/old".into(),
                "build dirs not swept: no --idle-days".into(),
                "ccwuji sweep: a git run failed".into(),
            ],
            vec![],
            OutValue::Null,
        ),
    ] {
        let expected = Report {
            verb: "sweep".into(),
            exit: ExitCode::Failure,
            outcome: "failed".into(),
            lines,
            owner: None,
            next: "repeat the same command".into(),
            fields: vec![
                ("deleted".into(), OutValue::Texts(vec!["refs/t3/old".into()])),
                ("gone".into(), OutValue::Texts(vec![])),
                ("unreachable".into(), OutValue::List(vec![])),
                ("held".into(), OutValue::List(vec![])),
                ("removed".into(), OutValue::Texts(removed)),
                ("freed_bytes".into(), freed),
                ("unreadable".into(), OutValue::List(vec![])),
                ("set_aside".into(), OutValue::Texts(vec![])),
                ("set_aside_left".into(), OutValue::List(vec![])),
            ],
        };
        assert_eq!(sweep_set_aside_failure_report(&swept, build, &error), expected, "{case}");
    }
}
