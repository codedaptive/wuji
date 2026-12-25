// codechi:test zut
use std::path::Path;

use git_memory::GitMemory;
use system_memory::Memory;
use wuji_api::FileSystem;
use wuji_types::{CheckoutRecord, FolderError, FolderKind, FolderRecord, Oid};

use super::rewrite_checkout_base;

const FOLDER: &str = "/repo";
const RECORD: &str = "/repo/.git/wuji-folder.json";
const CHECKOUT: &str = r#"{"kind":"checkout","branch":"refs/heads/fix-a","parent":"refs/heads/topic","base":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","paths":["kit/zone"],"actor":"agent-a","volume":"7"}
"#;
const REWRITTEN: &str = r#"{"kind":"checkout","branch":"refs/heads/fix-a","parent":"refs/heads/topic","base":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","paths":["kit/zone"],"actor":"agent-a","volume":"7"}
"#;
const REQUEST: &str = r#"{"kind":"request","zone":"red","request":"r","base":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","work_order_paths":["kit/zone"],"needed_paths":[],"parent":"zone/red"}
"#;

fn oid(digit: &str) -> Oid {
    Oid::parse(&digit.repeat(40)).unwrap()
}

#[test]
fn rewrite_checkout_base_cases() {
    for (case, before, after) in [
        ("checkout", Some(CHECKOUT), Some(REWRITTEN)),
        ("request", Some(REQUEST), Some(REQUEST)),
        ("no record", None, None),
    ] {
        let fs = Memory::new();
        if let Some(text) = before {
            fs.write_whole(Path::new(RECORD), text.as_bytes()).unwrap();
        }
        let result = rewrite_checkout_base(&GitMemory::new(FOLDER), &fs, Path::new(FOLDER), &oid("b"));
        match (case, result) {
            ("checkout", Ok(record)) => assert_eq!(
                record,
                CheckoutRecord {
                    branch: "refs/heads/fix-a".to_string(),
                    parent: "refs/heads/topic".to_string(),
                    base: oid("b"),
                    paths: vec!["kit/zone".to_string()],
                    actor: "agent-a".to_string(),
                }
            ),
            ("request", Err(FolderError::DifferentFolder { path, existing })) => {
                assert_eq!(path, Path::new("/repo"));
                assert_eq!(
                    existing,
                    FolderRecord {
                        kind: FolderKind::Request,
                        zone: "red".to_string(),
                        request: Some("r".to_string()),
                        base: oid("a"),
                        work_order_paths: vec!["kit/zone".to_string()],
                        needed_paths: vec![],
                        parent: Some("zone/red".to_string()),
                    }
                );
            }
            ("no record", Err(FolderError::NotAFolder { path, reason })) => {
                assert_eq!(path, Path::new("/repo"));
                assert_eq!(reason, "a worktree with no Wuji checkout record");
            }
            (case, result) => panic!("{case}: {result:?}"),
        }
        let left = fs.read(Path::new(RECORD)).unwrap().map(|bytes| String::from_utf8(bytes).unwrap());
        assert_eq!(left.as_deref(), after, "{case}");
    }
}
