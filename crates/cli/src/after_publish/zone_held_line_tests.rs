// codechi:test rit
//! zone_held_line: the zone, its join lock and the holder's pid, host and since.

use wuji_types::LockRecord;

use super::zone_held_line;

#[test]
fn names_the_zone_its_join_lock_and_the_holder() {
    let holder = LockRecord { start: None, pid: 4242, host: "build-7".to_string(), key: "join-op".to_string(), since: 1700000000 };
    assert_eq!(
        zone_held_line("land", &holder),
        "zone land not moved: join-land is held by pid 4242 on build-7 since 1700000000 (unix seconds)"
    );
}
