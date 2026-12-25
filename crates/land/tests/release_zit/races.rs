use crate::fixture::{commit, fixture, pinned, set, CANDIDATE, DEVELOP, POLICY};
use land::{add_release, ReleaseOutcome};
use oplog_memory::LogMemory;
use wuji_api::GitRefs;

fn one_change(kind: &str) {
    let f = fixture(Some(POLICY));
    let log = LogMemory::new(&f.local);
    let ahead = commit(&f.local, None, &[f.base.clone()], "ahead");
    if kind != "appears" { set(&f.local, DEVELOP, &f.base); }
    let after = match kind {
        "appears" => Some(f.base.clone()),
        "moves" => Some(ahead.clone()),
        "deleted" => None,
        _ => panic!("bad case"),
    };
    f.local.move_ref_before("update_refs", 0, DEVELOP, after);
    let answer = add_release(&f.local, &log, &f.refs, &pinned(&f.base, &f.base, &f.policy)).unwrap();
    assert_eq!(answer.outcome, ReleaseOutcome::Opened);
    assert_eq!(f.local.read_ref(DEVELOP).unwrap(), Some(if kind == "moves" { ahead } else { f.base.clone() }));
    assert_eq!(f.local.read_ref(CANDIDATE).unwrap(), Some(f.base.clone()));
    assert_eq!(f.origin.read_ref(DEVELOP).unwrap(), Some(f.base));
}

macro_rules! race {
    ($name:ident, $kind:literal) => { #[test] fn $name() { one_change($kind); } };
}
race!(branch_appears_between_read_and_write, "appears");
race!(branch_moves_between_read_and_write, "moves");
race!(branch_is_deleted_between_read_and_write, "deleted");

#[test]
fn three_stale_rounds_name_the_changing_branch() {
    let f = fixture(Some(POLICY));
    let log = LogMemory::new(&f.local);
    let ahead = commit(&f.local, None, &[f.base.clone()], "ahead");
    f.local.move_ref_before("update_refs", 0, DEVELOP, Some(f.base.clone()));
    f.local.move_ref_before("update_refs", 0, DEVELOP, Some(ahead));
    f.local.move_ref_before("update_refs", 0, DEVELOP, None);
    let answer = add_release(&f.local, &log, &f.refs, &pinned(&f.base, &f.base, &f.policy)).unwrap();
    assert_eq!(answer.outcome, ReleaseOutcome::KeptChanging { branches: vec![DEVELOP.into()] });
    assert_eq!(f.origin.read_ref(DEVELOP).unwrap(), None);
    assert_eq!(f.backup.read_ref(CANDIDATE).unwrap(), None);
}
