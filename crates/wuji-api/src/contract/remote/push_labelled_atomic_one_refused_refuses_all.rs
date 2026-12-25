use crate::contract::{commit, label, push_request, pushed_branch};
use crate::{GitObjects, GitRefs, GitRemote};
use wuji_types::{PushOutcome, PushRefusal};

pub fn push_labelled_atomic_one_refused_refuses_all<G, K>(make: impl Fn() -> (G, G, String, K))
where
    G: GitRemote + GitObjects + GitRefs,
{
    let (g, remote, name, _keep) = make();
    let branch = "refs/heads/topic";
    let id = pushed_branch(&g, &name, branch);
    let before = remote.read_ref(branch).unwrap().unwrap();
    let next = commit(&g, &[], &[id], "next");
    let other = "refs/heads/other";
    let requests = [push_request(branch, &next), push_request(other, &next)];
    let outcomes = g.push_labelled(&name, &requests, Some(&label()), true).unwrap();
    assert_eq!(outcomes, [PushOutcome::Refused(PushRefusal::StaleLease), PushOutcome::Refused(PushRefusal::Other("atomic push failed".into()))]);
    assert_eq!(remote.read_ref(branch).unwrap(), Some(before));
    assert_eq!(remote.read_ref(other).unwrap(), None);
}
