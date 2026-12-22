use crate::contract::{commit, create_ref};
use crate::{GitObjects, GitRefs, GitRemote};
use wuji_types::FetchRefOutcome;

pub fn fetch_ref_missing_source<G, K>(make: impl Fn() -> (G, G, String, K))
where
    G: GitRemote + GitObjects + GitRefs,
{
    let (g, _remote, name, _keep) = make();
    let id = commit(&g, &[], &[], "root");
    create_ref(&g, "refs/heads/topic", &id);
    assert_eq!(g.fetch_ref(&name, "refs/heads/missing", "refs/heads/topic").unwrap(),
        FetchRefOutcome::MissingSource);
    assert_eq!(g.read_ref("refs/heads/topic").unwrap(), Some(id));
}
