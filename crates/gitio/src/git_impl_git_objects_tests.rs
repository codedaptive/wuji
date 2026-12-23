// codechi:test zut
use crate::Git;
use std::path::PathBuf;
use wuji_api::GitObjects;

fn no_git() -> Git {
    Git::new(PathBuf::from("/nonexistent/disk-usage/repo"))
}

#[test]
fn disk_usage_only_of_no_refs_is_zero_without_running_git() {
    assert_eq!(no_git().disk_usage_only(&[]), Ok(0));
}
