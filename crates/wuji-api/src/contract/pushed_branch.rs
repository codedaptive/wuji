use crate::contract::{commit, label, push_request};
use crate::{GitObjects, GitRemote};
use wuji_types::{Oid, PushOutcome};

pub(crate) fn pushed_branch(g: &(impl GitObjects + GitRemote), remote: &str, branch: &str) -> Oid {
    let id = commit(g, &[("a", b"sent")], &[], "source");
    let request = push_request(branch, &id);
    assert_eq!(g.push_labelled(remote, &[request], Some(&label()), false).unwrap(), [PushOutcome::Pushed]);
    id
}
