use crate::GitObjects;
use crate::contract::tree;

pub fn tree_of_files_none_is_the_empty_tree<G, K>(make: impl Fn() -> (G, K))
where
    G: GitObjects,
{
    let (g, _keep) = make();
    let empty = g.tree_of_files(&[]).unwrap();
    let single = tree(&g, &[("a", b"one")]);
    let removed = g.tree_with_paths_answered(&single, &empty, &["a".into()]).unwrap();
    assert_eq!(removed, empty);
}
