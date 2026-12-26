use crate::contract::{commit, label, push_request, pushed_branch};
use crate::{GitObjects, GitRefs, GitRemote};
use wuji_types::{PushLease, PushOutcome, PushRef, PushRefusal, RefUpdate, UpdateRefsOutcome};

pub fn push_labelled_atomic_same_id_guard_stale_refuses_all<G, K>(make: impl Fn() -> (G, G, String, K))
where
    G: GitRemote + GitObjects + GitRefs,
{
    let (g, remote, name, _keep) = make();
    let x = pushed_branch(&g, &name, "refs/heads/topic");
    let n = commit(&g, &[], std::slice::from_ref(&x), "next");
    let y = commit(&remote, &[], std::slice::from_ref(&x), "moved");
    let move_topic = RefUpdate { refname: "refs/heads/topic".into(), old: Some(x.clone()), new: y.clone() };
    assert_eq!(remote.update_refs(&[move_topic]).unwrap(), UpdateRefsOutcome::Updated);
    let requests = [
        push_request("refs/heads/new", &n),
        PushRef { refname: "refs/heads/topic".into(), new: Some(x.clone()), lease: PushLease::At(x) },
    ];
    assert_eq!(g.push_labelled(&name, &requests, Some(&label()), true).unwrap(), [
        PushOutcome::Refused(PushRefusal::Other("atomic push failed".into())),
        PushOutcome::Refused(PushRefusal::StaleLease),
    ]);
    assert_eq!(remote.read_ref("refs/heads/new").unwrap(), None);
    assert_eq!(remote.read_ref("refs/heads/topic").unwrap(), Some(y));
}
