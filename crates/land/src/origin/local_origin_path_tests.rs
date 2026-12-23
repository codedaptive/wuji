// codechi:test zut
use super::local_origin_path;
use std::path::PathBuf;

#[test]
fn local_origin_path_rows() {
    for (url, top, expected) in [
        ("", Ok("/clone"), Ok(None)),
        ("file:///abs", Ok("/clone"), Ok(Some("/abs"))),
        ("file://relative", Ok("/clone"), Ok(Some("relative"))),
        ("ssh://host/repo", Ok("/clone"), Ok(None)),
        ("https://host/repo", Ok("/clone"), Ok(None)),
        ("user@host:path", Ok("/clone"), Ok(None)),
        ("host:path/repo", Ok("/clone"), Ok(None)),
        (r"C:\repo", Ok("/clone"), Ok(Some(r"C:\repo"))),
        ("d:/repo", Ok("/clone"), Ok(Some("d:/repo"))),
        ("/abs", Ok("/clone"), Ok(Some("/abs"))),
        ("../origin.git", Ok("/clone"), Ok(Some("/clone/../origin.git"))),
        ("dir/with:colon", Ok("/clone"), Ok(Some("/clone/dir/with:colon"))),
        ("", Err("toplevel failed"), Ok(None)),
        ("file:///abs", Err("toplevel failed"), Ok(Some("/abs"))),
        ("file://relative", Err("toplevel failed"), Ok(Some("relative"))),
        (r"C:\repo", Err("toplevel failed"), Ok(Some(r"C:\repo"))),
        ("d:/repo", Err("toplevel failed"), Ok(Some("d:/repo"))),
        ("/abs", Err("toplevel failed"), Ok(Some("/abs"))),
        ("ssh://host/repo", Err("toplevel failed"), Ok(None)),
        ("https://host/repo", Err("toplevel failed"), Ok(None)),
        ("git://host/repo", Err("toplevel failed"), Ok(None)),
        ("user@host:path", Err("toplevel failed"), Ok(None)),
        ("host:path/repo", Err("toplevel failed"), Ok(None)),
        ("../origin.git", Err("toplevel failed"), Err("toplevel failed")),
    ] {
        let got = local_origin_path(url, || top.map(PathBuf::from));
        assert_eq!(got, expected.map(|path| path.map(PathBuf::from)), "{url}, top={top:?}");
    }
}
