// codechi:test zit
mod support;

use wuji_api::FileSystem;

#[cfg(unix)]
use std::{fs, os::unix::fs::PermissionsExt, path::Path};
#[cfg(unix)]
use wuji_api::contract::FileSystemOwner;

#[cfg(unix)]
#[test]
fn runnable_checks_file_modes_and_follows_links() {
    let owner = support::Owner::fresh();
    for (name, mode) in [("exec", 0o755), ("plain", 0o644), ("owner-exec", 0o100),
        ("group-exec", 0o010), ("other-exec", 0o001)]
    {
        let path = owner.root.join(name);
        fs::write(&path, b"file").unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
    }
    fs::create_dir(owner.root.join("folder")).unwrap();
    fs::set_permissions(owner.root.join("folder"), fs::Permissions::from_mode(0o755)).unwrap();
    for (target, link) in [("exec", "exec-link"), ("gone", "broken"), ("loop-b", "loop-a"),
        ("loop-a", "loop-b"), ("folder", "folder-link")]
    {
        owner.make_link(Path::new(target), &owner.root.join(link));
    }
    for (name, expected) in [("exec", true), ("plain", false), ("owner-exec", true),
        ("group-exec", true), ("other-exec", true),
        ("folder", false), ("missing", false), ("exec-link", true), ("broken", false),
        ("loop-a", false), ("folder-link", false)]
    {
        assert_eq!(owner.system.runnable(&owner.root.join(name)), expected, "{name}");
    }
}

#[cfg(not(unix))]
#[test]
fn runnable_accepts_a_plain_file() {
    let owner = support::Owner::fresh();
    let path = owner.root.join("plain");
    owner.system.write_whole(&path, b"file").unwrap();
    assert!(owner.system.runnable(&path));
}
