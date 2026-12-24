// codechi:test zut
//! encode_zone_replay_state: the contract's layout as literal text, files_written false and true, without and with
//! new_tip and folder_tree.

use super::{encode_zone_replay_state, ZoneReplayPause, ZoneReplayState};
use wuji_types::Oid;
use std::path::PathBuf;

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
