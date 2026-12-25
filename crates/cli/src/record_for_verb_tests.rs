// codechi:test zut

use std::path::PathBuf;

use verbs::context::FolderContext;
use verbs::report::{ExitCode, Report};
use wuji_types::{CheckoutRecord, ListedRecord, Oid};

use crate::record_for_verb;

#[test]
fn a_checkout_is_refused_by_its_kind_under_the_verb_that_asked() {
    let folder = FolderContext {
        toplevel: PathBuf::from("/w/topic"),
        git_dir: PathBuf::from("/r/.git/worktrees/topic"),
        common: PathBuf::from("/r/.git"),
        record: ListedRecord::Checkout(CheckoutRecord {
            branch: "refs/heads/topic".to_string(),
            parent: "refs/heads/main".to_string(),
            base: Oid::parse(&"a".repeat(40)).expect("a valid oid"),
            paths: vec!["src".to_string()],
            actor: "agent-a".to_string(),
        }),
    };
    for verb in ["save", "commit-files", "folder"] {
        assert_eq!(
            record_for_verb(verb, &folder),
            Err(Report {
                verb: verb.to_string(),
                exit: ExitCode::Refused,
                outcome: "refused".to_string(),
                lines: vec!["/w/topic is a Wuji checkout, which has no zone, request or attempt".to_string()],
                owner: None,
                next: "widen, narrow or remove it, or run its own verbs".to_string(),
                fields: Vec::new(),
            }),
            "{verb}"
        );
    }
}
