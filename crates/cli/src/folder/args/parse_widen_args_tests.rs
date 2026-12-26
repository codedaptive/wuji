// codechi:test zit
//! parse_widen_args: widen's folder and its paths, and each word it refuses.

use std::path::PathBuf;

use super::{parse_widen_args, FolderCommand};

#[test]
fn parse_widen_args_cases() {
    let rows: Vec<(&[&str], Result<FolderCommand, &str>)> = vec![
        (&["/w/folder", "src"],
            Ok(FolderCommand::Widen { path: PathBuf::from("/w/folder"), paths: vec!["src".into()] })),
        (&["/w/folder", "src", "docs"],
            Ok(FolderCommand::Widen { path: PathBuf::from("/w/folder"), paths: vec!["src".into(), "docs".into()] })),
        (&[], Err("")),
        (&["/w/folder"], Err("")),
        (&["--folder", "src"], Err("--folder")),
        (&["/w/folder", "--paths"], Err("--paths")),
        (&["", "src"], Err("")),
        (&["/w/folder", ""], Err("")),
    ];
    for (words, expected) in rows {
        let actual = parse_widen_args(&words.iter().map(ToString::to_string).collect::<Vec<_>>());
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
