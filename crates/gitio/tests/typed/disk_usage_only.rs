// codechi:test zit
use crate::fixture::{commit, repo, set_ref, tree};
use wuji_api::GitObjects;

#[test]
fn disk_usage_only() {
    crate::rows([
        ("exclusive objects", (vec!["refs/heads/solo"], "positive")),
        ("shared tip", (vec!["refs/heads/topic"], "zero")),
        ("both shared refs", (vec!["refs/heads/topic", "refs/heads/twin"], "positive")),
        ("checked out", (vec!["refs/heads/main"], "zero")),
        ("unknown ref", (vec!["refs/heads/missing"], "unknown")),
        ("invalid ref", (vec!["bad"], "invalid")),
    ], |(refs, expected)| {
        let r = repo();
        let base = commit(&r.git, &tree(&r.git, &[("base", b"base\n")]), &[], "base");
        let topic = commit(&r.git, &tree(&r.git, &[("topic", b"topic\n")]), std::slice::from_ref(&base), "topic");
        let solo = commit(&r.git, &tree(&r.git, &[("solo", b"solo\n")]), std::slice::from_ref(&base), "solo");
        let main = commit(&r.git, &tree(&r.git, &[("main", b"main\n")]), std::slice::from_ref(&base), "main");
        set_ref(&r.git, "refs/heads/main", &main);
        set_ref(&r.git, "refs/heads/topic", &topic);
        set_ref(&r.git, "refs/heads/twin", &topic);
        set_ref(&r.git, "refs/heads/solo", &solo);
        let refs: Vec<String> = refs.into_iter().map(String::from).collect();
        let answer = r.git.disk_usage_only(&refs);
        match expected {
            "positive" => assert!(answer.unwrap() > 0),
            "zero" => assert_eq!(answer.unwrap(), 0),
            "unknown" => {
                let error = answer.unwrap_err();
                assert_eq!(error.code, Some(128));
                assert!(error.stderr.contains("refs/heads/missing"));
            }
            _ => assert_eq!(answer.unwrap_err().code, None),
        }
    });
}
