// codechi:test zut
use super::cut_partner_side_tests::set_ref;
use super::replay_commit_tests::commit;
use crate::{release_partners_settling, JoinError, JoinRunError, Partner, Receipts, RequestBase};
use git_memory::GitMemory;
use oplog_memory::LogMemory;
use system_memory::Memory;
use wuji_api::GitRefs;
use wuji_types::{GitError, OplogError};

#[test]
fn release_partners_errors() {
    for case in ["root base", "missing request", "replay failure", "log refusal"] {
        let git = GitMemory::new("/repo");
        let zone = commit(&git, &[], "zone", &[]);
        let partner = commit(&git, &[&zone], "partner", &[("partner", "work")]);
        let merge = commit(&git, &[&zone, &partner], "merge", &[("partner", "work")]);
        let request = commit(&git, &[&merge], "request", &[("partner", "work"), ("own", "work")]);
        let base = RequestBase {
            base: if case == "root base" { zone.clone() } else { merge },
            partners: vec![Partner { zone: "other".into(), request: None, tip: partner }],
        };
        if case != "root base" && case != "missing request" {
            set_ref(&git, "refs/heads/request/one", &request);
        }
        let log = LogMemory::new(&git);
        let failure = GitError::refusal(vec![], "replay failed");
        if case == "replay failure" {
            git.fail_once("replay", failure.clone());
        } else if case == "log refusal" {
            log.fail_once("apply_with_values", OplogError::StepRefused { why: "release refused".into() });
        }
        let result = release_partners_settling(
            &git, &log, &Memory::new(), "join", "refs/heads/request/one", &base, "actor", &Receipts(&|_| false),
        );
        match case {
            "root base" => assert!(matches!(result, Err(JoinRunError::Replay(JoinError::RootCommit(id)))
                if id == zone), "{case}"),
            "missing request" => assert!(matches!(result, Err(JoinRunError::RequestMissing(ref name))
                if name == "refs/heads/request/one"), "{case}"),
            "replay failure" => assert!(matches!(result, Err(JoinRunError::Replay(JoinError::Git(e)))
                if e == failure), "{case}"),
            _ => {
                assert!(matches!(result, Err(JoinRunError::Oplog(OplogError::StepRefused { ref why }))
                    if why == "release refused"), "{case}");
                assert_eq!(git.read_ref("refs/heads/request/one").unwrap(), Some(request), "{case}");
            }
        }
    }
}
