// codechi:test zut
use std::path::PathBuf;

use crate::Oid;

use super::FolderError;

#[test]
fn removed_refs_left_names_the_folder_both_refs_and_where_the_moved_one_is() {
    let err = FolderError::RemovedRefsLeft {
        path: PathBuf::from("/wt/a"),
        branch: "refs/heads/req/folders/r1".to_string(),
        moved: "refs/wuji/snap/folders/r1".to_string(),
        at: Some(Oid::parse("2222222222222222222222222222222222222222").unwrap()),
    };
    assert_eq!(
        err.to_string(),
        "/wt/a was removed, but ref refs/wuji/snap/folders/r1 moved (now at \
         2222222222222222222222222222222222222222) before branch refs/heads/req/folders/r1 and its snapshot ref \
         were deleted; both are left as they are; the work they hold is in the zone; next step: none needed now; \
         the harness's ref sweep deletes both once nothing holds the branch"
    );
}

#[test]
fn removed_refs_left_with_no_commit_says_so() {
    let err = FolderError::RemovedRefsLeft {
        path: PathBuf::from("/wt/a"),
        branch: "refs/heads/req/folders/r1".to_string(),
        moved: "refs/heads/req/folders/r1".to_string(),
        at: None,
    };
    assert_eq!(
        err.to_string(),
        "/wt/a was removed, but ref refs/heads/req/folders/r1 moved (now at no commit) before branch \
         refs/heads/req/folders/r1 and its snapshot ref were deleted; both are left as they are; the work they \
         hold is in the zone; next step: none needed now; the harness's ref sweep deletes both once nothing holds \
         the branch"
    );
}
