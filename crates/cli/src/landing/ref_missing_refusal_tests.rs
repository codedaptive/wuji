// codechi:test zit
//! ref_missing_refusal: exit 3 "refused" naming the missing ref, with the repository's branches as owner and creating
//! the ref as the next step.

use super::ref_missing_refusal;
use verbs::report::{ExitCode, Report};

#[test]
fn a_missing_ref_is_refused_naming_it() {
    assert_eq!(
        ref_missing_refusal("land", "refs/heads/integration"),
        Report {
            verb: "land".to_string(),
            exit: ExitCode::Refused,
            outcome: "refused".to_string(),
            lines: vec!["refs/heads/integration does not exist; nothing was written and no ref moved".to_string()],
            owner: Some("the repository's branches".to_string()),
            next: "create refs/heads/integration, then repeat the same command".to_string(),
            fields: Vec::new(),
        }
    );
}
