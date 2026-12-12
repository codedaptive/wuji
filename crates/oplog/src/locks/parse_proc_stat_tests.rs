// codechi:test zut
//! Linux process records, exercised on every platform.

use super::{parse_proc_stat, PidState};

#[test]
fn state_and_start_follow_the_final_parenthesis() {
    let stat = b"42 (one) Z (two \xff) S 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 4294967297 23 24\n";
    assert_eq!(parse_proc_stat(stat, 42), Some(PidState::Alive(Some(4294967297))));
    assert_eq!(parse_proc_stat(stat, 4), None);
    assert_eq!(parse_proc_stat(b"42 (exit) Z 4 5", 42), Some(PidState::Zombie));
}

#[test]
fn malformed_or_missing_facts_are_inconclusive() {
    for stat in [
        "", "42 (broken Z", "42 (no start) R 4", "42 (x) R 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 bad",
        "42 (x) ? 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22",
    ] {
        assert_eq!(parse_proc_stat(stat.as_bytes(), 42), None, "{stat:?}");
    }
}
