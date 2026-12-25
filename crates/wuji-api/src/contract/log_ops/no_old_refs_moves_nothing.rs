use crate::contract::{commit, create_ref, LogOwner};
use crate::{GitHistory, GitObjects, GitRefs, LogOps};

pub fn no_old_refs_moves_nothing<O: LogOwner, G: GitRefs + GitObjects + GitHistory>(
    make: impl Fn() -> O, git: impl Fn(&O) -> &G,
) {
    let owner = make();
    let log = owner.log();
    let git = git(&owner);
    let names = ["refs/heads/topic", "refs/wuji/topic"];
    let tip = commit(git, &[], &[], "topic\n");
    for name in names {
        create_ref(git, name, &tip);
    }
    assert_eq!(log.move_old_refs("contract").unwrap(), None);
    for name in names {
        assert_eq!(git.read_ref(name).unwrap(), Some(tip.clone()));
    }
    assert!(log.read_op_log().unwrap().records.is_empty());
}
