use crate::contract::{commit, label, push_request, pushed_branch};
use crate::{GitObjects, GitRefs, GitRemote};
use wuji_types::{PushOutcome, PushRefusal};

pub fn push_labelled_stale_lease_is_refused<G, K>(make: impl Fn() -> (G, G, String, K))
where
    G: GitRemote + GitObjects + GitRefs,
{
    let (g, remote, name, _keep) = make();
    let branch = "refs/heads/topic";
    let id = pushed_branch(&g, &name, branch);
    let before = remote.read_ref(branch).unwrap().unwrap();
    let next = commit(&g, &[], &[id], "next");
    assert_eq!(g.push_labelled(&name, &[push_request(branch, &next)], Some(&label()), false).unwrap(),
        [PushOutcome::Refused(PushRefusal::StaleLease)]);
    assert_eq!(remote.read_ref(branch).unwrap(), Some(before));
}
