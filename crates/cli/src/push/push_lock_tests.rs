// codechi:test zut
use wuji_types::LockName;

use super::push_lock;

#[test]
fn push_locks_the_branch_key() {
    for (branch, key) in [("main", "main"), ("work-2_a.b", "work-2_a.b"), ("topic/a", "topic_a")] {
        assert_eq!(push_lock(branch), Ok(LockName::Join(key.into())), "{branch}");
    }
}
