// codechi:test zut
use crate::{apply::{movement, NAME}, support::StandIns};
use oplog::{apply_in, read_ref_value};
use wuji_types::OplogError;

#[test]
fn apply_refuses_a_name_outside_refs_before_writing_an_intent() {
    let f = StandIns::new();
    let tip = f.commit(&[], "tip");
    for name in ["", "heads/a", "refs/a\0b", "refs/heads/a..b", "refs/b.lock"] {
        let result = apply_in(&f.git, f.memory.store(), &movement(name, None, &tip));
        assert!(matches!(result, Err(OplogError::BadMove { refname, .. }) if refname == name), "{name}");
        assert_eq!(f.memory.log_bytes(), None);
        assert!(f.git.labels().is_empty());
    }
}

#[test]
fn full_name() {
    let f = StandIns::new();
    let tip = f.commit(&[], "tip");
    assert_eq!(read_ref_value(&f.git, NAME).unwrap(), None);
    f.set_ref(NAME, &tip);
    assert_eq!(read_ref_value(&f.git, NAME).unwrap(), Some(tip));
    assert!(matches!(read_ref_value(&f.git, "main"), Err(OplogError::Git(_))));
}
