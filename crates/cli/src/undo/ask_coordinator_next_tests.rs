// codechi:test zut
//! ask_coordinator_next: the next step names the op whose recorded values cannot be read back.

use super::ask_coordinator_next;
use verbs::report::Holder;

#[test]
fn the_next_names_the_op_and_asks_the_holders_overseer() {
    for (holder, next) in [
        (Holder::Request, "leave the files as they are; ask the zone's coordinator if op op-3 must still be undone"),
        (
            Holder::Checkout,
            "leave the files as they are; ask whoever made this checkout if op op-3 must still be undone",
        ),
    ] {
        assert_eq!(ask_coordinator_next("op-3", holder), next, "{holder:?}");
    }
}
