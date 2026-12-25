// codechi:test zit
use wuji_api::GitHistory;
use crate::fixture::{commit, repo, tree};
use wuji_types::Oid;

#[test]
fn is_ancestor() {
    let r = repo();
    let t = tree(&r.git, &[]);
    let base = commit(&r.git, &t, &[], "base");
    let main = commit(&r.git, &t, std::slice::from_ref(&base), "main");
    let side = commit(&r.git, &t, std::slice::from_ref(&base), "side");
    let merge = commit(&r.git, &t, &[main.clone(), side.clone()], "merge");
    let unknown = Oid::parse(&"f".repeat(base.as_str().len())).unwrap();
    crate::rows([
        ("second parent", (&side, &merge, Ok(true))),
        ("same commit", (&main, &main, Ok(true))),
        ("siblings", (&side, &main, Ok(false))),
        ("unknown", (&unknown, &merge, Err(Some(128)))),
    ], |(a, b, expected)| {
        assert_eq!(r.git.is_ancestor(a, b).map_err(|e| e.code), expected);
    });
}
