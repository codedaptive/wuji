use crate::contract::{label, push_request, pushed_branch};
use crate::{GitObjects, GitRemote};
use wuji_types::PushOutcome;

pub fn push_labelled_up_to_date<G, K>(make: impl Fn() -> (G, G, String, K))
where
    G: GitRemote + GitObjects,
{
    let (g, _remote, name, _keep) = make();
    let branch = "refs/heads/topic";
    let id = pushed_branch(&g, &name, branch);
    assert_eq!(g.push_labelled(&name, &[push_request(branch, &id)], Some(&label()), false).unwrap(),
        [PushOutcome::UpToDate]);
}
