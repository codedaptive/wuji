use crate::contract::{commit, create_ref, ref_op, LogOwner};
use crate::{GitHistory, GitObjects, GitRefs, LogOps};
use wuji_types::{OplogError, ProtectedRef};

pub fn protected_ref_moved_backward_is_refused<O: LogOwner, G: GitRefs + GitObjects + GitHistory>(
    make: impl Fn() -> O, git: impl Fn(&O) -> &G,
) {
    let owner = make();
    let log = owner.log();
    let git = git(&owner);
    let name = "refs/heads/topic";
    let parent = commit(git, &[], &[], "parent\n");
    let child = commit(git, &[], std::slice::from_ref(&parent), "child\n");
    create_ref(git, name, &child);
    let op = ref_op(&log, name, Some(child.clone()), parent);
    let guard = ProtectedRef { refname: name.into(), by: "contract".into() };
    assert!(matches!(log.apply_protected(&op, &[guard]), Err(OplogError::Protected { .. })));
    assert_eq!(git.read_ref(name).unwrap(), Some(child));
}
