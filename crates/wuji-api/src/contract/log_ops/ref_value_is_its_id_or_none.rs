use crate::contract::{commit, create_ref, LogOwner};
use crate::{GitHistory, GitObjects, GitRefs, LogOps};

pub fn ref_value_is_its_id_or_none<O: LogOwner, G: GitRefs + GitObjects + GitHistory>(
    make: impl Fn() -> O, git: impl Fn(&O) -> &G,
) {
    let owner = make();
    let log = owner.log();
    let git = git(&owner);
    let tip = commit(git, &[], &[], "topic\n");
    create_ref(git, "refs/heads/topic", &tip);
    assert_eq!(log.read_ref_value("refs/heads/topic").unwrap(), Some(tip));
    assert_eq!(log.read_ref_value("refs/heads/absent").unwrap(), None);
}
