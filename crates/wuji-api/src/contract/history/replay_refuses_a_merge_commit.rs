use crate::contract::{branch_pair, commit, create_ref};
use crate::{GitHistory, GitObjects, GitRefs};

pub fn replay_refuses_a_merge_commit<G, K>(make: impl Fn() -> (G, K))
where
    G: GitHistory + GitObjects + GitRefs,
{
    let (g, _keep) = make();
    let (base, left, right) = branch_pair(&g, &[("a", b"base\n"), ("b", b"right\n")]);
    let merge = commit(&g, &[("a", b"left\n"), ("b", b"right\n")], &[left, right.clone()], "merge\n");
    let name = "refs/heads/topic";
    create_ref(&g, name, &merge);
    let refused = g.replay(&right, &right, &base, name).unwrap_err();
    assert_eq!(refused.code, Some(128));
    assert_eq!(refused.stderr, "fatal: replaying merge commits is not supported yet!");
    assert_eq!(g.read_ref(name).unwrap(), Some(merge));
}
