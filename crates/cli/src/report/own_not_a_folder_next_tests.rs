// codechi:test zut
//! OWN_NOT_A_FOLDER_NEXT: the exact next a harness reads to ask the zone coordinator for a new request folder.

use super::OWN_NOT_A_FOLDER_NEXT;

#[test]
fn own_not_a_folder_next_asks_for_a_new_request_folder() {
    assert_eq!(OWN_NOT_A_FOLDER_NEXT, "ask the zone coordinator for a new request folder");
}
