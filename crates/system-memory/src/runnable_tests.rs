// codechi:test zut
use crate::Memory;
use std::path::Path;
use wuji_api::FileSystem;

#[test]
fn runnable_checks_files_and_follows_links() {
    let m = Memory::new();
    m.write_whole_executable(Path::new("/exec"), b"exec").unwrap();
    m.write_whole(Path::new("/plain"), b"plain").unwrap();
    m.create_dir_all(Path::new("/folder")).unwrap();
    for (target, link) in [("exec", "/exec-link"), ("gone", "/broken"), ("loop-b", "/loop-a"),
        ("loop-a", "/loop-b"), ("folder", "/folder-link")]
    {
        m.make_link(Path::new(target), Path::new(link));
    }
    for (name, expected) in [("/exec", true), ("/plain", !cfg!(unix)), ("/folder", false),
        ("/missing", false), ("/exec-link", true), ("/broken", false), ("/loop-a", false),
        ("/folder-link", false)]
    {
        assert_eq!(m.runnable(Path::new(name)), expected, "{name}");
    }
}
