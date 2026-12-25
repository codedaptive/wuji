// codechi:test zit
use wuji_api::GitHistory;
use crate::fixture::{commit, repo, tree};
use wuji_types::Oid;

#[test]
fn first_parent_list() {
    let r = repo();
    let t = tree(&r.git, &[]);
    let base = commit(&r.git, &t, &[], "base");
    let main = commit(&r.git, &t, std::slice::from_ref(&base), "main");
    let side = commit(&r.git, &t, std::slice::from_ref(&base), "side");
    let merge = commit(&r.git, &t, &[main.clone(), side.clone()], "merge");
    let unknown = Oid::parse(&"f".repeat(base.as_str().len())).unwrap();
    crate::rows([
        ("oldest first", (&base, &merge, Ok(vec![main.clone(), merge.clone()]))),
        ("exclude side", (&main, &merge, Ok(vec![merge.clone()]))),
        ("same tip", (&merge, &merge, Ok(vec![]))),
        ("unknown", (&base, &unknown, Err(Some(128)))),
    ], |(base, tip, expected)| {
        assert_eq!(r.git.first_parent_list(base, tip).map_err(|e| e.code), expected);
    });
}
