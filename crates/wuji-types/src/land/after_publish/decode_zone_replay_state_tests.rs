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
    let rows = [
        ("new pause", format!("{PAUSE}false}}\n"), false, None, None),
        ("files written", format!("{PAUSE}true}}"), true, None, None),
        ("clean run", format!("{PAUSE}true{CLEAN_TIPS}}}\n"), true, Some(oid('9')), Some(oid('a'))),
    ];
    for (label, text, files_written, new_tip, folder_tree) in rows {
        let want = ZoneReplayState { pause: pause.clone(), files_written, new_tip, folder_tree };
        assert_eq!(decode_zone_replay_state(&text), Ok(want), "{label}");
    }
}
