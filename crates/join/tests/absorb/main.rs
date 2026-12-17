// codechi:test rit
//! Absorb through the public interface with real commits, refs and caller-held locks.
mod support;

use join::AbsorbAnswer;
use oplog::{OpPhase, RefMove};
use support::*;

const BASE: &[u8] = b"one\ntwo\nthree\nfour\nfive\nsix\nseven\neight\nnine\nten\neleven\ntwelve\nthirteen\nfourteen\nfifteen\n";
const FIRST: &[u8] = b"one\ntwo\nfirst\nfour\nfive\nsix\nseven\neight\nnine\nten\neleven\ntwelve\nthirteen\nfourteen\nfifteen\n";
const SECOND: &[u8] = b"one\ntwo\nfirst\nfour\nfive\nsix\nseven\nsecond\nnine\nten\neleven\ntwelve\nthirteen\nfourteen\nfifteen\n";
const THIRD: &[u8] = b"one\ntwo\nfirst\nfour\nfive\nsix\nseven\nsecond\nnine\nten\neleven\ntwelve\nthird\nfourteen\nfifteen\n";
const FIXED: &[u8] = b"one\ntwo\nfirst fixed\nfour\nfive\nsix\nseven\nsecond\nnine\nten\neleven\ntwelve\nthird fixed\nfourteen\nfifteen\n";
const MESSAGES: [&str; 3] = [
    "first change\n\nChange-Id: I1111111111111111111111111111111111111111\n",
    "second change\n\nChange-Id: I2222222222222222222222222222222222222222\n",
    "third change\n\nChange-Id: I3333333333333333333333333333333333333333\n",
];

#[test]
fn absorb_rewrites_three_commits_preserving_metadata_and_records_one_op() {
    let f = Fixture::new();
    let base = f.commit(BASE, "100644", None, "zone base\n");
    let first = f.commit(FIRST, "100644", Some(&base), MESSAGES[0]);
    let second = f.commit(SECOND, "100644", Some(&first), MESSAGES[1]);
    let third = f.commit(THIRD, "100644", Some(&second), MESSAGES[2]);
    f.checkout(&base, &third);
    let tree = f.tree(FIXED, "100644");
    let before = oplog::read_op_log(&f.repo.path.join(".git")).unwrap().records;
    let AbsorbAnswer::Absorbed { from, to, folded, left } = f.absorb(&base, &tree) else { panic!("expected Absorbed") };
    assert_eq!(from, third);
    assert!(left.is_empty());
    let rewritten_second = f.git.commit_info(&to).unwrap().parents[0].clone();
    let rewritten_first = f.git.commit_info(&rewritten_second).unwrap().parents[0].clone();
    assert_eq!(f.git.commit_info(&rewritten_first).unwrap().parents, vec![base.clone()]);
    assert_ne!(rewritten_first, first);
    assert_ne!(rewritten_second, second);
    assert_ne!(to, third);
    assert_eq!(folded.len(), 2);
    let first_fold = folded.iter().find(|fold| fold.start == 3).unwrap();
    assert_eq!((&first_fold.path, first_fold.count, &first_fold.commit, &first_fold.into), (&PATH.to_string(), 1, &first, &rewritten_first));
    let third_fold = folded.iter().find(|fold| fold.start == 13).unwrap();
    assert_eq!((&third_fold.path, third_fold.count, &third_fold.commit, &third_fold.into), (&PATH.to_string(), 1, &third, &to));
    for (original, rewritten, message) in [(&first, &rewritten_first, MESSAGES[0]), (&second, &rewritten_second, MESSAGES[1]), (&third, &to, MESSAGES[2])] {
        let old = f.run(&["cat-file", "-p", original.as_str()], None, false);
        let new = f.run(&["cat-file", "-p", rewritten.as_str()], None, false);
        assert_eq!(new.split_once("\n\n").unwrap().1, message);
        assert_eq!(new.lines().find(|line| line.starts_with("author ")), old.lines().find(|line| line.starts_with("author ")));
    }
    assert_eq!(f.git.commit_info(&to).unwrap().tree, tree);
    assert_eq!(f.git.read_ref(REQUEST_REF).unwrap(), Some(to.clone()));
    let records = oplog::read_op_log(&f.repo.path.join(".git")).unwrap().records;
    let done: Vec<_> = records[before.len()..].iter().filter(|r| r.phase == OpPhase::Done).collect();
    assert_eq!(done.len(), 1);
    assert_eq!(done[0].kind, "absorb");
    assert_eq!(done[0].moves, vec![RefMove { refname: REQUEST_REF.into(), old: Some(third), new: to }]);
}

#[test]
fn absorb_leaves_insertion_between_different_commit_origins() {
    let f = Fixture::new();
    let base = f.commit(b"base a\nbase b\n", "100644", None, "base\n");
    let first = f.commit(b"first\nbase b\n", "100644", Some(&base), "first\n");
    let tip = f.commit(b"first\nsecond\n", "100644", Some(&first), "second\n");
    f.checkout(&base, &tip);
    let tree = f.tree(b"first\ninserted\nsecond\n", "100644");
    let AbsorbAnswer::NothingToFold { left } = f.absorb(&base, &tree) else { panic!("expected NothingToFold") };
    assert_eq!(left.len(), 1);
    assert_eq!((&*left[0].path, left[0].start, left[0].count, &*left[0].why),
        (PATH, Some(2), Some(1), "more than one commit of this request last touched these lines"));
    assert_eq!(f.git.read_ref(REQUEST_REF).unwrap(), Some(tip));
}

#[test]
fn absorb_preserves_executable_mode() {
    let f = Fixture::new();
    let base = f.commit(b"base\n", "100755", None, "base\n");
    let tip = f.commit(b"own\n", "100755", Some(&base), "own\n");
    f.checkout(&base, &tip);
    let tree = f.tree(b"fixed\n", "100755");
    let AbsorbAnswer::Absorbed { from, to, folded, left } = f.absorb(&base, &tree) else { panic!("expected Absorbed") };
    assert_eq!(from, tip);
    assert!(left.is_empty());
    assert_eq!(folded.len(), 1);
    assert_eq!((&*folded[0].path, folded[0].start, folded[0].count, &folded[0].commit, &folded[0].into), (PATH, 1, 1, &tip, &to));
    assert_eq!(f.git.commit_info(&to).unwrap().tree, tree);
    assert_eq!(f.git.read_ref(REQUEST_REF).unwrap(), Some(to.clone()));
    let entry = f.run(&["ls-tree", to.as_str(), PATH], None, false);
    assert!(entry.starts_with("100755 blob "), "{entry}");
    assert!(entry.ends_with("\tstory\n"), "{entry}");
}

#[test]
fn absorb_leaves_conflicting_earlier_fix_but_folds_another() {
    let f = Fixture::new();
    let base = f.commit(BASE, "100644", None, "base\n");
    let first_bytes = b"one\ntwo\nfirst\nfour\nfive\nsix\nseven\neight\nnine\nten\neleven\ntwelve\nthirteen\nfourteen\nfifteen\n";
    let later_bytes = b"one\ntwo\nfirst\nlater\nfive\nsix\nseven\neight\nnine\nten\neleven\ntwelve\nlater other\nfourteen\nfifteen\n";
    let fixed = b"one\ntwo\nfirst fixed\nlater\nfive\nsix\nseven\neight\nnine\nten\neleven\ntwelve\nother fixed\nfourteen\nfifteen\n";
    let partially_fixed = b"one\ntwo\nfirst\nlater\nfive\nsix\nseven\neight\nnine\nten\neleven\ntwelve\nother fixed\nfourteen\nfifteen\n";
    let first = f.commit(first_bytes, "100644", Some(&base), "first\n");
    let tip = f.commit(later_bytes, "100644", Some(&first), "later\n");
    f.checkout(&base, &tip);
    let tree = f.tree(fixed, "100644");
    let rewritten_first = f.tree(b"one\ntwo\nfirst fixed\nfour\nfive\nsix\nseven\neight\nnine\nten\neleven\ntwelve\nthirteen\nfourteen\nfifteen\n", "100644");
    let blob = |rev: &gitio::Oid| f.oid(&["rev-parse", &format!("{rev}:{PATH}")], None, false);
    let store = f.repo.path.join(".git/wuji/resolutions");
    std::fs::create_dir_all(&store).unwrap();
    std::fs::write(store.join(format!("{}-{}-{}", blob(&first), blob(&rewritten_first), blob(&tip))), format!("{}\n", blob(&tree))).unwrap();
    let AbsorbAnswer::Absorbed { from, to, folded, left } = f.absorb(&base, &tree) else { panic!("expected Absorbed") };
    assert_eq!(from, tip);
    assert_eq!(left.len(), 1);
    assert_eq!((&*left[0].path, left[0].start, left[0].count, &*left[0].why),
        (PATH, Some(3), Some(1), format!("folding into {} conflicts with a later commit of this request", first.as_str()).as_str()));
    assert_eq!(folded.len(), 1);
    assert_eq!((&*folded[0].path, folded[0].start, folded[0].count, &folded[0].commit, &folded[0].into), (PATH, 13, 1, &tip, &to));
    assert_eq!(f.git.commit_info(&to).unwrap().tree, f.tree(partially_fixed, "100644"));
    assert_eq!(f.git.read_ref(REQUEST_REF).unwrap(), Some(to));
}

#[test]
fn absorb_refuses_an_own_merge_without_moving_refs_or_logging() {
    let f = Fixture::new();
    let base = f.commit(BASE, "100644", None, "base\n");
    let first = f.commit(FIRST, "100644", Some(&base), "first\n");
    let side = f.commit(BASE, "100644", Some(&base), "side\n");
    let merge = f.merge(FIRST, &first, &side);
    let tip = f.commit(SECOND, "100644", Some(&merge), "second\n");
    f.checkout(&base, &tip);
    let tree = f.tree(b"one\ntwo\nfirst fixed\nfour\nfive\nsix\nseven\nsecond\nnine\nten\neleven\ntwelve\nthirteen\nfourteen\nfifteen\n", "100644");
    let before = oplog::read_op_log(&f.repo.path.join(".git")).unwrap().records;
    let AbsorbAnswer::OwnMerge { commit } = f.absorb(&base, &tree) else { panic!("expected OwnMerge") };
    assert_eq!(commit, merge);
    assert_eq!(f.git.read_ref(REQUEST_REF).unwrap(), Some(tip));
    assert_eq!(f.git.read_ref(ZONE_REF).unwrap(), Some(base));
    let after = oplog::read_op_log(&f.repo.path.join(".git")).unwrap().records;
    assert_eq!(after.iter().filter(|record| record.kind == "absorb").count(),
        before.iter().filter(|record| record.kind == "absorb").count());
}

#[test]
fn absorb_does_not_fold_into_commits_already_in_zone() {
    let f = Fixture::new();
    let base = f.commit(BASE, "100644", None, "base\n");
    let first = f.commit(FIRST, "100644", Some(&base), "first\n");
    let second = f.commit(SECOND, "100644", Some(&first), "second\n");
    let tip = f.commit(THIRD, "100644", Some(&second), "third\n");
    f.checkout(&second, &tip);
    let fixed = b"one\ntwo\nfirst fixed\nfour\nfive\nsix\nseven\nsecond\nnine\nten\neleven\ntwelve\nthird\nfourteen\nfifteen\n";
    let tree = f.tree(fixed, "100644");
    let AbsorbAnswer::NothingToFold { left } = f.absorb(&base, &tree) else { panic!("expected NothingToFold") };
    assert_eq!(left.len(), 1);
    assert_eq!((&*left[0].path, left[0].start, left[0].count, &*left[0].why),
        (PATH, Some(3), Some(1), "the commit that last touched these lines is already in the zone"));
    assert_eq!(f.git.read_ref(REQUEST_REF).unwrap(), Some(tip));
    assert_eq!(f.git.read_ref(ZONE_REF).unwrap(), Some(second));
}
