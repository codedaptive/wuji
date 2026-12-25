// codechi:test rit
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::{symlink, PermissionsExt};

use land::guard_install_chained;
use wuji_system::System;

#[cfg(unix)]
use super::guard_install_fixture::{hook_mode, REFERENCE_TRANSACTION};
use super::guard_install_fixture::{git, refs, repo, CONFIG, PRE_PUSH};

#[cfg(unix)]
#[test]
fn guard_install_preserves_victims_and_links_at_old_fixed_temp_names() {
    let (_repo, root) = repo();
    let hooks = root.join(".git").join("hooks");
    let wuji = root.join(".git").join("wuji");
    fs::create_dir_all(&hooks).unwrap();
    fs::create_dir_all(&wuji).unwrap();
    let planted = [
        (hooks.join("pre-push.wuji-tmp"), root.join("victim-pre-push")),
        (hooks.join("reference-transaction.wuji-tmp"), root.join("victim-reference-transaction")),
        (wuji.join("guard.json.wuji-tmp"), root.join("victim-guard-json")),
    ];
    for (link, victim) in &planted {
        fs::write(victim, b"untouched\n").unwrap();
        symlink(victim, link).unwrap();
    }

    guard_install_chained(&git(&root), &System, &refs(), None, &[]).unwrap();

    for (link, victim) in &planted {
        assert_eq!(fs::read(victim).unwrap(), b"untouched\n", "victim {} was overwritten", victim.display());
        assert!(fs::symlink_metadata(link).unwrap().file_type().is_symlink(), "{} was replaced", link.display());
        assert_eq!(fs::read_link(link).unwrap(), *victim);
    }
    assert_eq!(fs::read_to_string(wuji.join("guard.json")).unwrap(), CONFIG);
    assert_eq!(fs::read_to_string(hooks.join("pre-push")).unwrap(), PRE_PUSH);
    assert_eq!(fs::read_to_string(hooks.join("reference-transaction")).unwrap(), REFERENCE_TRANSACTION);
    assert_eq!(hook_mode(&hooks.join("pre-push")), 0o755);
    assert_eq!(hook_mode(&hooks.join("reference-transaction")), 0o755);
    for path in [hooks.join("pre-push"), hooks.join("reference-transaction"), wuji.join("guard.json")] {
        assert!(fs::symlink_metadata(&path).unwrap().file_type().is_file(), "{} is not a regular file", path.display());
    }
}

#[test]
fn guard_install_leaves_no_temp_entries_after_clean_install() {
    let (_repo, root) = repo();

    guard_install_chained(&git(&root), &System, &refs(), None, &[]).unwrap();

    assert_eq!(fs::read_to_string(root.join(".git").join("wuji").join("guard.json")).unwrap(), CONFIG);
    for directory in [root.join(".git").join("hooks"), root.join(".git").join("wuji")] {
        for entry in fs::read_dir(&directory).unwrap() {
            let path = entry.unwrap().path();
            assert!(!path.file_name().unwrap().to_string_lossy().contains(".wuji-tmp"), "temp entry remains: {}", path.display());
        }
    }
}

#[test]
fn guard_install_does_not_reuse_crash_left_fixed_temp() {
    let (_repo, root) = repo();
    let hooks = root.join(".git").join("hooks");
    fs::create_dir_all(&hooks).unwrap();
    let stale = hooks.join("pre-push.wuji-tmp");
    fs::write(&stale, b"stale\n").unwrap();
    #[cfg(unix)]
    fs::set_permissions(&stale, fs::Permissions::from_mode(0o644)).unwrap();

    guard_install_chained(&git(&root), &System, &refs(), None, &[]).unwrap();

    assert_eq!(fs::read_to_string(hooks.join("pre-push")).unwrap(), PRE_PUSH);
    #[cfg(unix)]
    assert_eq!(hook_mode(&hooks.join("pre-push")), 0o755);
    assert!(fs::symlink_metadata(hooks.join("pre-push")).unwrap().file_type().is_file());
    assert_eq!(fs::read(&stale).unwrap(), b"stale\n");
    #[cfg(unix)]
    assert_eq!(hook_mode(&stale), 0o644);
}
