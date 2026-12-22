use crate::contract::tree;
use crate::{GitFolder, GitObjects};
use wuji_types::HookedCommitOutcome;

pub fn commit_with_hooks_with_no_hooks_commits<G, K, W>(make: impl Fn() -> (G, K, W))
where
    G: GitFolder + GitObjects,
    W: Fn(&str, &[u8]),
{
    let (g, _keep, _write) = make();
    let t = tree(&g, &[("a", b"one")]);
    let outcome = g.commit_with_hooks(&t, &[], "subject\n", None, None).unwrap();
    let HookedCommitOutcome::Committed { commit, message } = outcome else { panic!("expected commit") };
    assert_eq!(message, "subject\n");
    let info = g.commit_info(&commit).unwrap();
    assert_eq!(info.tree, t);
    assert_eq!(info.message, message);
}
