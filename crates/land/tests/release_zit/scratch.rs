use crate::fixture::{commit, feature, fixture, set, CANDIDATE, DEVELOP, POLICY};
use land::{add_release, ReleaseOutcome};
use oplog_memory::LogMemory;
use wuji_api::GitRefs;
use wuji_types::Op;

#[test]
fn own_fetch_is_removed_and_other_runs_keep_scratch_with_or_without_an_intent() {
    let f = fixture(Some(POLICY));
    let log = LogMemory::new(&f.local);
    let others = [
        ("refs/wuji/release-scratch/between/origin/develop-3.3.x", &f.base),
        ("refs/wuji/release-scratch/between/origin/candidate-3.3.x", &f.policy),
        ("refs/wuji/release-scratch/pushing/origin/develop-3.3.x", &f.policy),
        ("refs/wuji/release-scratch/pushing/origin/candidate-3.3.x", &f.base),
    ];
    for (name, id) in others {
        set(&f.local, name, id);
    }
    let op = Op {
        op_id: "pushing".into(), key: "other-key".into(), kind: "add-release".into(),
        actor: "other".into(), reason: "open".into(), at: 1, moves: vec![],
    };
    log.set_open_intent(&op, &[]);
    let develop = commit(&f.origin, None, std::slice::from_ref(&f.base), "remote develop");
    let candidate = commit(&f.origin, None, std::slice::from_ref(&f.base), "remote candidate");
    set(&f.origin, DEVELOP, &develop);
    set(&f.origin, CANDIDATE, &candidate);
    let answer = add_release(&f.local, &log, &f.refs, &feature()).unwrap();
    assert_eq!(answer.outcome, ReleaseOutcome::Opened);
    for (name, id) in others {
        assert_eq!(f.local.read_ref(name).unwrap().as_ref(), Some(id), "{name}");
    }
    assert!(f.local.list_refs(&format!("refs/wuji/release-scratch/{}/", answer.op_id)).unwrap().is_empty());
    assert_eq!(f.local.read_ref(DEVELOP).unwrap(), Some(develop));
    assert_eq!(f.backup.read_ref(CANDIDATE).unwrap(), Some(candidate));
}
