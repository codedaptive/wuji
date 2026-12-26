// codechi:test zut

use super::default_config;
use crate::report::ExitCode;

#[test]
fn require_remote_gives_the_value_or_refuses_naming_the_key() {
    let mut config = default_config();
    config.remote = Some("upstream".to_string());
    assert_eq!(config.require_remote("land"), Ok("upstream"));

    config.remote = None;
    let report = config.require_remote("land").unwrap_err();
    assert_eq!(report.verb, "land");
    assert_eq!(report.exit, ExitCode::Usage);
    assert_eq!(report.outcome, "bad-config");
    assert_eq!(report.lines[0], "remote is not set in the Wuji config");
    assert_eq!(report.next, "ccwuji init --remote <name> --replace");
}
