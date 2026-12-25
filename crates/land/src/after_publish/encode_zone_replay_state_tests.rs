// codechi:test zut
use super::encode_zone_replay_state;
use std::path::PathBuf;
use wuji_types::{decode_zone_replay_state, MappedCommit, Oid, RefMove, ZoneReplayPause, ZoneReplayState};

fn oid(digit: char) -> Oid {
    Oid::parse(&digit.to_string().repeat(40)).unwrap()
}

fn state(files_written: bool, new_tip: Option<Oid>, folder_tree: Option<Oid>) -> ZoneReplayState {
    let pause = ZoneReplayPause {
        zone: "c".to_string(),
        tip: oid('1'),
        origin: oid('2'),
        commit: oid('3'),
        replayed_tip: oid('4'),
        tree: oid('5'),
        files: vec![PathBuf::from("a.txt")],
        resolved: vec![PathBuf::from("r.txt")],
        remaining: Vec::new(),
        mapped: Vec::new(),
        deletes: Vec::new(),
        writes: Vec::new(),
    };
    ZoneReplayState { pause, files_written, new_tip, folder_tree }
}

/// The pause's text up to, not including, its closing brace.
const PAUSE: &str = "{\"zone\":\"c\",\"tip\":\"1111111111111111111111111111111111111111\",\
     \"origin\":\"2222222222222222222222222222222222222222\",\
     \"commit\":\"3333333333333333333333333333333333333333\",\
     \"replayed_tip\":\"4444444444444444444444444444444444444444\",\
     \"tree\":\"5555555555555555555555555555555555555555\",\
     \"files\":[\"a.txt\"],\"resolved\":[\"r.txt\"],\"remaining\":[],\"mapped\":[],\"deletes\":[],\"writes\":[]";

#[test]
fn a_state_is_written_in_the_contract_layout() {
    let rows = [
        ("new pause", state(false, None, None), ",\"files_written\":false}\n"),
        ("files written", state(true, None, None), ",\"files_written\":true}\n"),
        (
            "clean run saved",
            state(true, Some(oid('6')), Some(oid('7'))),
            ",\"files_written\":true,\"new_tip\":\"6666666666666666666666666666666666666666\",\
             \"folder_tree\":\"7777777777777777777777777777777777777777\"}\n",
        ),
    ];
    for (name, state, tail) in rows {
        assert_eq!(encode_zone_replay_state(&state), Ok(format!("{PAUSE}{tail}")), "{name}");
    }
}

fn empty(zone: &str) -> ZoneReplayPause {
    ZoneReplayPause {
        zone: zone.to_string(),
        tip: oid('1'),
        origin: oid('2'),
        commit: oid('3'),
        replayed_tip: oid('4'),
        tree: oid('5'),
        files: Vec::new(),
        resolved: Vec::new(),
        remaining: Vec::new(),
        mapped: Vec::new(),
        deletes: Vec::new(),
        writes: Vec::new(),
    }
}

fn filled() -> ZoneReplayPause {
    ZoneReplayPause {
        files: vec![PathBuf::from("a.txt"), PathBuf::from("dir/tab\there \"q\" \\ é.txt")],
        resolved: vec![PathBuf::from("r.txt"), PathBuf::from("ünï/\u{1}.txt")],
        remaining: vec![oid('6'), oid('7')],
        mapped: vec![
            MappedCommit { source: oid('8'), replayed: oid('9') },
            MappedCommit { source: oid('a'), replayed: oid('4') },
        ],
        deletes: vec![
            RefMove { refname: "refs/wuji/replayed/land/x".into(), old: Some(oid('b')), new: oid('0') },
            RefMove { refname: "refs/wuji/replayed/land/y".into(), old: None, new: oid('0') },
        ],
        writes: vec![RefMove { refname: "refs/wuji/replayed/c\"q/8".into(), old: None, new: oid('9') }],
        ..empty("c\"q\\z\n")
    }
}

#[test]
fn decode_zone_replay_state_reads_back_what_the_encoder_writes() {
    let rows = [
        ("empty arrays, new pause", ZoneReplayState { pause: empty("c"), files_written: false, new_tip: None, folder_tree: None }),
        ("empty arrays, files written", ZoneReplayState { pause: empty("c"), files_written: true, new_tip: None, folder_tree: None }),
        ("filled, new pause", ZoneReplayState { pause: filled(), files_written: false, new_tip: None, folder_tree: None }),
        ("filled, files written", ZoneReplayState { pause: filled(), files_written: true, new_tip: None, folder_tree: None }),
        (
            "filled, clean run saved",
            ZoneReplayState { pause: filled(), files_written: true, new_tip: Some(oid('c')), folder_tree: Some(oid('d')) },
        ),
        (
            "empty arrays, clean run saved",
            ZoneReplayState { pause: empty("z"), files_written: true, new_tip: Some(oid('e')), folder_tree: Some(oid('f')) },
        ),
    ];
    for (name, state) in rows {
        let text = encode_zone_replay_state(&state).unwrap();
        assert_eq!(decode_zone_replay_state(&text), Ok(state.clone()), "{name}: with the newline");
        assert_eq!(decode_zone_replay_state(text.trim_end_matches('\n')), Ok(state), "{name}: without it");
    }
}
