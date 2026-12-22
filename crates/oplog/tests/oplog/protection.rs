// codechi:test zut
use crate::{apply::{movement, NAME}, support::StandIns};
use oplog::{apply_protected_in, ApplyOutcome, Op, OplogError, ProtectedRef};
use wuji_api::GitRefs;
use wuji_types::Oid;

pub fn policy() -> [ProtectedRef; 1] {
    [ProtectedRef { refname: NAME.into(), by: "release".into() }]
}

pub fn refused_moves(f: &StandIns) -> Vec<Op> {
    let root = f.commit(&[], "root");
    let tip = f.commit(std::slice::from_ref(&root), "tip");
    let side = f.commit(std::slice::from_ref(&root), "side");
    f.set_ref(NAME, &tip);
    [root, side, f.commit(&[], "other"), Oid::parse(&"0".repeat(40)).unwrap()]
        .iter().map(|target| movement(NAME, Some(&tip), target)).collect()
}

#[test]
fn protected_create_and_fast_forward_apply_while_unprotected_refs_can_rewind() {
    for case in ["create", "same", "advance", "unprotected"] {
        let f = StandIns::new();
        let root = f.commit(&[], "root");
        let tip = f.commit(std::slice::from_ref(&root), "tip");
        let (name, old, new) = match case {
            "create" => (NAME, None, &root),
            "same" => (NAME, Some(&root), &root),
            "advance" => (NAME, Some(&root), &tip),
            _ => ("refs/x", Some(&tip), &root),
        };
        if let Some(id) = old { f.set_ref(name, id); }
        let store = f.memory.store();
        let op = movement(name, old, new);
        let ApplyOutcome::Done(r) = apply_protected_in(&f.git, store, &op, &policy()).unwrap() else { panic!("{case}") };
        assert_eq!(f.git.read_ref(name).unwrap().as_ref(), Some(new), "{case}");
        let before = f.memory.log_bytes();
        let retry = movement(NAME, None, &Oid::parse(&"0".repeat(40)).unwrap());
        assert_eq!(apply_protected_in(&f.git, store, &retry, &policy()).unwrap(), ApplyOutcome::Repeated(r));
        assert_eq!(f.memory.log_bytes(), before);
        assert_eq!(f.git.labels().len(), 1);
    }
}

#[test]
fn protected_rewind_sideways_unrelated_and_delete_are_refused_before_any_intent() {
    let f = StandIns::new();
    for op in refused_moves(&f) {
        let err = apply_protected_in(&f.git, f.memory.store(), &op, &policy()).unwrap_err();
        let OplogError::Protected { refname, current, new, by } = err else { panic!("{err:?}") };
        assert_eq!(refname, NAME);
        assert_eq!(current, op.moves[0].old);
        assert_eq!(new, op.moves[0].new);
        assert_eq!(by, "release");
        assert_eq!(f.git.read_ref(NAME).unwrap(), current);
        assert_eq!(f.memory.log_bytes(), None);
    }
}
