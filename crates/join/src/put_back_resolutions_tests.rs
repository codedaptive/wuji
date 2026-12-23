// codechi:test zut
use crate::{put_back_resolutions, JoinRunError};
use git_memory::GitMemory;
use std::io::{Error, ErrorKind};
use std::path::Path;
use system_memory::{Memory, Method};
use wuji_api::FileSystem;
use wuji_types::{GitError, OpPhase, OpRecord, OpResult, ValuedRecord};

#[test]
fn put_back_errors_and_concurrent_disappearance() {
    for case in ["remove failure", "disappeared", "write failure", "common directory failure"] {
        let git = GitMemory::new("repo");
        let fs = Memory::new();
        let path = Path::new("repo/.git/wuji/resolutions/key");
        fs.create_dir_all(path.parent().unwrap()).unwrap();
        fs.write_whole(path, format!("{}\n", "2".repeat(40)).as_bytes()).unwrap();
        let before = if case == "write failure" { "1".repeat(40) } else { "none".into() };
        let op = ValuedRecord {
            record: OpRecord {
                op_id: "op".into(), key: "key".into(), kind: "join-rebase".into(),
                actor: "actor".into(), reason: "resolve".into(), at: 0, phase: OpPhase::Done,
                moves: vec![], result: Some(OpResult::Moved),
            },
            values: vec![("resolution key".into(), format!("{before} {}", "2".repeat(40)))],
        };
        match case {
            "remove failure" => fs.fail_once(Method::RemoveFile, Error::from(ErrorKind::PermissionDenied)),
            "disappeared" => fs.vanish_before_remove(path),
            "write failure" => fs.fail_once(Method::WriteWhole, Error::from(ErrorKind::PermissionDenied)),
            "common directory failure" => git.fail_once("common_dir", GitError::refusal(vec![], "no common directory")),
            _ => unreachable!(),
        }
        let result = put_back_resolutions(&git, &fs, &op);
        match case {
            "remove failure" | "write failure" => {
                assert!(matches!(result, Err(JoinRunError::StateWrite { path: ref actual, ref source })
                    if actual == path && source.kind() == ErrorKind::PermissionDenied), "{case}");
                assert_eq!(fs.read(path).unwrap(), Some(format!("{}\n", "2".repeat(40)).into_bytes()), "{case}");
            }
            "disappeared" => {
                let result = result.unwrap();
                assert_eq!(result.put_back, ["key"], "{case}");
                assert!(result.kept.is_empty(), "{case}");
                assert_eq!(fs.read(path).unwrap(), None, "{case}");
            }
            "common directory failure" => assert!(matches!(result, Err(JoinRunError::Git(_))), "{case}"),
            _ => unreachable!(),
        }
    }
}
