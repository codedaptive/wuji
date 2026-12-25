// codechi:test zut
use super::cut_partner_side_tests::set_ref;
use super::replay_commit_tests::commit;
use wuji_types::{BaseJoinAnswer, BaseJoinWith, JoinAnswer, Oid, Partner, PartnerMerge, RequestBase, GitError, JoinRunError, Receipts, Settled};
use wuji_api::{FileSystem, GitObjects, GitRefs, GitRepo, LogOps};
use crate::join_on_base_with_origin_settling;
use git_memory::GitMemory;
use oplog_memory::LogMemory;
use std::path::Path;
use system_memory::Memory;

fn assert_nothing_moved(git: &GitMemory, log: &LogMemory<'_, GitMemory>, fs: &Memory, refs: Vec<(Oid, String)>, count: usize, snap: Oid, label: &str) {
    assert_eq!(git.list_refs("refs/").unwrap(), refs, "{label}");
    assert_eq!(log.read_valued_log().unwrap().records.len(), count, "{label}");
    assert_eq!(fs.read(&git.git_dir(Path::new("/repo")).unwrap().join("wuji-join.json")).unwrap(), None, "{label}");
    assert_eq!(git.read_ref("refs/wuji/snap/keep").unwrap(), Some(snap), "{label}");
}

#[test]
fn nothing_to_join_rows() {
    let mut failures = Vec::new();
    for label in ["a", "b", "b-dropped", "c-still", "c-moved", "keep", "no-commits-on-partners"] {
        let row = std::panic::catch_unwind(|| {
        let git = GitMemory::new("/repo");
        let fs = Memory::new();
        let log = LogMemory::new(&git);
        let root = commit(&git, &[], "root", &[("root", "root")]);
        let zone = commit(&git, &[&root], "zone", &[("root", "root"), ("zone", "zone")]);
        let partner = commit(&git, &[&root], "partner", &[("root", "root"), ("partner", "partner")]);
        let has_partner = matches!(label, "a" | "b" | "b-dropped" | "no-commits-on-partners");
        let base = if has_partner {
            set_ref(&git, "refs/heads/zone/other", &partner);
            let partners = vec![Partner { zone: "other".into(), request: None, tip: partner.clone() }];
            match crate::make_partner_merge_settling(&git, &zone, &partners, &Receipts(&|_| false)).unwrap().answer {
                PartnerMerge::Merged(base) => base,
                other => panic!("{label}: {other:?}"),
            }
        } else {
            RequestBase { base: zone.clone(), partners: vec![] }
        };
        let tree = git.commit_info(&base.base).unwrap().tree;
        let tip = if matches!(label, "keep" | "no-commits-on-partners") { base.base.clone() } else {
            git.commit_tree(&tree, &[base.base.clone()], "empty", None, None).unwrap()
        };
        let zone_tip = match label {
            "a" => commit(&git, &[&tip], "zone after request", &[("later", "zone")]),
            "b-dropped" => git.commit_tree(&tree, &[zone.clone(), partner.clone()], "zone includes partner", None, None).unwrap(),
            "c-moved" | "keep" => commit(&git, &[&zone], "zone moved", &[("zone", "moved")]),
            _ => zone.clone(),
        };
        set_ref(&git, "refs/heads/zone/join", &zone_tip);
        set_ref(&git, "refs/heads/request/one", &tip);
        set_ref(&git, "refs/wuji/snap/keep", &root);
        let before_refs = git.list_refs("refs/").unwrap();
        let before_log = log.read_valued_log().unwrap().records.len();
        let result = join_on_base_with_origin_settling(
            &git, &log, &fs, Path::new("/repo"), "join", "refs/heads/request/one",
            &base, None, &[], "actor", &Receipts(&|_| false),
        ).unwrap();
        let answer = if matches!(label, "a" | "keep") {
            BaseJoinAnswer::Plain(JoinAnswer::Joined { zone_ref: "refs/heads/zone/join".into(), request_tip: tip.clone() })
        } else if label == "no-commits-on-partners" {
            BaseJoinAnswer::ZoneJoined {
                zone_ref: "refs/heads/zone/join".into(),
                request_ref: "refs/heads/request/one".into(),
                from: zone_tip.clone(),
                request_from: base.base.clone(),
                to: zone_tip.clone(),
            }
        } else {
            BaseJoinAnswer::NothingToJoin { base: base.clone() }
        };
        if label == "no-commits-on-partners" {
            assert!(!matches!(&result.answer.answer, BaseJoinAnswer::NothingToJoin { .. }), "{label}");
        }
        assert_eq!(result, Settled { answer: BaseJoinWith { answer, as_zone: vec![] }, settled: vec![] }, "{label}");
        if label == "no-commits-on-partners" {
            assert_eq!(git.read_ref("refs/heads/request/one").unwrap(), Some(zone_tip), "{label}");
        } else {
            assert_nothing_moved(&git, &log, &fs, before_refs, before_log, root, label);
        }
        });
        if row.is_err() { failures.push(label); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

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
