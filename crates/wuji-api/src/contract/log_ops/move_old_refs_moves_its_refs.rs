use crate::contract::{commit, create_ref, LogOwner};
use crate::{GitHistory, GitObjects, GitRefs, LogOps};
use wuji_types::{
    ApplyOutcome, NEW_BACKUP_REFS, NEW_REFS, OLD_BACKUP_REFS, OLD_REFS, RENAME_REFS_KIND,
};

pub fn move_old_refs_moves_its_refs<O: LogOwner, G: GitRefs + GitObjects + GitHistory>(
    make: impl Fn() -> O, git: impl Fn(&O) -> &G,
) {
    let owner = make();
    let log = owner.log();
    let git = git(&owner);
    let a = commit(git, &[], &[], "a\n");
    let b = commit(git, &[], &[], "b\n");
    let old = format!("{OLD_REFS}heads/topic");
    let old_backup = format!("{OLD_BACKUP_REFS}heads/backup");
    create_ref(git, &old, &a);
    create_ref(git, &old_backup, &b);

    let Some(ApplyOutcome::Done(done)) = log.move_old_refs("contract").unwrap() else {
        panic!("expected Done");
    };
    assert_eq!(done.kind, RENAME_REFS_KIND);
    assert_eq!(done.actor, "contract");
    assert_eq!(git.read_ref(&format!("{NEW_REFS}heads/topic")).unwrap(), Some(a));
    assert_eq!(git.read_ref(&format!("{NEW_BACKUP_REFS}heads/backup")).unwrap(), Some(b));
    assert_eq!(git.read_ref(&old).unwrap(), None);
    assert_eq!(git.read_ref(&old_backup).unwrap(), None);
    assert_eq!(log.read_op_log().unwrap().records.last(), Some(&done));
}
