// codechi:test zut
//! ask_coordinator_next: the next step names the op whose recorded values cannot be read back.

use super::ask_coordinator_next;

#[test]
fn the_next_names_the_op_and_asks_the_zones_coordinator() {
    assert_eq!(
        ask_coordinator_next("op-3"),
        "leave the files as they are; ask the zone's coordinator if op op-3 must still be undone"
    );
}
