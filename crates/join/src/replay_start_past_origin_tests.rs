// codechi:test zut
use crate::replay_start_past_origin::replay_start_past_origin;
use gitio::Oid;

#[test]
fn replay_start_past_origin_advances_only_to_a_later_fork() {
    let start = Oid::parse("3333333333333333333333333333333333333333").unwrap();
    let fork = Oid::parse("4444444444444444444444444444444444444444").unwrap();
    let rows = [
        ("origin fork later", Some(&fork), true, "4444444444444444444444444444444444444444"),
        ("origin fork earlier or off line", Some(&fork), false, "3333333333333333333333333333333333333333"),
        ("no origin", None, false, "3333333333333333333333333333333333333333"),
    ];
    for (name, origin_fork, below, expected) in rows {
        assert_eq!(replay_start_past_origin(&start, origin_fork, below), Oid::parse(expected).unwrap(), "{name}");
    }
}
