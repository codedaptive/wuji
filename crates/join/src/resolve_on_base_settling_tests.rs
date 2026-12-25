// codechi:test zut
use super::cut_partner_side_tests::set_ref;
use super::replay_commit_tests::{commit, tree};
use super::restore_join_state_tests::recorded_op;
use crate::state_codec::decode_join_state::decode_join_state;
use crate::state_codec::encode_join_state::encode_join_state;
use crate::resolve_on_base_settling;
use git_memory::GitMemory;
use oplog_memory::LogMemory;
use std::io::{Error, ErrorKind};
use std::path::Path;
use system_memory::{Memory, Method};
use wuji_api::{FileSystem, GitRefs};
use wuji_types::{GitError, JoinRunError, Receipts};

#[test]
fn resolve_reports_ref_read_and_post_move_cleanup_failures() {
    for case in ["ref read", "cleanup after move"] {
        let git = GitMemory::new("/repo");
        let op = recorded_op(&git);
        let to = commit(&git, &[], "resolved", &[]);
        let state = if case == "cleanup after move" {
            let mut joined = decode_join_state(&op.values[0].1).unwrap();
            joined.rebased_to = Some(to.clone());
            joined.folder_tree = Some(tree(&git, &[("file", "resolved")]));
            encode_join_state(&joined).unwrap()
        } else {
            op.values[0].1.clone()
        };
        let fs = Memory::new();
        let path = Path::new("/repo/.git/wuji-join.json");
        fs.create_dir_all(path.parent().unwrap()).unwrap();
        fs.write_whole(path, state.as_bytes()).unwrap();
        if case == "ref read" {
            git.fail_once("read_ref", GitError::refusal(vec![], "request lookup failed"));
        } else {
            fs.fail_once(Method::RemoveFile, Error::from(ErrorKind::PermissionDenied));
        }
        let result = resolve_on_base_settling(
            &git, &LogMemory::new(&git), &fs, Path::new("/repo"), &to, "actor", &Receipts(&|_| false),
        );
        if case == "ref read" {
            assert!(matches!(result, Err(JoinRunError::Git(_))), "{case}");
        } else {
            assert!(matches!(result, Err(JoinRunError::StateRemove { path: ref p, ref source })
                if p == path && source.kind() == ErrorKind::PermissionDenied), "{case}");
            assert_eq!(git.read_ref("refs/heads/request/r1").unwrap(), Some(to), "{case}");
            assert_eq!(fs.read(path).unwrap(), Some(state.into_bytes()), "{case}");
        }
    }
}

#[test]
fn resolve_reports_resolution_entry_write_failure() {
    let git = GitMemory::new("/repo");
    let base = commit(&git, &[], "base", &[("file", "base")]);
    let onto = commit(&git, &[&base], "onto", &[("file", "ours")]);
    let tip = commit(&git, &[&base], "tip", &[("file", "theirs")]);
    let conflicted = tree(&git, &[("file", "ours")]);
    let resolved = tree(&git, &[("file", "resolved")]);
    set_ref(&git, "refs/heads/request/r1", &tip);

    let fs = Memory::new();
    let entry = Path::new(concat!(
        "/repo/.git/wuji/resolutions/",
        "8681f8b8f32615a16703053bc1eaffb3e5e720a5-",
        "424860eef4edb9f5a2dacbbd6dc8c2d2e7645035-",
        "228068dbe790983c15535164cd483eb77ade97e4",
    ));
    fs.create_dir_all(entry).unwrap();
    fs.write_whole(Path::new("/repo/file"), b"resolved").unwrap();
    let state = format!(
        "{{\"request_ref\":\"refs/heads/request/r1\",\"request_tip\":\"{tip}\",\"onto\":\"{onto}\",\"replayed_tip\":\"{onto}\",\"commit\":\"{tip}\",\"tree\":\"{conflicted}\",\"remaining\":[],\"files\":[\"file\"],\"all_files\":[\"file\"],\"files_written\":true,\"rebased_to\":null,\"folder_tree\":null}}"
    );
    fs.write_whole(Path::new("/repo/.git/wuji-join.json"), state.as_bytes()).unwrap();

    let result = resolve_on_base_settling(
        &git, &LogMemory::new(&git), &fs, Path::new("/repo"), &resolved, "actor", &Receipts(&|_| false),
    );
    assert!(matches!(result, Err(JoinRunError::StateWrite { ref path, ref source })
        if path == entry && source.kind() == ErrorKind::IsADirectory), "{result:?}");
}
