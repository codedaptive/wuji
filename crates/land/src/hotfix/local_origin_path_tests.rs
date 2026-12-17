// codechi:test zut
use super::local_origin_path;
use std::path::Path;

#[test]
fn local_origin_path_rows() {
    for (url, expected) in [
        ("", None),
        ("file:///abs", Some("/abs")),
        ("file://relative", Some("relative")),
        ("ssh://host/repo", None),
        ("https://host/repo", None),
        ("user@host:path", None),
        ("host:path/repo", None),
        (r"C:\repo", Some(r"C:\repo")),
        ("d:/repo", Some("d:/repo")),
        ("/abs", Some("/abs")),
        ("../origin.git", Some("/clone/../origin.git")),
        ("dir/with:colon", Some("/clone/dir/with:colon")),
    ] {
        assert_eq!(local_origin_path(url, Path::new("/clone")).as_deref(), expected.map(Path::new), "{url}");
    }
}
