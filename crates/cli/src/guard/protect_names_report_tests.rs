// codechi:test zut
use super::protect_names_report;

#[test]
fn protect_names_report_maps_git_failure_usage_and_ok() {
    enum Expected {
        GitFailure,
        Usage,
        None,
    }

    let error = wuji_types::GitError::refusal(vec![], "ref format check failed");
    let rows = [
        (Err(error), Expected::GitFailure),
        (
            Ok(Err("--protect \"bad name\" does not make a well-formed refs/heads/<name> ref name".to_string())),
            Expected::Usage,
        ),
        (Ok(Ok(())), Expected::None),
    ];

    for (checked, expected) in rows {
        let report = protect_names_report(checked, "guard", false);
        match expected {
            Expected::GitFailure => {
                let report = report.expect("git failure report");
                assert_eq!(report.exit, crate::report::ExitCode::Failure);
                assert_eq!(report.outcome, "failed");
                assert_eq!(
                    report.lines,
                    vec!["git could not check a --protect name: git: no exit code: ref format check failed"]
                );
            }
            Expected::Usage => {
                let report = report.expect("usage report");
                assert_eq!(report.exit, crate::report::ExitCode::Usage);
                assert_eq!(report.outcome, "usage");
                assert_eq!(report.lines[0], "--protect \"bad name\" does not make a well-formed refs/heads/<name> ref name");
                assert_eq!(report.verb, "guard");
            }
            Expected::None => assert_eq!(report, None),
        }
    }
}
