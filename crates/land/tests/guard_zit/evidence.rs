// codechi:test zit
use git_memory::GitMemory;
use land::{read_guard_evidence, record_evidence};
use oplog_memory::LogMemory;
use wuji_api::GitObjects;
use wuji_types::{
    guard_decide_with_evidence, EvidenceRule, GuardHook, GuardVerdict, LandRefs, Oid, OriginEvidence, RefMove,
};

const Z: &str = "0000000000000000000000000000000000000000";
const UNKNOWN: &str = "dddddddddddddddddddddddddddddddddddddddd";

fn refs() -> LandRefs {
    LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() }
}

fn commits(git: &GitMemory) -> (Oid, Oid) {
    let blob = git.write_blob(b"base\n").unwrap();
    let tree = git.tree_of_files(&[("a.txt".into(), blob)]).unwrap();
    let base = git.commit_tree(&tree, &[], "base\n", None, None).unwrap();
    let blob = git.write_blob(b"child\n").unwrap();
    let tree = git.tree_of_files(&[("a.txt".into(), blob)]).unwrap();
    let child = git.commit_tree(&tree, std::slice::from_ref(&base), "child\n", None, None).unwrap();
    (base, child)
}

fn tx(state: &str) -> GuardHook {
    GuardHook::ReferenceTransaction { state: state.into() }
}

fn entry(old: Option<&Oid>, new: &Oid, backward: bool, names: &[&str]) -> OriginEvidence {
    OriginEvidence { old: old.cloned(), new: new.clone(), backward, names: names.iter().map(|n| n.to_string()).collect() }
}

#[test]
fn guard_accepts_read_alternative_evidence() {
    let git = GitMemory::new("/repo");
    let log = LogMemory::new(&git);
    let (base, child) = commits(&git);
    record_evidence(&git, &log, "g7-passed", &child, "zit@host", "", None).unwrap();
    let hook = tx("prepared");
    let input = format!("{base} {child} refs/heads/main\n");
    let evidence = read_guard_evidence(&git, &hook, &input, &refs()).unwrap();
    let moves = [RefMove { refname: "refs/heads/main".into(), old: Some(base), new: child }];
    for (item, missing) in [("ccjin-proven|g7-passed", None), ("ccjin-proven|approval", Some("one of ccjin-proven, approval"))] {
        let rule = EvidenceRule { land: vec![], publish: vec![item.into()] };
        let got = guard_decide_with_evidence(&hook, &input, &refs(), &[], Some(&moves), Some(&rule), &evidence);
        assert!(match (&got, missing) {
            (GuardVerdict::Allow, None) => true,
            (GuardVerdict::Refuse { why, .. }, Some(want)) => why.contains(want),
            _ => false,
        }, "{item}: got {got:?}, expected {missing:?}");
    }
}

#[test]
fn read_guard_evidence_cases() {
    let git = GitMemory::new("/repo");
    let log = LogMemory::new(&git);
    let (base, child) = commits(&git);
    record_evidence(&git, &log, "approval", &child, "zit@host", "", None).unwrap();
    let unknown = Oid::parse(UNKNOWN).unwrap();
    let push = GuardHook::PrePush { remote: "origin".into(), url: "/elsewhere".into(), push_urls: Some(vec![]) };
    let rows: Vec<(&str, GuardHook, String, Vec<OriginEvidence>)> = vec![
        ("forward", tx("prepared"), format!("{base} {child} refs/heads/main\n"), vec![entry(Some(&base), &child, false, &["approval"])]),
        ("backward", tx("prepared"), format!("{child} {base} refs/heads/main\n"), vec![entry(Some(&child), &base, true, &[])]),
        ("creation", tx("prepared"), format!("{Z} {child} refs/heads/main\n"), vec![entry(None, &child, false, &["approval"])]),
        ("push, remote oid unknown here", push, format!("refs/heads/main {child} refs/heads/main {UNKNOWN}\n"), vec![entry(Some(&unknown), &child, false, &["approval"])]),
        ("not origin", tx("prepared"), format!("{base} {child} refs/heads/feature\n"), vec![]),
        ("committed", tx("committed"), format!("{base} {child} refs/heads/main\n"), vec![]),
    ];
    for (name, hook, input, want) in rows {
        assert_eq!(read_guard_evidence(&git, &hook, &input, &refs()).unwrap(), want, "{name}");
    }
}
