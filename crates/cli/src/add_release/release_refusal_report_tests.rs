// codechi:test zut

use super::{release_refusal_report, ReleaseOutcome};
use verbs::report::{ExitCode, Report};

#[test]
fn release_refusal_report_carries_the_outcome_lines_and_next() {
    let rows = [
        (ReleaseOutcome::NoReleasePolicy, ExitCode::Usage, "no-release-policy"),
        (ReleaseOutcome::Refused, ExitCode::Refused, "refused"),
        (ReleaseOutcome::RemoteUnreachable, ExitCode::Failure, "remote-unreachable"),
    ];
    for (outcome, exit, word) in rows {
        assert_eq!(
            release_refusal_report("releases", outcome, vec!["one".into(), "two".into()], "do it".into()),
            Report {
                verb: "releases".to_string(),
                exit,
                outcome: word.to_string(),
                lines: vec!["one".to_string(), "two".to_string()],
                owner: None,
                next: "do it".to_string(),
                fields: Vec::new(),
            },
            "{outcome:?}"
        );
    }
}
