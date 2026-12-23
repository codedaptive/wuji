// codechi:test zut
use crate::{overlap_for, JoinError, OpenRequest};
use super::replay_commit_tests::commit;
use git_memory::GitMemory;
use wuji_types::Oid;

#[test]
fn failed_lookup_for_an_unselected_request_is_reported() {
    let git = GitMemory::new("repo");
    let missing = Oid::parse("1111111111111111111111111111111111111111").unwrap();
    let valid = commit(&git, &[], "selected", &[]);
    let requests = [OpenRequest { name: "other".into(), base: missing.clone(), tip: missing },
        OpenRequest { name: "selected".into(), base: valid.clone(), tip: valid }];
    assert!(matches!(overlap_for(&git, &requests, "selected"), Err(JoinError::Git(_))));
}
