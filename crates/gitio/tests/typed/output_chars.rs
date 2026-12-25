// codechi:test zit
use wuji_api::GitRepo;
use crate::fixture::{commit, repo, tree};
use wuji_types::BaselineQuery;

#[test]
fn output_chars() {
    crate::rows([
        ("unicode diff", ("changed", Ok(95))),
        ("empty diff", ("same", Ok(0))),
        ("unknown revision", ("unknown", Err(None))),
        ("git failure", ("failure", Err(Some(128)))),
    ], |(case, expected)| {
        let r = repo();
        let base = commit(&r.git, &tree(&r.git, &[("file", b"a\n")]), &[], "base");
        let tip = commit(&r.git, &tree(&r.git, &[("file", "é\n".as_bytes())]), std::slice::from_ref(&base), "tip");
        let query = match case {
            "failure" => BaselineQuery::DiffHead { paths: vec![] },
            _ => BaselineQuery::Diff {
                a: base.as_str().into(),
                b: match case { "same" => base.as_str(), "unknown" => "missing", _ => tip.as_str() }.into(),
                paths: vec![],
            },
        };
        let folder = if case == "failure" { r.path.join(".git") } else { r.path.clone() };
        assert_eq!(r.git.output_chars(&folder, &query).map_err(|e| e.code), expected);
    });
}
