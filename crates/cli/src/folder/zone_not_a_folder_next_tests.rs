// codechi:test zut
//! ZONE_NOT_A_FOLDER_NEXT: the exact next a harness reads to ask the zone coordinator to make the zone folder again.

use super::ZONE_NOT_A_FOLDER_NEXT;

#[test]
fn zone_not_a_folder_next_asks_to_make_the_zone_folder_again() {
    assert_eq!(ZONE_NOT_A_FOLDER_NEXT, "ask the zone coordinator to make the zone folder again");
}
