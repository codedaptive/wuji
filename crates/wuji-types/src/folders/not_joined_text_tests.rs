// codechi:test zut
use std::path::PathBuf;

use super::FolderError;

#[test]
fn not_joined_names_both_branches_and_the_next_step() {
    let err = FolderError::NotJoined {
        path: PathBuf::from("/wt/a"),
        branch: "refs/heads/req/folders/r1".to_string(),
        zone_branch: "refs/heads/zone/folders".to_string(),
    };
    assert_eq!(
        err.to_string(),
        "/wt/a was not removed: branch refs/heads/req/folders/r1 is not contained in refs/heads/zone/folders; \
         next step: ccwuji join"
    );
}
