use crate::contract::{commit, create_ref};
use crate::{GitObjects, GitRefs};

pub fn disk_usage_only_lone_ref_is_more_than_zero<G, K>(make: impl Fn() -> (G, K))
where
    G: GitObjects + GitRefs,
{
    let (g, _keep) = make();
    let id = commit(&g, &[("file", b"contents")], &[], "root");
    create_ref(&g, "refs/heads/lone", &id);
    assert!(g.disk_usage_only(&["refs/heads/lone".into()]).unwrap() > 0);
}
