use crate::contract::{branch_pair, create_ref};
use crate::{GitHistory, GitObjects, GitRefs};
use wuji_types::ReplayOutcome;

pub fn replay_conflicting_is_conflicted<G, K>(make: impl Fn() -> (G, K))
where
    G: GitHistory + GitObjects + GitRefs,
{
    let (g, _keep) = make();
    let (base, left, right) = branch_pair(&g, &[("a", b"right\n")]);
    let name = "refs/heads/topic";
    create_ref(&g, name, &left);
    assert!(g.replay_available().unwrap());
    assert_eq!(g.replay(&right, &right, &base, name).unwrap(), ReplayOutcome::Conflicted);
    assert_eq!(g.read_ref(name).unwrap(), Some(left));
}
