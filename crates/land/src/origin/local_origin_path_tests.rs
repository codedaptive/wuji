// codechi:test zut
use super::local_origin_path;
use std::path::PathBuf;

#[test]
fn local_origin_path_rows() {
    for (url, windows, top, expected) in [
        ("", false, Ok("/clone"), Ok(None)),
        ("file:///abs", false, Ok("/clone"), Ok(Some("/abs"))),
        ("file://relative", false, Ok("/clone"), Ok(Some("relative"))),
        ("ssh://host/repo", false, Ok("/clone"), Ok(None)),
        ("https://host/repo", false, Ok("/clone"), Ok(None)),
        ("user@host:path", false, Ok("/clone"), Ok(None)),
        ("host:path/repo", false, Ok("/clone"), Ok(None)),
        (r"C:\repo", false, Ok("/clone"), Ok(Some(r"C:\repo"))),
        ("d:/repo", false, Ok("/clone"), Ok(Some("d:/repo"))),
        ("/abs", false, Ok("/clone"), Ok(Some("/abs"))),
        ("../origin.git", false, Ok("/clone"), Ok(Some("/clone/../origin.git"))),
        ("dir/with:colon", false, Ok("/clone"), Ok(Some("/clone/dir/with:colon"))),
        ("", false, Err("toplevel failed"), Ok(None)),
        ("file:///abs", false, Err("toplevel failed"), Ok(Some("/abs"))),
        ("file://relative", false, Err("toplevel failed"), Ok(Some("relative"))),
        (r"C:\repo", false, Err("toplevel failed"), Ok(Some(r"C:\repo"))),
        ("d:/repo", false, Err("toplevel failed"), Ok(Some("d:/repo"))),
        ("/abs", false, Err("toplevel failed"), Ok(Some("/abs"))),
        ("ssh://host/repo", false, Err("toplevel failed"), Ok(None)),
        ("https://host/repo", false, Err("toplevel failed"), Ok(None)),
        ("git://host/repo", false, Err("toplevel failed"), Ok(None)),
        ("user@host:path", false, Err("toplevel failed"), Ok(None)),
        ("host:path/repo", false, Err("toplevel failed"), Ok(None)),
        ("../origin.git", false, Err("toplevel failed"), Err("toplevel failed")),
        ("/abs", true, Ok("/clone"), Ok(Some("/abs"))),
        ("/abs", true, Err("toplevel failed"), Ok(Some("/abs"))),
        (r"\abs", true, Ok("/clone"), Ok(Some(r"\abs"))),
        (r"\abs", true, Err("toplevel failed"), Ok(Some(r"\abs"))),
        (r"\abs", false, Err("toplevel failed"), Err("toplevel failed")),
        (r"C:\repo", true, Err("toplevel failed"), Ok(Some(r"C:\repo"))),
        ("user@host:path", true, Err("toplevel failed"), Ok(None)),
        ("../origin.git", true, Err("toplevel failed"), Err("toplevel failed")),
    ] {
        let got = local_origin_path(url, windows, || top.map(PathBuf::from));
        assert_eq!(got, expected.map(|path| path.map(PathBuf::from)), "{url}, windows={windows}, top={top:?}");
    }
}
