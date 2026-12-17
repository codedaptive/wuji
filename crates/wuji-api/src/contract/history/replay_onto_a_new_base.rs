use crate::contract::{branch_pair, create_ref, tree};
use crate::{GitHistory, GitObjects, GitRefs};
use wuji_types::ReplayOutcome;

pub fn replay_onto_a_new_base<G, K>(make: impl Fn() -> (G, K))
where
    G: GitHistory + GitObjects + GitRefs,
{
    let (g, _keep) = make();
    let (base, left, right) = branch_pair(&g, &[("a", b"base\n"), ("b", b"right\n")]);
    let name = "refs/heads/topic";
    create_ref(&g, name, &left);
    assert!(g.replay_available().unwrap());
    let result = g.replay(&right, &right, &base, name).unwrap();
    let ReplayOutcome::Replayed(moves) = result else { panic!("expected replay") };
    assert_eq!(moves.len(), 1);
    assert_eq!(moves[0].refname, name);
    assert_eq!(moves[0].old, Some(left.clone()));
    let info = g.commit_info(&moves[0].new).unwrap();
    assert_eq!(info.parents, [right]);
    assert_eq!(info.tree, tree(&g, &[("a", b"left\n"), ("b", b"right\n")]));
    assert_eq!(g.read_ref(name).unwrap(), Some(left));
}
