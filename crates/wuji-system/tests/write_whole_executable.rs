// codechi:test zit
mod support;

use std::{fs, path::Path};
use wuji_api::FileSystem;

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

fn assert_no_temporary_files(root: &Path) {
    assert!(fs::read_dir(root).unwrap().all(|entry| {
        let name = entry.unwrap().file_name();
        let name = name.to_string_lossy();
        !(name.starts_with(".wuji-") && name.ends_with(".tmp"))
    }));
}

#[cfg(unix)]
#[test]
fn write_whole_executable_sets_mode_and_cleans_up() {
    for (name, overwrite) in [("new", false), ("overwrite", true)] {
        let owner = support::Owner::fresh();
        let path = owner.root.join("hook");
        if overwrite {
            fs::write(&path, b"old").unwrap();
            fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
        }
        owner.system.write_whole_executable(&path, b"new").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"new", "{name}");
        assert_eq!(fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o755, "{name}");
        assert_no_temporary_files(&owner.root);
    }
}

#[test]
fn write_whole_executable_cleans_up_when_rename_fails() {
    let owner = support::Owner::fresh();
    let path = owner.root.join("folder");
    fs::create_dir(&path).unwrap();
    assert!(owner.system.write_whole_executable(&path, b"x").is_err());
    assert_no_temporary_files(&owner.root);
}

#[cfg(not(unix))]
#[test]
fn write_whole_executable_matches_write_whole_off_unix() {
    let owner = support::Owner::fresh();
    let executable = owner.root.join("executable");
    let plain = owner.root.join("plain");
    owner.system.write_whole_executable(&executable, b"file").unwrap();
    owner.system.write_whole(&plain, b"file").unwrap();
    assert_eq!(fs::read(&executable).unwrap(), b"file");
    assert_eq!(fs::read(&plain).unwrap(), b"file");
    assert_no_temporary_files(&owner.root);
}

#[cfg(unix)]
#[test]
fn write_whole_clears_executable_mode() {
    let owner = support::Owner::fresh();
    let path = owner.root.join("hook");
    owner.system.write_whole_executable(&path, b"executable").unwrap();
    owner.system.write_whole(&path, b"plain").unwrap();
    assert_eq!(fs::metadata(&path).unwrap().permissions().mode() & 0o111, 0);
    assert!(!owner.system.runnable(&path));
}
