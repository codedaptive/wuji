// codechi:test zut
//! encode_zone_replay_pause: the contract's layout as literal text, with every array empty and with every array
//! filled (an old None and an old Some, escapes in zone, a file and a resolved path), and on unix the refusal of a
//! non-UTF-8 path in files and in resolved.

use super::{encode_zone_replay_pause, ZoneReplayPause};
use wuji_types::Oid;
use wuji_types::MappedCommit;
use wuji_types::RefMove;
use std::path::PathBuf;

fn oid(digit: char) -> Oid {
    Oid::parse(&digit.to_string().repeat(40)).unwrap()
}

fn pause(zone: &str, files: Vec<PathBuf>) -> ZoneReplayPause {
    ZoneReplayPause {
        zone: zone.to_string(),
        tip: oid('1'),
        origin: oid('2'),
        commit: oid('3'),
        replayed_tip: oid('4'),
        tree: oid('5'),
        files,
        resolved: Vec::new(),
        remaining: Vec::new(),
        mapped: Vec::new(),
        deletes: Vec::new(),
        writes: Vec::new(),
    }
}

fn filled() -> ZoneReplayPause {
    ZoneReplayPause {
        resolved: vec![PathBuf::from("r.txt"), PathBuf::from("q\"x/y.txt")],
        remaining: vec![oid('6'), oid('7')],
        mapped: vec![
            MappedCommit { source: oid('8'), replayed: oid('9') },
            MappedCommit { source: oid('a'), replayed: oid('4') },
        ],
        deletes: vec![RefMove { refname: "refs/wuji/replayed/land/x".into(), old: Some(oid('b')), new: oid('0') }],
        writes: vec![RefMove { refname: "refs/wuji/replayed/c\"q/8".into(), old: None, new: oid('9') }],
        ..pause("c\"q\\z", vec![PathBuf::from("a.txt"), PathBuf::from("dir/tab\there.txt")])
    }
}

#[test]
fn a_pause_is_written_in_the_contract_layout() {
    let rows = [
        (
            pause("c", Vec::new()),
            "{\"zone\":\"c\",\"tip\":\"1111111111111111111111111111111111111111\",\
             \"origin\":\"2222222222222222222222222222222222222222\",\
             \"commit\":\"3333333333333333333333333333333333333333\",\
             \"replayed_tip\":\"4444444444444444444444444444444444444444\",\
             \"tree\":\"5555555555555555555555555555555555555555\",\
             \"files\":[],\"resolved\":[],\"remaining\":[],\"mapped\":[],\"deletes\":[],\"writes\":[]}\n",
        ),
        (
            filled(),
            "{\"zone\":\"c\\\"q\\\\z\",\"tip\":\"1111111111111111111111111111111111111111\",\
             \"origin\":\"2222222222222222222222222222222222222222\",\
             \"commit\":\"3333333333333333333333333333333333333333\",\
             \"replayed_tip\":\"4444444444444444444444444444444444444444\",\
             \"tree\":\"5555555555555555555555555555555555555555\",\
             \"files\":[\"a.txt\",\"dir/tab\\there.txt\"],\"resolved\":[\"r.txt\",\"q\\\"x/y.txt\"],\
             \"remaining\":[\"6666666666666666666666666666666666666666\",\"7777777777777777777777777777777777777777\"],\
             \"mapped\":[{\"source\":\"8888888888888888888888888888888888888888\",\
             \"replayed\":\"9999999999999999999999999999999999999999\"},\
             {\"source\":\"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\",\
             \"replayed\":\"4444444444444444444444444444444444444444\"}],\
             \"deletes\":[{\"refname\":\"refs/wuji/replayed/land/x\",\
             \"old\":\"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\",\
             \"new\":\"0000000000000000000000000000000000000000\"}],\
             \"writes\":[{\"refname\":\"refs/wuji/replayed/c\\\"q/8\",\"old\":null,\
             \"new\":\"9999999999999999999999999999999999999999\"}]}\n",
        ),
    ];
    for (pause, expected) in rows {
        assert_eq!(encode_zone_replay_pause(&pause), Ok(expected.to_string()), "{}", pause.zone);
    }
}

#[cfg(unix)]
#[test]
fn a_non_utf8_path_is_refused_by_name() {
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStringExt;
    let bad = PathBuf::from(OsString::from_vec(b"bad\xFF.txt".to_vec()));
    let in_files = pause("c", vec![PathBuf::from("a.txt"), bad.clone()]);
    let in_resolved = ZoneReplayPause { resolved: vec![PathBuf::from("r.txt"), bad.clone()], ..pause("c", vec![]) };
    for (name, refused) in [("files", in_files), ("resolved", in_resolved)] {
        assert_eq!(encode_zone_replay_pause(&refused), Err(bad.clone()), "{name}");
    }
}
