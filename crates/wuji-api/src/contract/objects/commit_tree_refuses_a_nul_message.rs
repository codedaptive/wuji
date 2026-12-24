use crate::contract::tree;
use crate::GitObjects;
use wuji_types::GitError;

pub fn commit_tree_refuses_a_nul_message<G, K>(make: impl Fn() -> (G, K))
where
    G: GitObjects,
{
    let (g, _keep) = make();
    let t = tree(&g, &[("a", b"one")]);
    assert_eq!(
        g.commit_tree(&t, &[], "subject\0body\n", None, None),
        Err(GitError::refusal(vec![], "message contains NUL")),
    );
}
