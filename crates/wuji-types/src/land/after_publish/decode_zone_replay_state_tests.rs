// codechi:test zut

use std::path::PathBuf;

use crate::{MappedCommit, Oid, RefMove};

use super::{decode_zone_replay_state, ZoneReplayPause, ZoneReplayState};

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

fn oid(digit: char) -> Oid {
    Oid::parse(&digit.to_string().repeat(40)).unwrap()
}

#[test]
fn decode_zone_replay_state_reads_saved_fields() {
    const PAUSE: &str = concat!(
        r#"{"zone":"c\"q\\z\n","tip":"1111111111111111111111111111111111111111","origin":"2222222222222222222222222222222222222222""#,
        r#","commit":"3333333333333333333333333333333333333333","replayed_tip":"4444444444444444444444444444444444444444","tree":"5555555555555555555555555555555555555555""#,
        r#","files":["dir/tab\there.txt"],"resolved":["ünï/\u0001.txt"],"remaining":["6666666666666666666666666666666666666666"]"#,
        r#","mapped":[{"source":"7777777777777777777777777777777777777777","replayed":"8888888888888888888888888888888888888888"}]"#,
        r#","deletes":[{"refname":"refs/x","old":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","new":"0000000000000000000000000000000000000000"}]"#,
        r#","writes":[{"refname":"refs/y","old":null,"new":"8888888888888888888888888888888888888888"}],"files_written":"#,
    );
    const CLEAN_TIPS: &str = r#","new_tip":"9999999999999999999999999999999999999999","folder_tree":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa""#;
    let pause = ZoneReplayPause {
        zone: "c\"q\\z\n".into(),
        tip: oid('1'),
        origin: oid('2'),
        commit: oid('3'),
        replayed_tip: oid('4'),
        tree: oid('5'),
        files: vec![PathBuf::from("dir/tab\there.txt")],
        resolved: vec![PathBuf::from("ünï/\u{1}.txt")],
        remaining: vec![oid('6')],
        mapped: vec![MappedCommit { source: oid('7'), replayed: oid('8') }],
        deletes: vec![RefMove { refname: "refs/x".into(), old: Some(oid('b')), new: oid('0') }],
        writes: vec![RefMove { refname: "refs/y".into(), old: None, new: oid('8') }],
    };
    const EMPTY: &str = concat!(
        r#"{"zone":"c","tip":"1111111111111111111111111111111111111111","origin":"2222222222222222222222222222222222222222""#,
        r#","commit":"3333333333333333333333333333333333333333","replayed_tip":"4444444444444444444444444444444444444444","tree":"5555555555555555555555555555555555555555""#,
        r#","files":[],"resolved":[],"remaining":[],"mapped":[],"deletes":[],"writes":[],"files_written":"#,
    );
    let empty = ZoneReplayPause {
        zone: "c".into(),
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
    };
    const SEVERAL: &str = concat!(
        r#"{"zone":"c\"q\\z\n","tip":"1111111111111111111111111111111111111111","origin":"2222222222222222222222222222222222222222""#,
        r#","commit":"3333333333333333333333333333333333333333","replayed_tip":"4444444444444444444444444444444444444444","tree":"5555555555555555555555555555555555555555""#,
        r#","files":["a.txt","dir/tab\there \"q\" \\ é.txt"],"resolved":["r.txt","ünï/\u0001.txt"]"#,
        r#","remaining":["6666666666666666666666666666666666666666","7777777777777777777777777777777777777777"]"#,
        r#","mapped":[{"source":"8888888888888888888888888888888888888888","replayed":"9999999999999999999999999999999999999999"}"#,
        r#",{"source":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","replayed":"4444444444444444444444444444444444444444"}]"#,
        r#","deletes":[{"refname":"refs/wuji/replayed/land/x","old":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","new":"0000000000000000000000000000000000000000"}"#,
        r#",{"refname":"refs/wuji/replayed/land/y","old":null,"new":"0000000000000000000000000000000000000000"}]"#,
        r#","writes":[{"refname":"refs/wuji/replayed/c\"q/8","old":null,"new":"9999999999999999999999999999999999999999"}],"files_written":"#,
    );
    let several = ZoneReplayPause {
        zone: "c\"q\\z\n".into(),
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
        ..empty.clone()
    };
    let rows = [
        ("new pause", &pause, format!("{PAUSE}false}}"), false, None, None),
        ("files written", &pause, format!("{PAUSE}true}}"), true, None, None),
        ("clean run", &pause, format!("{PAUSE}true{CLEAN_TIPS}}}"), true, Some(oid('9')), Some(oid('a'))),
        ("empty arrays, new pause", &empty, format!("{EMPTY}false}}"), false, None, None),
        ("empty arrays, files written", &empty, format!("{EMPTY}true}}"), true, None, None),
        ("empty arrays, clean run", &empty, format!("{EMPTY}true{CLEAN_TIPS}}}"), true, Some(oid('9')), Some(oid('a'))),
        ("several items, new pause", &several, format!("{SEVERAL}false}}"), false, None, None),
        ("several items, files written", &several, format!("{SEVERAL}true}}"), true, None, None),
        ("several items, clean run", &several, format!("{SEVERAL}true{CLEAN_TIPS}}}"), true, Some(oid('9')), Some(oid('a'))),
    ];
    for (label, pause, text, files_written, new_tip, folder_tree) in rows {
        let want = ZoneReplayState { pause: pause.clone(), files_written, new_tip, folder_tree };
        assert_eq!(decode_zone_replay_state(&text), Ok(want.clone()), "{label}: without the newline");
        assert_eq!(decode_zone_replay_state(&format!("{text}\n")), Ok(want), "{label}: with the newline");
    }
}
