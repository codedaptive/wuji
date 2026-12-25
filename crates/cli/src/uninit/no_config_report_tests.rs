// codechi:test zit
use super::no_config_report;
use verbs::report::{ExitCode, Report};

#[test]
fn no_config_report_cases() {
    for (left, exit, outcome, line, next) in [
        (false, ExitCode::Done, "nothing", "nothing of Wuji's is in this repository", "nothing to do"),
        (true, ExitCode::Refused, "no-config", "Wuji's config is gone, so uninit cannot tell landed work from work found nowhere else", "ccwuji init with the repository's values, then ccwuji uninit again"),
    ] {
        assert_eq!(no_config_report(left), Report {
            verb: "uninit".into(), exit, outcome: outcome.into(), lines: vec![line.into()],
            owner: None, next: next.into(), fields: vec![],
        }, "anything left: {left}");
    }
}
