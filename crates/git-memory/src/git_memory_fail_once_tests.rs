// codechi:test zut
use crate::GitMemory;
use wuji_api::{GitRefs, GitRepo};
use wuji_types::GitError;

#[test]
fn fail_once() {
    let git = GitMemory::new(if cfg!(windows) { r"C:\repo" } else { "/repo" });
    let other = git.at(&git.repo().join("other"));
    for (method, detail) in [("read_ref", "read failed"), ("rev_parse", "lookup failed")] {
        let error = GitError::refusal(vec![method.into()], detail);
        git.fail_once(method, error.clone());
        let call = |name| match name {
            "read_ref" => other.read_ref("refs/heads/main"),
            _ => other.rev_parse("HEAD"),
        };
        let unaffected = if method == "read_ref" { "rev_parse" } else { "read_ref" };
        assert_eq!(call(unaffected), Ok(None), "{method}");
        assert_eq!(call(method), Err(error), "{method}");
        assert_eq!(call(method), Ok(None), "{method}");
    }
}
