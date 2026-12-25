// codechi:test zut
use super::cut_partner_side_tests::set_ref;
use super::replay_commit_tests::commit;
use crate::join_checkout_settling;
use git_memory::GitMemory;
use oplog_memory::LogMemory;
use std::path::{Path, PathBuf};
use system_memory::Memory;
use wuji_api::{FileSystem, GitObjects, GitRefs, LogOps};
use wuji_types::{recorded_base, BaseJoinAnswer, JoinAnswer, JoinRunError, Oid, OpBase, OpPhase, Receipts, RequestBase, Settled};

const PARENT: &str = "refs/heads/topic";
const BRANCH: &str = "refs/heads/topic-part";

fn join(git: &GitMemory, log: &LogMemory<'_, GitMemory>, base: &Oid) -> Result<Settled<BaseJoinAnswer>, JoinRunError> {
    let fs = Memory::new();
    fs.create_dir_all(Path::new("/repo/.git")).unwrap();
    join_checkout_settling(git, log, &fs, Path::new("/repo"), PARENT, BRANCH, base, "topic-part", &Receipts(&|_| false))
}

fn check_row(label: &str) {
    let git = GitMemory::new("/repo");
    let log = LogMemory::new(&git);
    let root = commit(&git, &[], "root", &[("file", "root")]);
    let base = commit(&git, &[&root], "base", &[("file", "base")]);
    let tip = commit(&git, &[&base], "own", &[("file", if label == "nothing to join" { "base" } else { "own" })]);
    let parent = match label {
        "parent at base" => base.clone(),
        "repeat" => tip.clone(),
        "conflict" => commit(&git, &[&base], "parent", &[("file", "parent")]),
        _ => commit(&git, &[&base], "parent", &[("file", "base"), ("other", "parent")]),
    };
    for (name, id) in [("refs/heads/main", &root), ("refs/heads/sibling", &base), (PARENT, &parent), (BRANCH, &tip)] {
        set_ref(&git, name, id);
    }
    let mut refs = git.list_refs("refs/").unwrap();
    let mut moved = None;
    match (label, join(&git, &log, &base).unwrap().answer) {
        ("parent at base", BaseJoinAnswer::Plain(JoinAnswer::FastForwarded { zone_ref, from, to })) => {
            assert_eq!((zone_ref.as_str(), from, &to), (PARENT, base.clone(), &tip));
            moved = Some((PARENT, to));
        }
        ("parent moved", BaseJoinAnswer::Rebased { request_ref, from, to, base }) => {
            assert_eq!((request_ref.as_str(), from), (BRANCH, tip));
            assert_eq!(base, RequestBase { base: parent.clone(), partners: vec![] });
            assert_eq!(git.commit_info(&to).unwrap().parents, vec![parent.clone()]);
            moved = Some((BRANCH, to));
        }
        ("conflict", BaseJoinAnswer::Plain(JoinAnswer::Conflicted { files, .. })) => {
            assert_eq!(files, vec![PathBuf::from("file")]);
        }
        ("repeat", BaseJoinAnswer::Plain(JoinAnswer::Joined { zone_ref, request_tip })) => {
            assert_eq!((zone_ref.as_str(), request_tip), (PARENT, tip));
        }
        ("nothing to join", BaseJoinAnswer::NothingToJoin { base: answered }) => {
            assert_eq!(answered, RequestBase { base: base.clone(), partners: vec![] });
        }
        (_, answer) => panic!("{label}: {answer:?}"),
    }
    let records = log.read_valued_log().unwrap().records;
    assert_eq!(records.len(), if moved.is_some() { 2 } else { 0 }, "{label}");
    for (index, record) in records.iter().enumerate() {
        if label == "parent moved" {
            assert_eq!(record.record.kind, "join-rebase");
            assert_eq!(record.record.phase, [OpPhase::Intent, OpPhase::Done][index]);
            assert_eq!(recorded_base(record), OpBase::Recorded {
                before: RequestBase { base: base.clone(), partners: vec![] },
                after: RequestBase { base: parent.clone(), partners: vec![] },
            }, "{label}");
        } else {
            assert!(record.values.is_empty(), "{label}");
        }
    }
    if let Some((name, to)) = moved {
        refs.iter_mut().find(|(_, refname)| refname == name).unwrap().0 = to;
    }
    assert_eq!(git.list_refs("refs/").unwrap(), refs, "{label}");
}

#[test]
fn join_checkout_rows() {
    let labels = ["parent at base", "parent moved", "conflict", "repeat", "nothing to join"];
    let failures: Vec<_> = labels.into_iter().filter(|label| std::panic::catch_unwind(|| check_row(label)).is_err()).collect();
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

#[test]
fn join_checkout_errors() {
    let mut failures = Vec::new();
    for (label, present) in [("missing parent", BRANCH), ("missing branch", PARENT)] {
        let git = GitMemory::new("/repo");
        let base = commit(&git, &[], "base", &[]);
        set_ref(&git, present, &base);
        let named = match join(&git, &LogMemory::new(&git), &base) {
            Err(JoinRunError::ZoneMissing(name)) => label == "missing parent" && name == "refs/heads/topic",
            Err(JoinRunError::RequestMissing(name)) => label == "missing branch" && name == "refs/heads/topic-part",
            _ => false,
        };
        if !named { failures.push(label); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
