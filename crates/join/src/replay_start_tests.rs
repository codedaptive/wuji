// codechi:test rit
//! replay_start: the base only when it is in the request and descends from the fork; the fork otherwise.

use crate::replay_start::replay_start;
use gitio::Oid;

const FORK: &str = "3333333333333333333333333333333333333333";
const BASE: &str = "4444444444444444444444444444444444444444";

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

#[test]
fn replay_start_takes_the_later_of_base_and_fork() {
    let rows: [(&str, Option<&str>, bool, bool, &str); 4] = [
        ("base later", Some(BASE), true, true, "4444444444444444444444444444444444444444"),
        ("merge base later", Some(BASE), true, false, "3333333333333333333333333333333333333333"),
        ("base not in the request", Some(BASE), false, true, "3333333333333333333333333333333333333333"),
        ("no base", None, false, false, "3333333333333333333333333333333333333333"),
    ];
    for (name, base, base_in_request, fork_below_base, expected) in rows {
        let base = base.map(oid);
        assert_eq!(
            replay_start(&oid(FORK), base.as_ref(), base_in_request, fork_below_base),
            oid(expected),
            "{name}"
        );
    }
}
