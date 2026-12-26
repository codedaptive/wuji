// codechi:test zut

use super::default_config;
use crate::report::ExitCode;

#[test]
fn require_origin_branch_gives_the_value_or_refuses_naming_the_key() {
    let mut config = default_config();
    config.origin_branch = Some("main".to_string());
    assert_eq!(config.require_origin_branch("land"), Ok("main"));

    config.origin_branch = None;
    let report = config.require_origin_branch("land").unwrap_err();
    assert_eq!(report.verb, "land");
    assert_eq!(report.exit, ExitCode::Usage);
    assert_eq!(report.outcome, "bad-config");
    assert_eq!(report.lines[0], "origin_branch is not set in the Wuji config");
    assert_eq!(report.next, "ccwuji init --origin <branch> --replace");
}
