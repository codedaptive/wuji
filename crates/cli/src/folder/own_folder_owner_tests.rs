// codechi:test zut
//! OWN_FOLDER_OWNER: the exact owner join, keep, resolve and restore report for a move their own folder stops.

use super::OWN_FOLDER_OWNER;

#[test]
fn own_folder_owner_is_this_requests_folder() {
    assert_eq!(OWN_FOLDER_OWNER, "this request's folder");
}
