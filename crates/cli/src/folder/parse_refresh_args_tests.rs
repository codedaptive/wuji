// codechi:test zit
//! parse_refresh_args: refresh's path and its --with zones, and each word it refuses.

use std::path::PathBuf;

use super::{parse_refresh_args, FolderCommand};

#[test]
fn parse_refresh_args_cases() {
    let rows: Vec<(&[&str], Result<FolderCommand, &str>)> = vec![
        (&["/w/zone"], Ok(FolderCommand::Refresh { path: PathBuf::from("/w/zone"), partners: vec![] })),
        (&["/w/zone", "--with", "b", "--with", "c"],
            Ok(FolderCommand::Refresh { path: PathBuf::from("/w/zone"), partners: vec!["b".into(), "c".into()] })),
        (&["/w/zone", "--with=b"],
            Ok(FolderCommand::Refresh { path: PathBuf::from("/w/zone"), partners: vec!["b".into()] })),
        (&["/w/zone", "--with", "b/r"], Err("b/r")),
        (&["/w/zone", "--with", "b", "--with=b"], Err("b")),
        (&[], Err("")),
        (&["/w/a", "/w/b"], Err("/w/b")),
        (&["--start"], Err("--start")),
    ];
    for (words, expected) in rows {
        let actual = parse_refresh_args(&words.iter().map(ToString::to_string).collect::<Vec<_>>());
        match expected {
            Ok(value) => assert_eq!(actual, Ok(value), "{words:?}"),
            Err(token) => {
                let reason = actual.expect_err(&format!("expected refusal for {words:?}"));
                if !token.is_empty() {
                    assert!(reason.contains(token), "{words:?}: {reason:?} does not name {token:?}");
                }
            }
        }
    }
}
