// codechi:test zut
//! paused_replay: a clean replay has no pause; a conflict on the first commit pauses at origin with nothing mapped;
//! a conflict after mapped commits keeps the mapping, the remaining commits, and the record changes and resolved
//! paths handed in.

use super::{paused_replay, ZoneReplayPause};
use wuji_types::Oid;
use wuji_types::{MappedCommit, MappedReplay, ReplayResult};
use wuji_types::RefMove;
use std::path::PathBuf;

const TIP: &str = "1111111111111111111111111111111111111111";
const ORIGIN: &str = "2222222222222222222222222222222222222222";
const FIRST: &str = "3333333333333333333333333333333333333333";
const SECOND: &str = "4444444444444444444444444444444444444444";
const THIRD: &str = "5555555555555555555555555555555555555555";
const REPLAYED: &str = "6666666666666666666666666666666666666666";
const TREE: &str = "7777777777777777777777777777777777777777";
const RECORD: &str = "refs/wuji/replayed/land/3333333333333333333333333333333333333333";
const DELETED: &str = "refs/wuji/replayed/land/8888888888888888888888888888888888888888";
const ZERO: &str = "0000000000000000000000000000000000000000";

/// The one helper building values only a constructor makes (Oid::parse).
fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn moved(refname: &str, old: Option<&str>, new: &str) -> RefMove {
    RefMove { refname: refname.to_string(), old: old.map(oid), new: oid(new) }
}

/// One case: its name, the replay, the deletes, writes and resolved paths handed in, and the pause expected.
type Row = (&'static str, MappedReplay, Vec<RefMove>, Vec<RefMove>, Vec<PathBuf>, Option<ZoneReplayPause>);

#[test]
fn paused_replay_answers_the_pause_of_a_conflicted_replay_only() {
    let first_conflicts = MappedReplay {
        result: ReplayResult::Conflicted {
            commit: oid(FIRST),
            replayed_tip: oid(ORIGIN),
            remaining: vec![oid(SECOND)],
            tree: oid(TREE),
            files: vec![PathBuf::from("a.txt")],
        },
        mapped: vec![],
    };
    let later_conflicts = MappedReplay {
        result: ReplayResult::Conflicted {
            commit: oid(SECOND),
            replayed_tip: oid(REPLAYED),
            remaining: vec![oid(THIRD)],
            tree: oid(TREE),
            files: vec![PathBuf::from("a.txt"), PathBuf::from("b/c.txt")],
        },
        mapped: vec![MappedCommit { source: oid(FIRST), replayed: oid(REPLAYED) }],
    };
    let rows: Vec<Row> = vec![
        ("clean", MappedReplay { result: ReplayResult::Clean(oid(REPLAYED)), mapped: vec![] }, vec![], vec![], vec![], None),
        (
            "conflict on the first commit",
            first_conflicts,
            vec![moved(DELETED, Some(THIRD), ZERO)],
            vec![],
            vec![],
            Some(ZoneReplayPause {
                zone: "land".to_string(),
                tip: oid(TIP),
                origin: oid(ORIGIN),
                commit: oid(FIRST),
                replayed_tip: oid(ORIGIN),
                tree: oid(TREE),
                files: vec![PathBuf::from("a.txt")],
                resolved: vec![],
                remaining: vec![oid(SECOND)],
                mapped: vec![],
                deletes: vec![moved(DELETED, Some(THIRD), ZERO)],
                writes: vec![],
            }),
        ),
        (
            "conflict after mapped commits",
            later_conflicts,
            vec![],
            vec![moved(RECORD, None, REPLAYED)],
            vec![PathBuf::from("r.txt"), PathBuf::from("a.txt")],
            Some(ZoneReplayPause {
                zone: "land".to_string(),
                tip: oid(TIP),
                origin: oid(ORIGIN),
                commit: oid(SECOND),
                replayed_tip: oid(REPLAYED),
                tree: oid(TREE),
                files: vec![PathBuf::from("a.txt"), PathBuf::from("b/c.txt")],
                resolved: vec![PathBuf::from("r.txt"), PathBuf::from("a.txt")],
                remaining: vec![oid(THIRD)],
                mapped: vec![MappedCommit { source: oid(FIRST), replayed: oid(REPLAYED) }],
                deletes: vec![],
                writes: vec![moved(RECORD, None, REPLAYED)],
            }),
        ),
    ];
    for (name, replay, deletes, writes, resolved, expected) in rows {
        let paused = paused_replay("land", &oid(TIP), &oid(ORIGIN), &replay, deletes, writes, resolved);
        assert_eq!(paused, expected, "{name}");
    }
}
