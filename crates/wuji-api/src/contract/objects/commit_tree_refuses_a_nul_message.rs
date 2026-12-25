use crate::contract::tree;
use crate::GitObjects;
use wuji_types::{GitError, Oid};

pub fn commit_tree_refuses_a_nul_message<G, K>(make: impl Fn() -> (G, K))
where
    G: GitObjects,
{
    let (g, _keep) = make();
    let unknown = Oid::parse("3333333333333333333333333333333333333333").unwrap();
    for (case, t) in [("a real tree", tree(&g, &[("a", b"one")])), ("an unknown tree", unknown)] {
        assert_eq!(
            g.commit_tree(&t, &[], "subject\0body\n", None, None),
            Err(GitError::refusal(vec![], "message contains NUL")),
            "{case}",
        );
    }
}
