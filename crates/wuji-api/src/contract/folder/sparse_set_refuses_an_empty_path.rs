use crate::{GitFolder, GitRepo};

pub fn sparse_set_refuses_an_empty_path<G, K, W>(make: impl Fn() -> (G, K, W))
where
    G: GitFolder + GitRepo,
    W: Fn(&str, &[u8]),
{
    let (g, _keep, _write) = make();
    assert_eq!(g.sparse_set(g.repo(), &[String::new()]).unwrap_err().code, None);
}
