use crate::GitObjects;
use std::path::Path;

pub fn tree_of_files_reads_back_through_tree_entry<G, K>(make: impl Fn() -> (G, K))
where
    G: GitObjects,
{
    let (g, _keep) = make();
    let a = g.write_blob(b"one").unwrap();
    let b = g.write_blob(b"two").unwrap();
    let t = g.tree_of_files(&[("a".into(), a.clone()), ("dir/b".into(), b.clone())]).unwrap();
    assert_eq!(g.tree_entry(&t, Path::new("a")).unwrap(), Some(a));
    assert_eq!(g.tree_entry(&t, Path::new("dir/b")).unwrap(), Some(b));
}
