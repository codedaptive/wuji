// codechi:test zut
use super::cut_partner_side_tests::set_ref;
use super::replay_commit_tests::commit;
use crate::{join_on_base_with_origin_settling, Partner, RequestBase};
use git_memory::GitMemory;
use oplog_memory::LogMemory;
use std::path::Path;
use system_memory::Memory;
use wuji_types::{GitError, JoinRunError, Receipts};

#[test]
fn join_on_base_errors() {
    for case in ["missing zone", "missing request", "recorded base read failure"] {
        let git = GitMemory::new("/repo");
        let zone = commit(&git, &[], "zone", &[]);
        let partner = commit(&git, &[&zone], "partner", &[("partner", "work")]);
        let base = RequestBase {
            base: zone.clone(),
            partners: vec![Partner { zone: "other".into(), request: None, tip: partner.clone() }],
        };
        if case != "missing zone" {
            set_ref(&git, "refs/heads/zone/join", &zone);
            set_ref(&git, "refs/heads/zone/other", &partner);
        }
        let failure = GitError::refusal(vec![], "base read failed");
        if case == "recorded base read failure" {
            set_ref(&git, "refs/heads/request/one", &zone);
            git.fail_once("commit_info", failure.clone());
        }
        let result = join_on_base_with_origin_settling(
            &git, &LogMemory::new(&git), &Memory::new(), Path::new("/repo"), "join",
            "refs/heads/request/one", &base, None, &[], "actor", &Receipts(&|_| false),
        );
        match case {
            "missing zone" => assert!(matches!(result, Err(JoinRunError::ZoneMissing(ref name))
                if name == "refs/heads/zone/join"), "{case}"),
            "missing request" => assert!(matches!(result, Err(JoinRunError::RequestMissing(ref name))
                if name == "refs/heads/request/one"), "{case}"),
            _ => assert!(matches!(result, Err(JoinRunError::Git(e)) if e == failure), "{case}"),
        }
    }
}
