// codechi:test zit
mod support;

use wuji_types::{AbsorbAnswer, JoinRunError, LockError, LockName, LockRecord, OpPhase, OplogError, RefMove};
use oplog_memory::LogMemory;
use support::*;
use wuji_api::{GitObjects, GitRefs, LogOps};

const BASE: &[u8] = b"one\ntwo\nthree\nfour\nfive\nsix\nseven\neight\nnine\nten\neleven\ntwelve\nthirteen\nfourteen\nfifteen\n";
const FIRST: &[u8] = b"one\ntwo\nfirst\nfour\nfive\nsix\nseven\neight\nnine\nten\neleven\ntwelve\nthirteen\nfourteen\nfifteen\n";
const SECOND: &[u8] = b"one\ntwo\nfirst\nfour\nfive\nsix\nseven\nsecond\nnine\nten\neleven\ntwelve\nthirteen\nfourteen\nfifteen\n";
const THIRD: &[u8] = b"one\ntwo\nfirst\nfour\nfive\nsix\nseven\nsecond\nnine\nten\neleven\ntwelve\nthird\nfourteen\nfifteen\n";
const MESSAGES: [&str; 3] = [
    "first change\n\nChange-Id: I1111111111111111111111111111111111111111\n",
    "second change\n\nChange-Id: I2222222222222222222222222222222222222222\n",
    "third change\n\nChange-Id: I3333333333333333333333333333333333333333\n",
];

#[test]
fn absorb_rewrites_three_commits_preserving_metadata_and_records_one_op() {
    let f = Fixture::new();
    let log = LogMemory::new(&f.git);
    let base = f.commit(&[("README", b"base\n")], &[], "zone base\n");
    let first = f.commit(&[("README", b"base\n"), ("a.txt", b"first\n")], &[&base], MESSAGES[0]);
    let second = f.commit(&[("README", b"base\n"), ("a.txt", b"first\n"), ("b.txt", b"second\n")], &[&first], MESSAGES[1]);
    let third = f.commit(&[("README", b"base\n"), ("a.txt", b"first\n"), ("b.txt", b"second\n"), ("c.txt", b"third\n")], &[&second], MESSAGES[2]);
    f.checkout(&base, &third);
    let tree = f.tree(&[("README", b"base\n"), ("a.txt", b"first fixed\n"), ("b.txt", b"second\n"), ("c.txt", b"third fixed\n")]);
    let before = log.read_op_log().unwrap().records;
    let answer = f.absorb(&log, &base, &tree, &["a.txt", "b.txt", "c.txt"]).unwrap();
    let AbsorbAnswer::Absorbed { from, to, folded, left } = answer else { panic!("expected Absorbed") };
    assert_eq!(from, third);
    assert!(left.is_empty());
    let rewritten_second = f.git.commit_info(&to).unwrap().parents[0].clone();
    let rewritten_first = f.git.commit_info(&rewritten_second).unwrap().parents[0].clone();
    assert_eq!(f.git.commit_info(&rewritten_first).unwrap().parents, vec![base.clone()]);
    assert_ne!(rewritten_first, first);
    assert_ne!(rewritten_second, second);
    assert_ne!(to, third);
    assert_eq!(folded.len(), 2);
    let first_fold = folded.iter().find(|fold| fold.path == "a.txt").unwrap();
    assert_eq!((first_fold.start, first_fold.count, &first_fold.commit, &first_fold.into), (1, 1, &first, &rewritten_first));
    let third_fold = folded.iter().find(|fold| fold.path == "c.txt").unwrap();
    assert_eq!((third_fold.start, third_fold.count, &third_fold.commit, &third_fold.into), (1, 1, &third, &to));
    for (original, rewritten, message) in [(&first, &rewritten_first, MESSAGES[0]), (&second, &rewritten_second, MESSAGES[1]), (&third, &to, MESSAGES[2])] {
        let old = f.git.commit_info(original).unwrap();
        let new = f.git.commit_info(rewritten).unwrap();
        assert_eq!(new.message, message);
        assert_eq!(new.author, old.author);
    }
    assert_eq!(f.git.commit_info(&to).unwrap().tree, tree);
    assert_eq!(f.git.read_ref(REQUEST_REF).unwrap(), Some(to.clone()));
    let records = log.read_op_log().unwrap().records;
    let done: Vec<_> = records[before.len()..].iter().filter(|r| r.phase == OpPhase::Done).collect();
    assert_eq!(done.len(), 1);
    assert_eq!(done[0].kind, "absorb");
    assert_eq!(done[0].moves, vec![RefMove { refname: REQUEST_REF.into(), old: Some(third), new: to }]);
}

#[test]
fn absorb_leaves_insertion_between_different_commit_origins() {
    let f = Fixture::new();
    let log = LogMemory::new(&f.git);
    let base = f.commit(&[(PATH, b"base a\nbase b\n")], &[], "base\n");
    let first = f.commit(&[(PATH, b"first\nbase b\n")], &[&base], "first\n");
    let tip = f.commit(&[(PATH, b"first\nsecond\n")], &[&first], "second\n");
    f.checkout(&base, &tip);
    let tree = f.tree(&[(PATH, b"first\ninserted\nsecond\n")]);
    let AbsorbAnswer::NothingToFold { left } = f.absorb(&log, &base, &tree, &[PATH]).unwrap() else { panic!("expected NothingToFold") };
    assert_eq!(left.len(), 1);
    assert_eq!((&*left[0].path, left[0].start, left[0].count, &*left[0].why),
        (PATH, Some(2), Some(1), "more than one commit of this request last touched these lines"));
    assert_eq!(f.git.read_ref(REQUEST_REF).unwrap(), Some(tip));
    assert!(log.read_op_log().unwrap().records.is_empty());
}

#[test]
fn absorb_leaves_conflicting_earlier_fix_but_folds_another() {
    let f = Fixture::new();
    let log = LogMemory::new(&f.git);
    let base = f.commit(&[(PATH, BASE)], &[], "base\n");
    let later_bytes: &[u8] = b"one\ntwo\nfirst\nlater\nfive\nsix\nseven\neight\nnine\nten\neleven\ntwelve\nlater other\nfourteen\nfifteen\n";
    let fixed: &[u8] = b"one\ntwo\nfirst fixed\nlater\nfive\nsix\nseven\neight\nnine\nten\neleven\ntwelve\nother fixed\nfourteen\nfifteen\n";
    let partially_fixed: &[u8] = b"one\ntwo\nfirst\nlater\nfive\nsix\nseven\neight\nnine\nten\neleven\ntwelve\nother fixed\nfourteen\nfifteen\n";
    let first = f.commit(&[(PATH, FIRST)], &[&base], "first\n");
    let tip = f.commit(&[(PATH, later_bytes)], &[&first], "later\n");
    f.checkout(&base, &tip);
    let tree = f.tree(&[(PATH, fixed)]);
    let AbsorbAnswer::Absorbed { from, to, folded, left } = f.absorb(&log, &base, &tree, &[PATH]).unwrap() else { panic!("expected Absorbed") };
    assert_eq!(from, tip);
    assert_eq!(left.len(), 1);
    assert_eq!((&*left[0].path, left[0].start, left[0].count, &*left[0].why),
        (PATH, Some(3), Some(1), format!("folding into {} conflicts with a later commit of this request", first.as_str()).as_str()));
    assert_eq!(folded.len(), 1);
    assert_eq!((&*folded[0].path, folded[0].start, folded[0].count, &folded[0].commit, &folded[0].into), (PATH, 13, 1, &tip, &to));
    assert_eq!(f.git.commit_info(&to).unwrap().tree, f.tree(&[(PATH, partially_fixed)]));
    assert_eq!(f.git.read_ref(REQUEST_REF).unwrap(), Some(to));
}

#[test]
fn absorb_refuses_an_own_merge_without_moving_refs_or_logging() {
    let f = Fixture::new();
    let log = LogMemory::new(&f.git);
    let base = f.commit(&[(PATH, BASE)], &[], "base\n");
    let first = f.commit(&[(PATH, FIRST)], &[&base], "first\n");
    let side = f.commit(&[(PATH, BASE)], &[&base], "side\n");
    let merge = f.commit(&[(PATH, FIRST)], &[&first, &side], "merge\n");
    let tip = f.commit(&[(PATH, SECOND)], &[&merge], "second\n");
    f.checkout(&base, &tip);
    let tree = f.tree(&[(PATH, b"one\ntwo\nfirst fixed\nfour\nfive\nsix\nseven\nsecond\nnine\nten\neleven\ntwelve\nthirteen\nfourteen\nfifteen\n")]);
    let AbsorbAnswer::OwnMerge { commit } = f.absorb(&log, &base, &tree, &[PATH]).unwrap() else { panic!("expected OwnMerge") };
    assert_eq!(commit, merge);
    assert_eq!(f.git.read_ref(REQUEST_REF).unwrap(), Some(tip));
    assert_eq!(f.git.read_ref(ZONE_REF).unwrap(), Some(base));
    assert!(log.read_op_log().unwrap().records.is_empty());
}

#[test]
fn absorb_checkout_folds_own_lines_and_leaves_lines_the_parent_holds() {
    let f = Fixture::new();
    let log = LogMemory::new(&f.git);
    let base = f.commit(&[(PATH, BASE)], &[], "base\n");
    let first = f.commit(&[(PATH, FIRST)], &[&base], "first\n");
    let second = f.commit(&[(PATH, SECOND)], &[&first], "second\n");
    let third = f.commit(&[(PATH, THIRD)], &[&second], "third\n");
    f.set_ref(PARENT_REF, &second);
    f.set_ref(BRANCH_REF, &third);
    let tree = f.tree(&[(PATH, b"one\ntwo\nfirst fixed\nfour\nfive\nsix\nseven\nsecond\nnine\nten\neleven\ntwelve\nthird fixed\nfourteen\nfifteen\n")]);
    let AbsorbAnswer::Absorbed { from, to, folded, left } = f.absorb_checkout(&log, &base, &tree, &[PATH]).unwrap() else { panic!("expected Absorbed") };
    assert_eq!(from, third);
    assert_ne!(to, third);
    assert_eq!(folded.len(), 1);
    assert_eq!((&*folded[0].path, folded[0].start, folded[0].count, &folded[0].commit, &folded[0].into), (PATH, 13, 1, &third, &to));
    assert_eq!(left.len(), 1);
    assert_eq!((&*left[0].path, left[0].start, left[0].count, &*left[0].why),
        (PATH, Some(3), Some(1), "the commit that last touched these lines is already in topic"));
    let partially_fixed = f.tree(&[(PATH, b"one\ntwo\nfirst\nfour\nfive\nsix\nseven\nsecond\nnine\nten\neleven\ntwelve\nthird fixed\nfourteen\nfifteen\n")]);
    assert_eq!(f.git.commit_info(&to).unwrap().tree, partially_fixed);
    assert_eq!(f.git.commit_info(&to).unwrap().parents, vec![second.clone()]);
    assert_eq!(f.git.read_ref(BRANCH_REF).unwrap(), Some(to.clone()));
    assert_eq!(f.git.read_ref(PARENT_REF).unwrap(), Some(second));
    assert_eq!(f.git.read_ref(ZONE_REF).unwrap(), None);
    let records = log.read_op_log().unwrap().records;
    let done: Vec<_> = records.iter().filter(|record| record.phase == OpPhase::Done).collect();
    assert_eq!(done.len(), 1);
    assert_eq!(done[0].kind, "absorb");
    assert_eq!(done[0].moves, vec![RefMove { refname: BRANCH_REF.into(), old: Some(third), new: to }]);
}

#[test]
fn absorb_checkout_refuses_a_missing_parent_or_branch_without_logging() {
    for (name, parent_present, branch_present) in [("parent", false, true), ("branch", true, false), ("both", false, false)] {
        let f = Fixture::new();
        let log = LogMemory::new(&f.git);
        let base = f.commit(&[(PATH, BASE)], &[], "base\n");
        let tip = f.commit(&[(PATH, FIRST)], &[&base], "first\n");
        let tree = f.tree(&[(PATH, FIRST)]);
        if parent_present { f.set_ref(PARENT_REF, &base); }
        if branch_present { f.set_ref(BRANCH_REF, &tip); }
        let answer = f.absorb_checkout(&log, &base, &tree, &[PATH]);
        match name {
            "branch" => assert!(matches!(answer, Err(JoinRunError::RequestMissing(ref missing)) if missing == BRANCH_REF), "{name}"),
            _ => assert!(matches!(answer, Err(JoinRunError::ZoneMissing(ref missing)) if missing == PARENT_REF), "{name}"),
        }
        assert_eq!(f.git.read_ref(PARENT_REF).unwrap(), parent_present.then_some(base), "{name}");
        assert_eq!(f.git.read_ref(BRANCH_REF).unwrap(), branch_present.then_some(tip), "{name}");
        assert_eq!(f.git.read_ref(ZONE_REF).unwrap(), None, "{name}");
        assert!(log.read_op_log().unwrap().records.is_empty(), "{name}");
    }
}

#[test]
fn absorb_does_not_fold_into_commits_already_in_zone() {
    let f = Fixture::new();
    let log = LogMemory::new(&f.git);
    let base = f.commit(&[(PATH, BASE)], &[], "base\n");
    let first = f.commit(&[(PATH, FIRST)], &[&base], "first\n");
    let second = f.commit(&[(PATH, SECOND)], &[&first], "second\n");
    let tip = f.commit(&[(PATH, THIRD)], &[&second], "third\n");
    f.checkout(&second, &tip);
    let tree = f.tree(&[(PATH, b"one\ntwo\nfirst fixed\nfour\nfive\nsix\nseven\nsecond\nnine\nten\neleven\ntwelve\nthird\nfourteen\nfifteen\n")]);
    let AbsorbAnswer::NothingToFold { left } = f.absorb(&log, &base, &tree, &[PATH]).unwrap() else { panic!("expected NothingToFold") };
    assert_eq!(left.len(), 1);
    assert_eq!((&*left[0].path, left[0].start, left[0].count, &*left[0].why),
        (PATH, Some(3), Some(1), "the commit that last touched these lines is already in the zone"));
    assert_eq!(f.git.read_ref(REQUEST_REF).unwrap(), Some(tip));
    assert_eq!(f.git.read_ref(ZONE_REF).unwrap(), Some(second));
}

#[test]
fn absorb_refuses_a_missing_request_or_zone_ref_without_logging() {
    for case in ["request", "zone"] {
        let f = Fixture::new();
        let log = LogMemory::new(&f.git);
        let base = f.commit(&[(PATH, b"base\n")], &[], "base\n");
        let tip = f.commit(&[(PATH, b"own\n")], &[&base], "own\n");
        if case == "zone" { f.set_ref(REQUEST_REF, &tip); } else { f.set_ref(ZONE_REF, &base); }
        let tree = f.tree(&[(PATH, b"fixed\n")]);
        match (case, f.absorb(&log, &base, &tree, &[PATH]).unwrap_err()) {
            ("request", JoinRunError::RequestMissing(name)) => assert_eq!(name, REQUEST_REF),
            ("zone", JoinRunError::ZoneMissing(name)) => assert_eq!(name, ZONE_REF),
            (_, other) => panic!("{case}: {other:?}"),
        }
        assert!(log.read_op_log().unwrap().records.is_empty(), "{case}");
    }
}

#[test]
fn absorb_refused_by_the_op_log_moves_no_ref_and_logs_nothing() {
    let f = Fixture::new();
    let log = LogMemory::new(&f.git);
    let base = f.commit(&[(PATH, b"base\n")], &[], "base\n");
    let tip = f.commit(&[(PATH, b"own\n")], &[&base], "own\n");
    f.checkout(&base, &tip);
    let tree = f.tree(&[(PATH, b"fixed\n")]);
    log.hold_lock(&LockName::Oplog, LockRecord { pid: 1, host: "other".into(), key: "other-op".into(), since: 0, start: None });
    let error = f.absorb(&log, &base, &tree, &[PATH]).unwrap_err();
    assert!(matches!(error, JoinRunError::Oplog(OplogError::Lock(LockError::Held { .. }))), "{error:?}");
    assert_eq!(f.git.read_ref(REQUEST_REF).unwrap(), Some(tip));
    assert_eq!(f.git.read_ref(ZONE_REF).unwrap(), Some(base));
    assert!(log.read_op_log().unwrap().records.is_empty());
}
