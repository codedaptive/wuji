// codechi:test zut
use super::cut_partner_side_tests::set_ref;
use super::replay_commit_tests::commit;
use crate::{restore_join_state, JoinRunError};
use git_memory::GitMemory;
use std::io::{Error, ErrorKind};
use std::path::Path;
use system_memory::{Memory, Method};
use wuji_api::FileSystem;
use wuji_types::{GitError, OpPhase, OpRecord, OpResult, RefMove, ValuedRecord};

pub(super) fn recorded_op(git: &GitMemory) -> ValuedRecord {
    let tip = commit(git, &[], "request", &[]);
    set_ref(git, "refs/heads/request/r1", &tip);
    let state = format!(
        "{{\"request_ref\":\"refs/heads/request/r1\",\"request_tip\":\"{tip}\",\"onto\":\"{tip}\",\"replayed_tip\":\"{tip}\",\"commit\":\"{tip}\",\"tree\":\"{tip}\",\"remaining\":[],\"files\":[],\"all_files\":[],\"files_written\":true,\"rebased_to\":null,\"folder_tree\":null}}"
    );
    ValuedRecord {
        record: OpRecord {
            op_id: "op".into(), key: "key".into(), kind: "join-rebase".into(), actor: "actor".into(),
            reason: "resolve".into(), at: 0, phase: OpPhase::Done,
            moves: vec![RefMove { refname: "refs/heads/request/r1".into(), old: Some(tip.clone()), new: tip }],
            result: Some(OpResult::Moved),
        },
        values: vec![("join_state".into(), state)],
    }
}

#[test]
fn restore_refuses_lookup_read_corrupt_and_write_failures() {
    for case in ["ref lookup", "unreadable", "corrupt", "write"] {
        let git = GitMemory::new("/repo");
        let op = recorded_op(&git);
        let fs = Memory::new();
        let path = Path::new("/repo/.git/wuji-join.json");
        fs.create_dir_all(path.parent().unwrap()).unwrap();
        if case == "unreadable" || case == "corrupt" {
            fs.write_whole(path, b"not a state").unwrap();
        }
        match case {
            "ref lookup" => git.fail_once("read_ref", GitError::refusal(vec![], "ref read failed")),
            "unreadable" => fs.fail_once(Method::Read, Error::from(ErrorKind::PermissionDenied)),
            "write" => fs.fail_once(Method::WriteWhole, Error::from(ErrorKind::PermissionDenied)),
            _ => {}
        }
        let result = restore_join_state(&git, &fs, Path::new("/repo"), &op);
        match case {
            "ref lookup" => assert!(matches!(result, Err(JoinRunError::Git(_))), "{case}"),
            "unreadable" => assert!(matches!(result, Err(JoinRunError::StateRead { path: ref p, ref source })
                if p == path && source.kind() == ErrorKind::PermissionDenied), "{case}"),
            "corrupt" => {
                assert!(matches!(result, Err(JoinRunError::StateCorrupt { path: ref p, .. }) if p == path), "{case}");
                assert_eq!(fs.read(path).unwrap(), Some(b"not a state".to_vec()), "{case}");
            }
            "write" => assert!(matches!(result, Err(JoinRunError::StateWrite { path: ref p, ref source })
                if p == path && source.kind() == ErrorKind::PermissionDenied), "{case}"),
            _ => unreachable!(),
        }
    }
}
