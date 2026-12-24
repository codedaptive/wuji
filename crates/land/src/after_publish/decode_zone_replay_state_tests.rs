// codechi:test zut
//! decode_zone_replay_state: every state encode_zone_replay_state writes reads back equal (empty and filled arrays,
//! escapes in zone and paths, a null old, with and without new_tip and folder_tree), and text out of the layout is
//! refused: a missing key, keys out of order, an extra key, a bad id, new_tip without folder_tree, trailing text.

use super::{decode_zone_replay_state, encode_zone_replay_state, ZoneReplayPause, ZoneReplayState};
use wuji_types::Oid;
use wuji_types::MappedCommit;
use wuji_types::RefMove;
use std::path::PathBuf;

fn oid(digit: char) -> Oid {
    Oid::parse(&digit.to_string().repeat(40)).unwrap()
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

/// A state in the contract's layout, written out by hand: one delete with a null old, files_written true and both
/// saved ids; each refusal row edits it once.
const GOOD: &str = "{\"zone\":\"c\",\"tip\":\"1111111111111111111111111111111111111111\",\
    \"origin\":\"2222222222222222222222222222222222222222\",\
    \"commit\":\"3333333333333333333333333333333333333333\",\
    \"replayed_tip\":\"4444444444444444444444444444444444444444\",\
    \"tree\":\"5555555555555555555555555555555555555555\",\
    \"files\":[\"a.txt\"],\"resolved\":[],\"remaining\":[],\"mapped\":[],\
    \"deletes\":[{\"refname\":\"refs/x\",\"old\":null,\"new\":\"0000000000000000000000000000000000000000\"}],\
    \"writes\":[],\"files_written\":true,\"new_tip\":\"6666666666666666666666666666666666666666\",\
    \"folder_tree\":\"7777777777777777777777777777777777777777\"}\n";

#[test]
fn decode_zone_replay_state_refuses_text_out_of_the_layout() {
    let new_tip = ",\"new_tip\":\"6666666666666666666666666666666666666666\"";
    let folder_tree = ",\"folder_tree\":\"7777777777777777777777777777777777777777\"";
    let rows: Vec<(&str, String)> = vec![
        ("missing key", GOOD.replacen(",\"resolved\":[]", "", 1)),
        ("missing files_written", GOOD.replacen(",\"files_written\":true", "", 1)),
        ("wrong order", GOOD.replacen("\"resolved\":[],\"remaining\":[]", "\"remaining\":[],\"resolved\":[]", 1)),
        ("extra key", GOOD.replacen(",\"writes\":[]", ",\"writes\":[],\"extra\":1", 1)),
        ("extra key at the end", GOOD.replacen("}\n", ",\"extra\":1}\n", 1)),
        ("bad id", GOOD.replacen("1111111111111111111111111111111111111111", "111111111111111111111111111111111111111x", 1)),
        ("bad id in an array", GOOD.replacen("\"remaining\":[]", "\"remaining\":[\"zz\"]", 1)),
        ("not a bool", GOOD.replacen("\"files_written\":true", "\"files_written\":1", 1)),
        ("new_tip without folder_tree", GOOD.replacen(folder_tree, "", 1)),
        ("folder_tree without new_tip", GOOD.replacen(new_tip, "", 1)),
        ("trailing text", GOOD.replacen("}\n", "}x", 1)),
        ("two trailing newlines", format!("{GOOD}\n")),
        ("whitespace", GOOD.replacen("\"files\":[", "\"files\": [", 1)),
        ("ends inside a string", GOOD[..20].to_string()),
    ];
    assert!(decode_zone_replay_state(GOOD).is_ok(), "the base text reads");
    for (name, text) in rows {
        assert!(decode_zone_replay_state(&text).is_err(), "{name}: {text}");
    }
}
