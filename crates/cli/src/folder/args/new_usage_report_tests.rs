// codechi:test zut
use verbs::report::{ExitCode, Report};

use super::new_usage_report;

#[test]
fn a_folder_new_usage_refusal_prints_only_its_own_form() {
    assert_eq!(
        new_usage_report("a..b is not a valid branch name".to_string()),
        Report {
            verb: "folder".to_string(),
            exit: ExitCode::Usage,
            outcome: "usage".to_string(),
            lines: vec!["a..b is not a valid branch name".to_string()],
            owner: None,
            next: "ccwuji folder new <path> --parent <branch> --branch <branch> --paths <path>... --actor <name> \
                   [--key <operation key>] [--json]"
                .to_string(),
            fields: Vec::new(),
        }
    );
}
