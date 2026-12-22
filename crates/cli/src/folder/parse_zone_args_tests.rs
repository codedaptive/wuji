// codechi:test zit
//! parse_zone_args: zone's two positional words and its --start flag into a FolderCommand::Zone, and each word it
//! refuses.

use std::path::PathBuf;

use super::{parse_folder_args, FolderCommand};

fn parse(words: &[&str]) -> Result<FolderCommand, String> {
    parse_folder_args(&words.iter().map(ToString::to_string).collect::<Vec<_>>())
}

fn zone(start: Option<&str>) -> FolderCommand {
    FolderCommand::Zone { zone: "core".to_string(), path: PathBuf::from("/w/core"), start: start.map(str::to_string) }
}

#[test]
fn restart_requires_one_zone_and_one_start() {
    let expected = Ok(FolderCommand::Restart { zone: "core".into(), start: "main".into() });
    assert_eq!(parse(&["restart", "core", "--start", "main"]), expected);
    assert_eq!(parse(&["restart", "--start=main", "core"]), expected);
    for words in [
        &["restart", "core"][..],
        &["restart", "--start=main"],
        &["restart", "core", "extra", "--start=main"],
        &["restart", "core", "--start=main", "--start=main"],
        &["restart", "core", "--start="],
    ] {
        assert!(parse(words).is_err(), "{words:?}");
    }
}

#[test]
fn zone_takes_its_zone_and_path() {
    assert_eq!(parse(&["zone", "core", "/w/core"]), Ok(zone(None)));
}

#[test]
fn zone_takes_start_before_after_or_joined() {
    assert_eq!(parse(&["zone", "core", "/w/core", "--start", "main"]), Ok(zone(Some("main"))));
    assert_eq!(parse(&["zone", "--start", "main", "core", "/w/core"]), Ok(zone(Some("main"))));
    assert_eq!(parse(&["zone", "core", "--start=v1.0", "/w/core"]), Ok(zone(Some("v1.0"))));
}

#[test]
fn zone_refuses_a_start_given_twice_missing_empty_or_dashed() {
    assert_eq!(
        parse(&["zone", "core", "/w/core", "--start", "a", "--start=b"]),
        Err("--start is given twice".to_string())
    );
    assert_eq!(parse(&["zone", "core", "/w/core", "--start"]), Err("--start needs a commit".to_string()));
    assert_eq!(parse(&["zone", "core", "/w/core", "--start="]), Err("--start needs a commit".to_string()));
    assert_eq!(
        parse(&["zone", "core", "/w/core", "--start", "--upload-pack=x"]),
        Err("--start needs a commit, not \"--upload-pack=x\"".to_string())
    );
}

#[test]
fn zone_refuses_a_missing_or_extra_word_and_any_other_flag() {
    assert_eq!(parse(&["zone", "core"]), Err("folder zone needs <zone> <path>".to_string()));
    assert_eq!(parse(&["zone", "core", "/w/core", "x"]), Err("unexpected word \"x\" in folder zone".to_string()));
    assert_eq!(
        parse(&["zone", "core", "/w/core", "--paths", "src"]),
        Err("unknown folder zone argument \"--paths\"".to_string())
    );
}
