// codechi:test zut
use crate::seeded::{caller, line, movement};
use crate::support::StandIns;
use oplog::{check_restore_ref_names, restore_in};
use wuji_types::{OpPhase, OplogError};
use wuji_api::GitRefs;

#[test]
fn a_well_formed_full_name_passes() {
    let f = StandIns::new();
    assert!(check_restore_ref_names(&f.git, &["refs/heads/main".into()]).is_ok());
}

#[test]
fn the_first_refused_name_after_a_good_one_is_named() {
    let f = StandIns::new();
    for name in ["", "refs/heads/nu\0l", "heads/main", "refs/heads/a..b"] {
        let names = ["refs/heads/main".into(), name.into(), "refs/heads/c..d".into()];
        assert!(matches!(check_restore_ref_names(&f.git, &names),
            Err(OplogError::BadMove { refname, .. }) if refname == name), "{name:?}");
    }
}

#[test]
fn restore_refuses_a_refused_name_with_the_log_and_refs_unchanged() {
    let f = StandIns::new();
    let name = "refs/wuji/a";
    let log = line("target", OpPhase::Done, &[movement(name, None, &f.commit(&[], "new"))]);
    f.memory.set_log_bytes(log.as_bytes());
    let bad = "refs/heads/a..b";
    let result = restore_in(&f.git, f.memory.store(), "target", &[name.into(), bad.into()], &caller("restore"), &[]);
    assert!(matches!(result, Err(OplogError::BadMove { refname, .. }) if refname == bad));
    assert_eq!(f.memory.log_bytes(), Some(log.into_bytes()));
    assert_eq!(f.git.read_ref(name).unwrap(), None);
}
