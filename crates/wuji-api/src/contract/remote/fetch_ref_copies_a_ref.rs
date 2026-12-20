use crate::contract::{commit, create_ref, tree};
use crate::{GitObjects, GitRefs, GitRemote};
use wuji_types::FetchRefOutcome;

pub fn fetch_ref_copies_a_ref<G, K>(make: impl Fn() -> (G, G, String, K))
where
    G: GitRemote + GitObjects + GitRefs,
{
    let (g, remote, name, _keep) = make();
    let id = commit(&remote, &[("a", b"sent")], &[], "source");
    create_ref(&remote, "refs/heads/topic", &id);
    let dst = "refs/heads/local";
    assert_eq!(g.fetch_ref(&name, "refs/heads/topic", dst).unwrap(), FetchRefOutcome::Fetched);
    let fetched = g.read_ref(dst).unwrap().unwrap();
    assert_eq!(g.tree_of(&fetched).unwrap(), tree(&g, &[("a", b"sent")]));
}
