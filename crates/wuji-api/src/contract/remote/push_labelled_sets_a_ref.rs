use crate::contract::{pushed_branch, tree};
use crate::{GitObjects, GitRefs, GitRemote};

pub fn push_labelled_sets_a_ref<G, K>(make: impl Fn() -> (G, G, String, K))
where
    G: GitRemote + GitObjects + GitRefs,
{
    let (g, remote, name, _keep) = make();
    let branch = "refs/heads/topic";
    pushed_branch(&g, &name, branch);
    let pushed = remote.read_ref(branch).unwrap().unwrap();
    assert_eq!(remote.tree_of(&pushed).unwrap(), tree(&remote, &[("a", b"sent")]));
}
