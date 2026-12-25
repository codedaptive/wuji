// codechi:test zut

use std::path::PathBuf;

use super::checked_out_report;
use verbs::report::{ExitCode, OutValue, Report};

#[test]
fn checked_out_report_cases() {
    for (name, paths, lines, owner, next) in [
        (
            "one path",
            vec!["/work/main"],
            vec![
                "main is checked out at /work/main, so moving it would leave that checkout's files behind the branch",
                "nothing was pushed or moved",
            ],
            "whoever works in /work/main",
            "git -C /work/main switch --detach, then repeat the same command",
        ),
        (
            "two paths",
            vec!["/work/main", "/work/other"],
            vec![
                "main is checked out at /work/main, so moving it would leave that checkout's files behind the branch",
                "main is checked out at /work/other, so moving it would leave that checkout's files behind the branch",
                "nothing was pushed or moved",
            ],
            "whoever works in /work/main and /work/other",
            "in each checkout named: git -C /work/main switch --detach, git -C /work/other switch --detach, then \
             repeat the same command",
        ),
        (
            "a path with a space is a marked word in next alone",
            vec!["/work/my main"],
            vec![
                "main is checked out at /work/my main, so moving it would leave that checkout's files behind the branch",
                "nothing was pushed or moved",
            ],
            "whoever works in /work/my main",
            "git -C \u{fdd0}/work/my main\u{fdd1} switch --detach, then repeat the same command",
        ),
    ] {
        let given: Vec<PathBuf> = paths.iter().map(PathBuf::from).collect();
        let expected = Report {
            verb: "promote".to_string(),
            exit: ExitCode::Refused,
            outcome: "checked-out".to_string(),
            lines: lines.into_iter().map(String::from).collect(),
            owner: Some(owner.to_string()),
            next: next.to_string(),
            fields: vec![
                ("branch".to_string(), OutValue::Text("main".to_string())),
                ("checked_out".to_string(), OutValue::Texts(paths.into_iter().map(String::from).collect())),
            ],
        };
        assert_eq!(checked_out_report("promote", "main", &given), expected, "{name}");
    }
}
