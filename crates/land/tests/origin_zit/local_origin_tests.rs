// codechi:test zit
use git_memory::GitMemory;
use land::local_origin;
use std::path::PathBuf;
use wuji_types::GitError;

#[test]
fn local_origin_rows() {
    for (case, url, toplevel_fails, expected) in [
        ("file URL", Some("file:///srv/origin.git"), false, Ok(Some("/srv/origin.git"))),
        ("relative path", Some("../origin.git"), false, Ok(Some("/repo/../origin.git"))),
        ("unknown remote passes git's error through", None, false, Err(Some(2))),
        ("toplevel error", Some("../origin.git"), true, Err(Some(9))),
    ] {
        let git = GitMemory::new("/repo");
        if let Some(url) = url {
            git.add_remote("origin", &GitMemory::new(url));
        }
        if toplevel_fails {
            git.fail_once("toplevel", GitError { args: vec![], code: Some(9), stderr: "toplevel failed".into() });
        }
        let got = local_origin(&git, "origin").map_err(|error| error.code);
        assert_eq!(got, expected.map(|path| path.map(PathBuf::from)), "{case}");
    }
}
