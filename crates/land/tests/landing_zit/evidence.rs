// codechi:test zit
use git_memory::GitMemory;
use join_memory::JoinMemory;
use land::{land_batch_checked_settling, record_evidence};
use oplog_memory::LogMemory;
use std::path::Path;
use system_memory::Memory;
use wuji_api::{FileSystem, GitObjects, GitRefs, LogOps};
use wuji_types::{BatchLandAnswer, ChangeId, EvidenceChecked, EvidenceRule, LandRefs, Oid, Receipts, RecordEvidenceAnswer, RefUpdate, Squash, UpdateRefsOutcome};

const ID: &str = "klmnopqrstuvwxyzklmnopqrstuvwxyz";

fn commit(git: &GitMemory, parent: Option<&Oid>, text: &str, message: &str) -> Oid {
    let blob = git.write_blob(text.as_bytes()).unwrap();
    let tree = git.tree_of_files(&[("a.txt".into(), blob)]).unwrap();
    git.commit_tree(&tree, &parent.cloned().into_iter().collect::<Vec<_>>(), message, None, None).unwrap()
}

fn land_batch_checked_settling_evidence(case: &str) {
        let git = GitMemory::new("/evidence");
        let fs = Memory::new();
        let log = LogMemory::new(&git);
        let join = JoinMemory::new(&git);
        let base = commit(&git, None, "base\n", "base\n");
        let tip = commit(&git, Some(&base), "squash\n", &format!("squash\n\nWuji-Change-Id: {ID}\nWuji-Zone: land\n"));
        let updates = ["main", "integration"].map(|name| RefUpdate {
            refname: format!("refs/heads/{name}"), old: None, new: base.clone(),
        });
        assert_eq!(git.update_refs(&updates).unwrap(), UpdateRefsOutcome::Updated);
        let refs = LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() };
        let squash = Squash { commit: tip.clone(), change_id: ChangeId::parse(ID).unwrap(), source: base.clone(), requests: vec![] };
        let rule = EvidenceRule { land: if case == "missing_then_recorded" { vec!["approval".into()] } else { vec![] }, publish: if case == "missing_then_recorded" { vec!["ccjin-proven".into()] } else { vec![] } };
        let receipts = Receipts(&|_: &Path| false);
        let before = log.read_op_log().unwrap().records;
        let result = land_batch_checked_settling(&git, &log, &join, &fs, &refs, &squash, "zit@host", if case == "no_rule" { None } else { Some(&rule) }, &receipts).unwrap().answer;
        if case != "empty_rule" {
            let expected = if case == "no_rule" { EvidenceChecked::NoRule } else {
                EvidenceChecked::EvidenceMissing { commit: tip.clone(), names: vec!["approval".into()] }
            };
            assert_eq!(result, expected, "{case}");
            assert_eq!(git.read_ref("refs/heads/integration").unwrap(), Some(base.clone()), "{case}");
            assert_eq!(fs.read(Path::new("/evidence/.git/wuji/landing.json")).unwrap(), None, "{case}");
            assert_eq!(log.read_op_log().unwrap().records, before, "{case}");
        }
        if case == "no_rule" { return; }
        let landed = if case == "missing_then_recorded" {
            assert!(matches!(record_evidence(&git, &log, "approval", &tip, "zit@host", "reviewed", None).unwrap(), RecordEvidenceAnswer::Recorded { .. }));
            land_batch_checked_settling(&git, &log, &join, &fs, &refs, &squash, "zit@host", Some(&rule), &receipts).unwrap().answer
        } else { result };
        assert_eq!(landed, EvidenceChecked::Done(BatchLandAnswer::Landed { integration: tip.clone() }), "{case}");
        assert_eq!(git.read_ref("refs/heads/integration").unwrap(), Some(tip.clone()), "{case}");
        let state = format!("{{\"change_id\":\"{ID}\",\"zone\":\"land\",\"squash\":\"{tip}\",\"origin_at_start\":\"{base}\",\"integration\":\"{tip}\"}}\n");
        assert_eq!(fs.read(Path::new("/evidence/.git/wuji/landing.json")).unwrap(), Some(state.into_bytes()), "{case}");
}

macro_rules! evidence_cases {
    ($($name:ident => $case:literal),+ $(,)?) => { $(
        #[test]
        fn $name() { land_batch_checked_settling_evidence($case); }
    )+ };
}

evidence_cases! {
    missing_then_recorded => "missing_then_recorded",
    no_rule => "no_rule",
    empty_rule => "empty_rule",
}
