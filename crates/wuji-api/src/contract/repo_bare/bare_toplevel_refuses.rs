use crate::{GitFolder, GitRepo};

pub fn bare_toplevel_refuses<G, K>(make: impl Fn() -> (G, K))
where
    G: GitRepo + GitFolder,
{
    let (g, _keep) = make();
    let err = g.toplevel().unwrap_err();
    assert_eq!(err.code, Some(128));
    assert!(err.stderr.contains("must be run in a work tree"), "{}", err.stderr);
    assert!(g.worktree_list().unwrap().first().expect("bare store entry").bare);
    assert_eq!(g.git_dir(g.repo()).unwrap(), g.repo());
    assert_eq!(g.common_dir().unwrap(), g.repo());
}
