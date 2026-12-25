// codechi:test zit
use super::{paths, support::*};
use wuji_types::{Receipts, ReplayResult};

macro_rules! mapped_cases {
    ($( $name:ident: ($by_id:expr, $twice:expr) ),+ $(,)?) => {$ (
        #[test]
        fn $name() {
            let f = Fixture::new();
            let base = f.commit(&[(RECEIPT, b"base\n")], None, "base\n");
            let onto = f.commit(&[(RECEIPT, b"onto\n")], Some(&base), "onto\n");
            let first = f.commit(&[(RECEIPT, b"first\n"), ("one", b"one\n")], Some(&base), "first\n");
            let second = f.commit(&[(RECEIPT, b"second\n"), ("one", b"one\n"), ("two", b"two\n")], Some(&first), "second\n");
            let tip = if $twice { &second } else { &first };
            f.update(FIRST_REF, tip);
            let result = if $by_id {
                join::replay_mapped_by_id_settling(&f.git, &base, tip, &onto, &Receipts(&receipt)).unwrap()
            } else {
                join::replay_mapped_settling(&f.git, &base, FIRST_REF, &onto, &Receipts(&receipt)).unwrap()
            };
            assert_eq!(result.settled, paths(&[RECEIPT]));
            let ReplayResult::Clean(replayed) = result.answer.result else { panic!("expected clean replay") };
            let sources: Vec<_> = result.answer.mapped.iter().map(|entry| entry.source.clone()).collect();
            assert_eq!(sources, if $twice { vec![first, second] } else { vec![first] });
            assert_eq!(result.answer.mapped.last().unwrap().replayed, replayed);
            assert_eq!(f.contents(&replayed, RECEIPT), b"onto\n");
            assert_eq!(f.contents(&replayed, "one"), b"one\n");
            if $twice { assert_eq!(f.contents(&replayed, "two"), b"two\n"); }
        }
    )+};
}

mapped_cases! {
    replay_mapped_settling_conflict: (false, false),
    replay_mapped_settling_deduplicates: (false, true),
    replay_mapped_by_id_settling_conflict: (true, false),
    replay_mapped_by_id_settling_deduplicates: (true, true),
}
