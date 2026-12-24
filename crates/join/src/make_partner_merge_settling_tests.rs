// codechi:test zut
use super::replay_commit_tests::commit;
use crate::{make_partner_merge_settling, JoinError, Partner, PartnerMerge, Receipts, RequestBase};
use git_memory::GitMemory;
use wuji_types::{GitError, Oid};

#[test]
fn make_partner_merge_cases() {
    for case in ["missing zone", "empty partners", "ancestry failure", "commit failure"] {
        let git = GitMemory::new("repo");
        let zone = commit(&git, &[], "zone", &[]);
        let partner_tip = commit(&git, &[&zone], "partner", &[("partner", "work")]);
        let partner = Partner { zone: "other".into(), request: None, tip: partner_tip };
        let missing = Oid::parse("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").unwrap();
        let error = GitError::refusal(vec![], "injected failure");
        let (onto, partners) = match case {
            "missing zone" => {
                git.fail_once("is_ancestor", error.clone());
                (&missing, vec![partner])
            }
            "empty partners" => (&zone, vec![]),
            "ancestry failure" => {
                git.fail_once("is_ancestor", error.clone());
                (&zone, vec![partner])
            }
            "commit failure" => {
                git.fail_once("commit_tree", error.clone());
                (&zone, vec![partner])
            }
            _ => unreachable!(),
        };
        let result = make_partner_merge_settling(&git, onto, &partners, &Receipts(&|_| false));
        match case {
            "missing zone" => assert_eq!(result.unwrap_err(), JoinError::OntoMissing(missing), "{case}"),
            "empty partners" => {
                let result = result.unwrap();
                assert_eq!(result.answer, PartnerMerge::Merged(RequestBase { base: zone, partners: vec![] }), "{case}");
                assert!(result.settled.is_empty(), "{case}");
            }
            _ => assert_eq!(result.unwrap_err(), JoinError::Git(error), "{case}"),
        }
    }
}
