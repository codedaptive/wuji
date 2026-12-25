use std::{cell::Cell, io, path::PathBuf};

use wuji_types::{FolderError, GoneEvidence, Presence};

use super::skip_gone_folder;

#[test]
fn skip_gone_folder_skips_a_gone_or_record_less_folder() {
    let cases = [
        ("some", Ok(Some(7)), None, Ok(Some(7)), 0),
        ("none", Ok(None), None, Ok(None), 0),
        (
            "gone",
            Err("read error"),
            Some(Ok(Presence::Gone {
                evidence: GoneEvidence {
                    record_volume: 1,
                    ancestor: PathBuf::from("/ancestor"),
                    ancestor_volume: 1,
                },
            })),
            Ok(None),
            1,
        ),
        ("present", Err("read error"), Some(Ok(Presence::Present)), Err("read error"), 1),
        (
            "unreachable",
            Err("read error"),
            Some(Ok(Presence::Unreachable { why: "volume unavailable".into() })),
            Err("read error"),
            1,
        ),
        (
            "not a folder",
            Err("read error"),
            Some(Err(FolderError::NotAFolder {
                path: PathBuf::from("/ancestor/folder"),
                reason: "a worktree with no Wuji folder record".into(),
            })),
            Ok(None),
            1,
        ),
        (
            "presence error",
            Err("read error"),
            Some(Err(FolderError::Io {
                path: PathBuf::from("/ancestor/folder"),
                source: io::Error::from(io::ErrorKind::PermissionDenied),
            })),
            Err("read error"),
            1,
        ),
    ];
    let mut failures = Vec::new();
    for (name, read, presence, expected, expected_calls) in cases {
        let calls = Cell::new(0);
        let result = skip_gone_folder(read, || {
            calls.set(calls.get() + 1);
            presence.expect("unexpected presence call")
        });
        if result != expected || calls.get() != expected_calls {
            failures.push(format!("{name}: result {result:?}, calls {}", calls.get()));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
