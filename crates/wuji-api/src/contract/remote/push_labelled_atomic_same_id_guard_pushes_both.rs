use crate::contract::{commit, label, push_request, pushed_branch};
use crate::{GitObjects, GitRefs, GitRemote};
use wuji_types::{PushLease, PushOutcome, PushRef};

pub fn push_labelled_atomic_same_id_guard_pushes_both<G, K>(make: impl Fn() -> (G, G, String, K))
where
    G: GitRemote + GitObjects + GitRefs,
{
    let (g, remote, name, _keep) = make();
    let x = pushed_branch(&g, &name, "refs/heads/topic");
    let n = commit(&g, &[], std::slice::from_ref(&x), "next");
    let requests = [
        push_request("refs/heads/new", &n),
        PushRef { refname: "refs/heads/topic".into(), new: Some(x.clone()), lease: PushLease::At(x.clone()) },
    ];
    assert_eq!(g.push_labelled(&name, &requests, Some(&label()), true).unwrap(),
        [PushOutcome::Pushed, PushOutcome::UpToDate]);
    assert_eq!(remote.read_ref("refs/heads/new").unwrap(), Some(n));
    assert_eq!(remote.read_ref("refs/heads/topic").unwrap(), Some(x));
}
