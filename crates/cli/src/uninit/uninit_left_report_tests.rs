// codechi:test zut
use super::uninit_left_report;
use verbs::report::{ExitCode, Report};

#[test]
fn uninit_left_report_cases() {
    for (before, paths, lines) in [
        (vec![], vec!["locks/file".into()], vec!["locks/file is left in Wuji's state".into()]),
        (
            vec!["steps".into()], vec!["a".into(), "locks/b".into()],
            vec!["steps".into(), "a is left in Wuji's state".into(), "locks/b is left in Wuji's state".into()],
        ),
    ] {
        assert_eq!(uninit_left_report(before, &paths), Report {
            verb: "uninit".into(), exit: ExitCode::Failure, outcome: "failed".into(), lines,
            owner: None, next: "repeat the same command".into(), fields: vec![],
        }, "left: {paths:?}");
    }
}
