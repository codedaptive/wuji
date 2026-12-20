use crate::contract::{commit, tree};
use crate::GitObjects;
use wuji_types::{CommitInfo, Person};

pub fn commit_info_reads_back_commit_tree<G, K>(make: impl Fn() -> (G, K))
where
    G: GitObjects,
{
    let (g, _keep) = make();
    let t = tree(&g, &[("a", b"one")]);
    let parents = vec![commit(&g, &[], &[], "root")];
    let author = Person {
        name: "Writer".into(), email: "writer@example.invalid".into(), date: Some("1700000000 +0000".into()),
    };
    let id = g.commit_tree(&t, &parents, "message\n", Some(&author), None).unwrap();
    assert_eq!(g.commit_info(&id).unwrap(), CommitInfo {
        tree: t, parents, author, message: "message\n".into(),
    });
}
