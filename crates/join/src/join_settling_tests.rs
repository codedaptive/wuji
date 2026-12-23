// codechi:test zut
use super::cut_partner_side_tests::set_ref;
use super::replay_commit_tests::commit;
use crate::{join_settling, JoinRunError, Receipts};
use git_memory::GitMemory;
use oplog_memory::LogMemory;
use std::{io::{Error, ErrorKind}, path::Path};
use system_memory::{Memory, Method};
use wuji_api::FileSystem;
use wuji_types::GitError;

#[test]
fn join_settling_errors() {
    for case in ["fork failure", "pause write failure"] {
        let git = GitMemory::new("/repo");
        let root = commit(&git, &[], "root", &[("file", "base")]);
        let zone = commit(&git, &[&root], "zone", &[("file", "zone")]);
        let request = commit(&git, &[&root], "request", &[("file", "request")]);
        set_ref(&git, "refs/heads/zone/join", &zone);
        set_ref(&git, "refs/heads/req/join/one", &request);
        let fs = Memory::new();
        fs.create_dir_all(Path::new("/repo/.git")).unwrap();
        let failure = GitError::refusal(vec![], "fork failed");
        if case == "fork failure" {
            git.fail_once("merge_base", failure.clone());
        } else {
            fs.fail_once(Method::WriteWhole, Error::from(ErrorKind::PermissionDenied));
        }
        let result = join_settling(
            &git, &LogMemory::new(&git), &fs, Path::new("/repo"), "join",
            "refs/heads/req/join/one", "actor", &Receipts(&|_| false),
        );
        match case {
            "fork failure" => assert!(matches!(result, Err(JoinRunError::Git(e)) if e == failure), "{case}"),
            _ => assert!(matches!(result, Err(JoinRunError::StateWrite { ref path, ref source })
                if path.ends_with("wuji-join.json") && source.kind() == ErrorKind::PermissionDenied), "{case}"),
        }
    }
}
