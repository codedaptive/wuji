// codechi:test zit
use super::{decide_order, ZoneOrder};

#[test]
fn decide_order_keeps_the_prefix_and_replays_only_when_needed() {
    let rows: &[(&str, &[bool], usize, &[usize], Option<usize>)] = &[
        ("held last", &[true, true, false], 2, &[], Some(1)),
        ("held middle", &[true, false, true, false], 1, &[2, 1, 3], Some(2)),
        ("held first", &[false, true], 0, &[1, 0], Some(1)),
        ("empty", &[], 0, &[], None),
        ("none taken", &[false, false], 0, &[], None),
        ("all taken", &[true, true], 2, &[], Some(1)),
        ("repeat after reorder", &[true, true, false, false], 2, &[], Some(1)),
    ];
    for (name, taken, kept, replay, last_taken) in rows {
        assert_eq!(decide_order(taken), ZoneOrder { kept: *kept, replay: replay.to_vec(), last_taken: *last_taken }, "{name}");
    }
}
