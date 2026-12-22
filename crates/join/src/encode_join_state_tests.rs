// codechi:test rit
//! encode_join_state: literal expected text written by hand, empty arrays, both flag values, a rebased tip and
//! folder tree, all_files differing from files, escapes, a non-UTF-8 path in files and in all_files, and a base with
//! two partners, with a request partner and with none written after folder_tree; a base before, a zone partner and a
//! request partner in it, written after the base keys, or after folder_tree when there is no base; resolutions written
//! last as `<key> <before> <after>` strings, after the base before keys or after folder_tree (an empty list writes
//! no key, as the tests above show).

use crate::encode_join_state::encode_join_state;
use crate::join_state::JoinState;
use crate::partner::Partner;
use crate::request_base::RequestBase;
use crate::resolution_pair::ResolutionPair;
use gitio::Oid;
use crate::not_unicode_path::not_unicode_path;
use std::path::PathBuf;

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn state(remaining: Vec<Oid>, files: Vec<PathBuf>) -> JoinState {
    JoinState {
        request_ref: "refs/heads/request/r1".to_string(),
        request_tip: oid("1111111111111111111111111111111111111111"),
        onto: oid("2222222222222222222222222222222222222222"),
        replayed_tip: oid("3333333333333333333333333333333333333333"),
        commit: oid("4444444444444444444444444444444444444444"),
        tree: oid("5555555555555555555555555555555555555555"),
        remaining,
        files,
        all_files: Vec::new(),
        files_written: false,
        rebased_to: None,
        folder_tree: None,
        base: None,
        base_before: None,
        resolutions: Vec::new(),
    }
}

#[test]
fn full_state_is_one_object_in_key_order_with_a_trailing_newline() {
    let s = JoinState {
        all_files: vec![PathBuf::from("old/c.md"), PathBuf::from("src/a.rs"), PathBuf::from("b.txt")],
        ..state(
            vec![oid("6666666666666666666666666666666666666666"), oid("7777777777777777777777777777777777777777")],
            vec![PathBuf::from("src/a.rs"), PathBuf::from("b.txt")],
        )
    };
    assert_eq!(
        encode_join_state(&s),
        Ok("{\"request_ref\":\"refs/heads/request/r1\",\
            \"request_tip\":\"1111111111111111111111111111111111111111\",\
            \"onto\":\"2222222222222222222222222222222222222222\",\
            \"replayed_tip\":\"3333333333333333333333333333333333333333\",\
            \"commit\":\"4444444444444444444444444444444444444444\",\
            \"tree\":\"5555555555555555555555555555555555555555\",\
            \"remaining\":[\"6666666666666666666666666666666666666666\",\
            \"7777777777777777777777777777777777777777\"],\
            \"files\":[\"src/a.rs\",\"b.txt\"],\
            \"all_files\":[\"old/c.md\",\"src/a.rs\",\"b.txt\"],\
            \"files_written\":false,\"rebased_to\":null,\"folder_tree\":null}\n"
            .to_string())
    );
}

#[test]
fn empty_remaining_files_and_all_files_are_empty_arrays() {
    assert_eq!(
        encode_join_state(&state(Vec::new(), Vec::new())),
        Ok("{\"request_ref\":\"refs/heads/request/r1\",\
            \"request_tip\":\"1111111111111111111111111111111111111111\",\
            \"onto\":\"2222222222222222222222222222222222222222\",\
            \"replayed_tip\":\"3333333333333333333333333333333333333333\",\
            \"commit\":\"4444444444444444444444444444444444444444\",\
            \"tree\":\"5555555555555555555555555555555555555555\",\
            \"remaining\":[],\"files\":[],\"all_files\":[],\"files_written\":false,\"rebased_to\":null,\
            \"folder_tree\":null}\n"
            .to_string())
    );
}

#[test]
fn files_written_true_a_rebased_tip_and_a_folder_tree_end_the_object() {
    let s = JoinState {
        files_written: true,
        rebased_to: Some(oid("8888888888888888888888888888888888888888")),
        folder_tree: Some(oid("9999999999999999999999999999999999999999")),
        ..state(Vec::new(), Vec::new())
    };
    assert_eq!(
        encode_join_state(&s),
        Ok("{\"request_ref\":\"refs/heads/request/r1\",\
            \"request_tip\":\"1111111111111111111111111111111111111111\",\
            \"onto\":\"2222222222222222222222222222222222222222\",\
            \"replayed_tip\":\"3333333333333333333333333333333333333333\",\
            \"commit\":\"4444444444444444444444444444444444444444\",\
            \"tree\":\"5555555555555555555555555555555555555555\",\
            \"remaining\":[],\"files\":[],\"all_files\":[],\"files_written\":true,\
            \"rebased_to\":\"8888888888888888888888888888888888888888\",\
            \"folder_tree\":\"9999999999999999999999999999999999999999\"}\n"
            .to_string())
    );
}

#[test]
fn path_with_quote_backslash_newline_and_control_chars_is_escaped() {
    let text = encode_join_state(&state(Vec::new(), vec![PathBuf::from("a\"b\\c\nd\u{1}e\tf\u{8}g\u{c}h\ri")])).unwrap();
    let escaped = "\"files\":[\"a\\\"b\\\\c\\nd\\u0001e\\tf\\bg\\fh\\ri\"],\"all_files\"";
    assert!(text.contains(escaped), "{text}");
}

#[test]
fn non_ascii_path_is_written_as_is() {
    let s =
        JoinState { all_files: vec![PathBuf::from("café.txt")], ..state(Vec::new(), vec![PathBuf::from("café.txt")]) };
    let text = encode_join_state(&s).unwrap();
    assert!(text.contains("\"files\":[\"café.txt\"],\"all_files\":[\"café.txt\"],\"files_written\""), "{text}");
}

#[test]
fn first_non_utf8_path_is_refused_naming_it() {
    let bad = not_unicode_path("bad", "name");
    let worse = not_unicode_path("other", "");
    let files = vec![PathBuf::from("ok.txt"), bad, worse];
    assert_eq!(encode_join_state(&state(Vec::new(), files)), Err(not_unicode_path("bad", "name")));
}

#[test]
fn a_non_utf8_path_only_in_all_files_is_refused_naming_it() {
    let s = JoinState {
        all_files: vec![PathBuf::from("ok.txt"), not_unicode_path("earlier", "round")],
        ..state(Vec::new(), vec![PathBuf::from("ok.txt")])
    };
    assert_eq!(encode_join_state(&s), Err(not_unicode_path("earlier", "round")));
}

#[test]
fn a_base_and_its_partners_follow_folder_tree_in_order() {
    let partners = vec![
        Partner { zone: "docs".to_string(), request: None, tip: oid("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb") },
        Partner { zone: "we\"ird".to_string(), request: None, tip: oid("cccccccccccccccccccccccccccccccccccccccc") },
    ];
    let request = vec![Partner {
        zone: "docs".to_string(),
        request: Some("r\"2".to_string()),
        tip: oid("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"),
    }];
    let cases = [
        (
            partners,
            "\"partners\":[{\"zone\":\"docs\",\"tip\":\"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\"},\
             {\"zone\":\"we\\\"ird\",\"tip\":\"cccccccccccccccccccccccccccccccccccccccc\"}]}\n",
        ),
        (
            request,
            "\"partners\":[{\"zone\":\"docs\",\"request\":\"r\\\"2\",\
             \"tip\":\"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\"}]}\n",
        ),
        (Vec::new(), "\"partners\":[]}\n"),
    ];
    for (partners, tail) in cases {
        let base = RequestBase { base: oid("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"), partners };
        let s = JoinState { base: Some(base), ..state(Vec::new(), Vec::new()) };
        let expected = format!(
            "{{\"request_ref\":\"refs/heads/request/r1\",\
             \"request_tip\":\"1111111111111111111111111111111111111111\",\
             \"onto\":\"2222222222222222222222222222222222222222\",\
             \"replayed_tip\":\"3333333333333333333333333333333333333333\",\
             \"commit\":\"4444444444444444444444444444444444444444\",\
             \"tree\":\"5555555555555555555555555555555555555555\",\
             \"remaining\":[],\"files\":[],\"all_files\":[],\"files_written\":false,\"rebased_to\":null,\
             \"folder_tree\":null,\"base\":\"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\",{tail}"
        );
        assert_eq!(encode_join_state(&s), Ok(expected), "{tail}");
    }
}

#[test]
fn a_base_before_follows_the_base_keys_or_folder_tree() {
    let before = RequestBase {
        base: oid("dddddddddddddddddddddddddddddddddddddddd"),
        partners: vec![
            Partner { zone: "docs".to_string(), request: None, tip: oid("eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee") },
            Partner {
                zone: "docs".to_string(),
                request: Some("fix".to_string()),
                tip: oid("ffffffffffffffffffffffffffffffffffffffff"),
            },
        ],
    };
    let after = RequestBase { base: oid("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"), partners: Vec::new() };
    let before_keys = ",\"base_before\":\"dddddddddddddddddddddddddddddddddddddddd\",\"partners_before\":\
        [{\"zone\":\"docs\",\"tip\":\"eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee\"},\
        {\"zone\":\"docs\",\"request\":\"fix\",\"tip\":\"ffffffffffffffffffffffffffffffffffffffff\"}]}\n";
    let rows = [
        (None, before_keys.to_string()),
        (
            Some(after),
            format!(",\"base\":\"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\",\"partners\":[]{before_keys}"),
        ),
    ];
    for (base, tail) in rows {
        let s = JoinState { base, base_before: Some(before.clone()), ..state(Vec::new(), Vec::new()) };
        let expected = format!(
            "{{\"request_ref\":\"refs/heads/request/r1\",\
             \"request_tip\":\"1111111111111111111111111111111111111111\",\
             \"onto\":\"2222222222222222222222222222222222222222\",\
             \"replayed_tip\":\"3333333333333333333333333333333333333333\",\
             \"commit\":\"4444444444444444444444444444444444444444\",\
             \"tree\":\"5555555555555555555555555555555555555555\",\
             \"remaining\":[],\"files\":[],\"all_files\":[],\"files_written\":false,\"rebased_to\":null,\
             \"folder_tree\":null{tail}"
        );
        assert_eq!(encode_join_state(&s), Ok(expected), "{tail}");
    }
}

#[test]
fn resolutions_are_written_last_as_key_before_after_strings() {
    let before = RequestBase { base: oid("dddddddddddddddddddddddddddddddddddddddd"), partners: Vec::new() };
    let resolutions = vec![
        ResolutionPair {
            key: "k1".to_string(),
            before: None,
            after: oid("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"),
        },
        ResolutionPair {
            key: "k\"2".to_string(),
            before: Some(oid("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb")),
            after: oid(&"c".repeat(64)),
        },
    ];
    let list = format!(
        ",\"resolutions\":[\"k1 none aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\",\
         \"k\\\"2 bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb {}\"]}}\n",
        "c".repeat(64)
    );
    let rows = [
        (None, list.clone()),
        (
            Some(before),
            format!(",\"base_before\":\"dddddddddddddddddddddddddddddddddddddddd\",\"partners_before\":[]{list}"),
        ),
    ];
    for (base_before, tail) in rows {
        let s = JoinState { base_before, resolutions: resolutions.clone(), ..state(Vec::new(), Vec::new()) };
        let expected = format!(
            "{{\"request_ref\":\"refs/heads/request/r1\",\
             \"request_tip\":\"1111111111111111111111111111111111111111\",\
             \"onto\":\"2222222222222222222222222222222222222222\",\
             \"replayed_tip\":\"3333333333333333333333333333333333333333\",\
             \"commit\":\"4444444444444444444444444444444444444444\",\
             \"tree\":\"5555555555555555555555555555555555555555\",\
             \"remaining\":[],\"files\":[],\"all_files\":[],\"files_written\":false,\"rebased_to\":null,\
             \"folder_tree\":null{tail}"
        );
        assert_eq!(encode_join_state(&s), Ok(expected), "{tail}");
    }
}
