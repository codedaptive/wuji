use crate::contract::{commit, create_ref};
use crate::{GitObjects, GitRefs, GitRemote};

pub fn ls_remote_glob_lists_the_refs_under_it<G, K>(make: impl Fn() -> (G, G, String, K))
where
    G: GitRemote + GitObjects + GitRefs,
{
    let (g, remote, name, _keep) = make();
    let first = commit(&remote, &[("a", b"first")], &[], "first");
    let deeper = commit(&remote, &[("b", b"deeper")], &[], "deeper");
    let sibling = commit(&remote, &[("c", b"sibling")], &[], "sibling");
    let first_ref = "refs/wuji/evidence/abc/r";
    let deeper_ref = "refs/wuji/evidence/abc/s/x";
    let sibling_ref = "refs/wuji/evidence/abcx/r";
    create_ref(&remote, first_ref, &first);
    create_ref(&remote, deeper_ref, &deeper);
    create_ref(&remote, sibling_ref, &sibling);

    let rows = [
        ("refs/wuji/evidence/abc/*", vec![
            (first.clone(), first_ref.to_string()),
            (deeper, deeper_ref.to_string()),
        ]),
        ("refs/wuji/evidence/abc/r", vec![(first.clone(), first_ref.to_string())]),
        ("refs/wuji/evidence/abc/s", vec![]),
        ("evidence/abc/r", vec![(first, first_ref.to_string())]),
        ("vidence/abc/r", vec![]),
    ];
    for (pattern, expected) in rows {
        assert_eq!(g.ls_remote(&name, &[pattern.to_string()]).unwrap(), expected, "pattern {pattern}");
    }
}
