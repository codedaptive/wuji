// codechi:test zut

use super::key_not_set_report;
use crate::report::{ExitCode, Report};

#[test]
fn a_key_not_set_is_bad_config_with_its_init_flag_as_next() {
    assert_eq!(
        key_not_set_report("land", "origin_branch", "--origin", "branch"),
        Report {
            verb: "land".to_string(),
            exit: ExitCode::Usage,
            outcome: "bad-config".to_string(),
            lines: vec!["origin_branch is not set in the Wuji config".to_string(), "nothing ran".to_string()],
            owner: Some("whoever sets up Wuji in this repository".to_string()),
            next: "ccwuji init --origin <branch> --replace".to_string(),
            fields: Vec::new(),
        }
    );
}
