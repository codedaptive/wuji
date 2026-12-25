// codechi:test zit
mod support;
#[cfg(windows)]
#[path = "support/make_junction.rs"]
mod junction;

use std::{fs, path::Path};
#[cfg(target_os = "macos")]
use std::{os::unix::fs::PermissionsExt, path::PathBuf};
use support::Owner;
use wuji_api::FileSystem;
#[cfg(any(target_os = "macos", windows))]
use wuji_types::BuildDirClone;
use wuji_types::BuildDirClone::Refused;

fn write(root: &Path, rel: &str, bytes: &[u8]) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
}

#[cfg(any(target_os = "macos", windows))]
fn check_output(owner: &Owner, parent: &Path, folder: &Path, expected: BuildDirClone) {
    assert_eq!(owner.system.clone_tree(parent, folder, "target"), expected);
    assert!(!folder.join("absent-build").exists());
    write(folder, "target/debug/app.bin", b"request app");
    write(parent, "target/note.txt", b"zone note");
    assert_eq!(fs::read(parent.join("target/debug/app.bin")).unwrap(), b"original app");
    assert_eq!(fs::read(folder.join("target/note.txt")).unwrap(), b"original note");
    assert_eq!(owner.system.clone_tree(parent, folder, "target"), BuildDirClone::Kept { dir: "target".into() });
    assert_eq!(fs::read(folder.join("target/debug/app.bin")).unwrap(), b"request app");
}

#[cfg(target_os = "macos")]
#[test]
fn clone_tree_shares_output_and_keeps_each_sides_changes() {
    let owner = Owner::fresh();
    let parent = owner.root.join("zone-folder");
    let folder = owner.root.join("request-folder");
    write(&parent, "target/debug/app.bin", b"original app");
    write(&parent, "target/note.txt", b"original note");
    fs::create_dir(&folder).unwrap();
    check_output(&owner, &parent, &folder, BuildDirClone::Shared { dir: "target".into() });
}

#[cfg(unix)]
#[test]
fn clone_tree_refuses_an_ancestor_symlink() {
    use std::os::unix::fs::symlink;

    for (case, parent_link, link, dir, why) in [
        ("folder's build", false, "build", "build/out",
            r#"the folder's "build", an ancestor of build dir "build/out", is a symlink; nothing copied"#),
        ("folder's a/b", false, "a/b", "a/b/out",
            r#"the folder's "a/b", an ancestor of build dir "a/b/out", is a symlink; nothing copied"#),
        ("parent's build", true, "build", "build/out",
            r#"the parent's "build", an ancestor of build dir "build/out", is a symlink; nothing copied"#),
    ] {
        let owner = Owner::fresh();
        let parent = owner.root.join("zone-folder");
        let folder = owner.root.join("request-folder");
        let outside = owner.root.join("outside");
        fs::create_dir(&folder).unwrap();
        if parent_link {
            fs::create_dir(&parent).unwrap();
            write(&outside, "out/app.bin", b"outside output");
            symlink(&outside, parent.join(link)).unwrap();
        } else {
            fs::create_dir(&outside).unwrap();
            write(&parent, &format!("{dir}/app.bin"), b"parent output");
            fs::create_dir_all(folder.join(link).parent().unwrap()).unwrap();
            symlink(&outside, folder.join(link)).unwrap();
        }
        assert_eq!(
            owner.system.clone_tree(&parent, &folder, dir),
            Refused { dir: dir.into(), why: why.into() }, "{case}",
        );
        if parent_link {
            assert_eq!(fs::symlink_metadata(folder.join(dir)).unwrap_err().kind(), std::io::ErrorKind::NotFound, "{case}");
        } else {
            assert_eq!(fs::read_dir(&outside).unwrap().count(), 0, "{case}");
        }
    }
}

#[cfg(target_os = "macos")]
#[test]
fn clone_tree_names_the_holder_it_cannot_make() {
    let mut failures = Vec::new();
    for (case, dir, obstacle, holder, error) in [
        ("file at build", "build/out", Some("build"), "build", Some("File exists (os error 17)")),
        ("file at a", "a/b/out", Some("a"), "a/b", Some("Not a directory (os error 20)")),
        ("missing folder root", "target", None, "", None),
    ] {
        let owner = Owner::fresh();
        let parent = owner.root.join("zone-folder");
        let folder = owner.root.join("request-folder");
        write(&parent, &format!("{dir}/app.bin"), b"parent output");
        if let Some(obstacle) = obstacle {
            write(&folder, obstacle, b"file");
        }
        let expected = match error {
            Some(error) => Refused {
                dir: dir.into(),
                why: format!("could not make {}: {error}; nothing copied", folder.join(holder).display()),
            },
            None => BuildDirClone::Shared { dir: dir.into() },
        };
        let actual = owner.system.clone_tree(&parent, &folder, dir);
        if actual != expected {
            failures.push(format!("{case}: expected {expected:?}, got {actual:?}"));
        }
        if error.is_none() {
            match fs::read(folder.join("target/app.bin")) {
                Ok(bytes) if bytes == b"parent output" => (),
                result => failures.push(format!("{case}: expected parent output, got {result:?}")),
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[cfg(target_os = "linux")]
#[test]
fn clone_tree_refuses_every_clone_on_linux() {
    let owner = Owner::fresh();
    let parent = owner.root.join("zone-folder");
    let folder = owner.root.join("request-folder");
    write(&parent, "target/app.bin", b"parent output");
    fs::create_dir(&folder).unwrap();
    assert_eq!(
        owner.system.clone_tree(&parent, &folder, "target"),
        Refused { dir: "target".into(), why: "clonefile(2) is macOS only; nothing copied".into() },
    );
    assert_eq!(fs::symlink_metadata(folder.join("target")).unwrap_err().kind(), std::io::ErrorKind::NotFound);
}

#[cfg(target_os = "macos")]
struct RestoreMode(PathBuf, fs::Permissions);

#[cfg(target_os = "macos")]
impl Drop for RestoreMode {
    fn drop(&mut self) {
        fs::set_permissions(&self.0, self.1.clone()).unwrap();
    }
}

#[cfg(target_os = "macos")]
fn permissions_enforced() -> bool {
    let owner = Owner::fresh();
    let probe = owner.root.join("probe");
    fs::create_dir(&probe).unwrap();
    let _guard = RestoreMode(probe.clone(), fs::metadata(&probe).unwrap().permissions());
    fs::set_permissions(&probe, fs::Permissions::from_mode(0o000)).unwrap();
    let enforced = fs::read_dir(&probe).is_err();
    if !enforced {
        eprintln!("skipped: permissions are not enforced for this user; read_dir succeeded on a 0o000 folder");
    }
    enforced
}

#[cfg(target_os = "macos")]
#[test]
fn clone_tree_refuses_a_folder_root_it_cannot_open() {
    if !permissions_enforced() {
        return;
    }
    let owner = Owner::fresh();
    let parent = owner.root.join("zone-folder");
    let folder = owner.root.join("request-folder");
    write(&parent, "target/app.bin", b"parent output");
    fs::create_dir(&folder).unwrap();
    let guard = RestoreMode(folder.clone(), fs::metadata(&folder).unwrap().permissions());
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o000)).unwrap();
    let actual = owner.system.clone_tree(&parent, &folder, "target");
    drop(guard);
    assert_eq!(
        actual,
        Refused {
            dir: "target".into(),
            why: format!("could not open {}: Permission denied (os error 13); nothing copied", folder.display()),
        },
    );
    assert_eq!(fs::symlink_metadata(folder.join("target")).unwrap_err().kind(), std::io::ErrorKind::NotFound);
}

#[cfg(target_os = "macos")]
#[test]
fn clone_tree_permission_outcomes() {
    if !permissions_enforced() {
        return;
    }

    let mut failures = Vec::new();
    for (case, dir, change_parent, mode, expected) in [
        ("parent can't be looked up", "build/out", true, 0o600,
            Some(BuildDirClone::Absent { dir: "build/out".into() })),
        ("seen but can't be opened", "target", true, 0o000,
            Some(Refused { dir: "target".into(), why: "clonefile refused: Permission denied (os error 13)".into() })),
        ("search-only folder ancestor", "build/out", false, 0o300,
            Some(BuildDirClone::Shared { dir: "build/out".into() })),
        ("search-only parent ancestor", "build/out", true, 0o100,
            Some(BuildDirClone::Shared { dir: "build/out".into() })),
        ("folder ancestor without search", "build/out", false, 0o600,
            Some(Refused { dir: "build/out".into(), why: "clonefile refused: Permission denied (os error 13)".into() })),
        ("deeper folder ancestor without search", "a/b/out", false, 0o600, None),
        ("unreadable file as the holder", "build/out", false, 0o000, None),
    ] {
        let owner = Owner::fresh();
        let parent = owner.root.join("zone-folder");
        let folder = owner.root.join("request-folder");
        write(&parent, &format!("{dir}/app.bin"), b"parent out");
        fs::create_dir(&folder).unwrap();
        let component = dir.split('/').next().unwrap();
        let changed = if change_parent { parent.join(component) } else { folder.join(component) };
        if case == "unreadable file as the holder" {
            write(&folder, "build", b"file");
        } else if !change_parent {
            fs::create_dir(&changed).unwrap();
        }
        let expected = expected.unwrap_or_else(|| Refused {
            dir: dir.into(),
            why: if case == "unreadable file as the holder" {
                format!("could not make {}: File exists (os error 17); nothing copied", folder.join("build").display())
            } else {
                format!("could not make {}: Permission denied (os error 13); nothing copied", folder.join("a/b").display())
            },
        });
        let guard = RestoreMode(changed.clone(), fs::metadata(&changed).unwrap().permissions());
        fs::set_permissions(&changed, fs::Permissions::from_mode(mode)).unwrap();
        let actual = owner.system.clone_tree(&parent, &folder, dir);
        drop(guard);
        if actual != expected {
            failures.push(format!("{case}: expected {expected:?}, got {actual:?}"));
        }
        check_permission_output(case, &folder, &expected, &mut failures);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[cfg(target_os = "macos")]
fn check_permission_output(case: &str, folder: &Path, expected: &BuildDirClone, failures: &mut Vec<String>) {
    if let BuildDirClone::Shared { dir } = expected {
        match fs::read(folder.join(dir).join("app.bin")) {
            Ok(bytes) if bytes == b"parent out" => (),
            result => failures.push(format!("{case}: expected parent out, got {result:?}")),
        }
    }
    if case == "folder ancestor without search" && fs::symlink_metadata(folder.join("build/out")).is_ok() {
        failures.push(format!("{case}: build/out exists"));
    }
    if case == "deeper folder ancestor without search" && fs::symlink_metadata(folder.join("a/b")).is_ok() {
        failures.push(format!("{case}: a/b exists"));
    }
    if case == "unreadable file as the holder" && !fs::symlink_metadata(folder.join("build")).is_ok_and(|m| m.is_file()) {
        failures.push(format!("{case}: build is not a regular file"));
    }
}

#[cfg(windows)]
#[test]
fn clone_tree_copies_output_on_windows() {
    use std::os::windows::fs::OpenOptionsExt;

    let owner = Owner::fresh();
    let outside = owner.root.join("outside");
    let parent = owner.root.join("zone-folder");
    let folder = owner.root.join("request-folder");
    write(&outside, "kept.txt", b"outside file");
    write(&parent, "target/debug/app.bin", b"original app");
    write(&parent, "target/note.txt", b"original note");
    owner.make_junction(&outside, &parent.join("target").join("outside"));
    fs::create_dir(&folder).unwrap();

    let held = fs::OpenOptions::new().read(true).share_mode(0).open(parent.join("target/note.txt")).unwrap();
    let result = owner.system.clone_tree(&parent, &folder, "target");
    assert!(matches!(&result, Refused { dir, why } if dir == "target" && why.contains("nothing copied")), "{result:?}");
    assert!(fs::symlink_metadata(folder.join("target")).is_err());
    drop(held);

    check_output(&owner, &parent, &folder, BuildDirClone::Copied { dir: "target".into() });
    assert!(fs::symlink_metadata(folder.join("target/outside")).is_err());
    assert_eq!(fs::read_dir(&outside).unwrap().count(), 1);
    assert_eq!(fs::read(outside.join("kept.txt")).unwrap(), b"outside file");
}
