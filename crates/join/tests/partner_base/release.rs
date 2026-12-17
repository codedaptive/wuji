// codechi:test rit
use super::support::*;
use join::{RecordedBase, ReleaseAnswer, RequestBase};
use oplog::{OpPhase, RefMove};
use std::{fs, path::PathBuf};

#[derive(Clone, Copy)]
enum ReleaseCase { Own, Empty, Conflict, NoPartners }

fn release_case(case: ReleaseCase) {
    let f = Fixture::new();
    let root = f.commit(&[("shared", b"base\n")], None, "root\n");
    let z = f.commit(&[("shared", b"base\n"), ("zone", b"z\n")], Some(&root), "zone\n");
    let p1 = f.commit(&[("shared", b"base\n"), ("partner", b"partner\n")], Some(&root), "partner\n");
    f.update(P1_REF, &p1);
    let base = if matches!(case, ReleaseCase::NoPartners) {
        RequestBase { base: z.clone(), partners: vec![] }
    } else { f.merge(&z, &[partner("p1", &p1)]) };
    let request = match case {
        ReleaseCase::Own => {
            let first = f.commit(&[("shared", b"base\n"), ("zone", b"z\n"), ("partner", b"partner\n"), ("own1", b"one\n")], Some(&base.base), OWN_MESSAGE);
            f.commit(&[("shared", b"base\n"), ("zone", b"z\n"), ("partner", b"partner\n"), ("own1", b"one\n"), ("own2", b"two\n")], Some(&first), OWN_MESSAGE)
        }
        ReleaseCase::Conflict => f.commit(&[("shared", b"base\n"), ("zone", b"z\n"), ("partner", b"own edit\n")], Some(&base.base), OWN_MESSAGE),
        ReleaseCase::Empty | ReleaseCase::NoPartners => base.base.clone(),
    };
    let advanced_zone = f.commit(&[("shared", b"base\n"), ("zone", b"z\n"), ("later", b"later\n")], Some(&z), "later\n");
    f.checkout_real(&advanced_zone, &request);
    let refs = f.refs();
    let log_path = f.repo.path.join(".git/wuji/oplog.jsonl");
    let log_before = fs::read(&log_path).ok();
    let records_before = oplog::read_valued_log(&f.repo.path.join(".git")).unwrap().records.len();
    let answer = f.release(&base);
    match case {
        ReleaseCase::Conflict => {
            assert!(matches!(answer, ReleaseAnswer::Conflicted { files } if files == vec![PathBuf::from("partner")]));
            assert_eq!(f.refs(), refs);
            assert!(!f.state_exists());
            assert_eq!(fs::read(log_path).ok(), log_before);
        }
        ReleaseCase::NoPartners => {
            assert!(matches!(answer, ReleaseAnswer::NotOnPartners));
            assert_eq!(f.refs(), refs);
            assert_eq!(fs::read(log_path).ok(), log_before);
        }
        ReleaseCase::Own | ReleaseCase::Empty => {
            let ReleaseAnswer::Released { from, to, base: after } = answer else { panic!("expected release") };
            assert_eq!(from, request);
            assert_eq!(after, RequestBase { base: z.clone(), partners: vec![] });
            assert_eq!(f.git.read_ref(REAL_REQUEST_REF).unwrap(), Some(to.clone()));
            assert_eq!(f.git.read_ref(ZONE_REF).unwrap(), Some(advanced_zone));
            if matches!(case, ReleaseCase::Empty) {
                assert_eq!(to, z);
            } else {
                let last = f.git.commit_info(&to).unwrap();
                assert_eq!(last.tree, f.tree(&[("shared", b"base\n"), ("zone", b"z\n"), ("own1", b"one\n"), ("own2", b"two\n")]));
                assert_eq!(last.parents.len(), 1);
                let first = f.git.commit_info(&last.parents[0]).unwrap();
                assert_eq!(first.parents, vec![z]);
                assert_eq!(first.tree, f.tree(&[("shared", b"base\n"), ("zone", b"z\n"), ("own1", b"one\n")]));
            }
            let records = oplog::read_valued_log(&f.repo.path.join(".git")).unwrap().records;
            let done: Vec<_> = records[records_before..].iter().filter(|op| op.record.phase == OpPhase::Done).collect();
            assert_eq!(done.len(), 1);
            assert_eq!(done[0].record.kind, "join-rebase");
            assert_eq!(done[0].record.moves, vec![RefMove { refname: REAL_REQUEST_REF.into(), old: Some(from), new: to }]);
            assert_eq!(join::recorded_base(done[0]), RecordedBase::Recorded { before: base, after });
        }
    }
}

macro_rules! release_rows {
    ($($name:ident: $case:ident),+ $(,)?) => { $(#[test] fn $name() { release_case(ReleaseCase::$case); })+ };
}
release_rows! {
    release_with_own_commits: Own,
    release_without_own_commits: Empty,
    conflicted_release_moves_nothing: Conflict,
    release_without_partners_moves_nothing: NoPartners,
}
