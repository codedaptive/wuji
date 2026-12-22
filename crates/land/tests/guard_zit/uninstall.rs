// codechi:test rit
use super::fixture::{refs, Fixture, NEW, OLD, USER};
use gitio::{ConfigScope, Git};
use land::{guard_install_chained, guard_uninstall, GuardError};
use std::fs;
use testkit::{test_child, TestRepo};

#[test]
fn uninstall_installed_hooks_and_repeat() {
    let fixture = Fixture::new();
    guard_install_chained(&fixture.git, &refs(), None, &[]).unwrap();
    fixture.write(1, OLD[1]);
    let foreign = fixture.hooks.join("pre-commit");
    fs::write(&foreign, USER).unwrap();
    let config = fixture.repo.path.join(".git/wuji/guard.json");
    let before = fixture.git.hooks_path_setting().unwrap();

    let removed = guard_uninstall(&fixture.git).unwrap();
    assert_eq!(removed.removed, vec!["pre-push", "reference-transaction"]);
    assert_eq!(removed.chain, None);
    assert_eq!(removed.shared, None);
    let setting = removed.hooks_path.unwrap();
    assert_eq!(setting.value, fixture.hooks.to_str().unwrap());
    assert_eq!(setting.scope, ConfigScope::Local);
    assert_eq!(setting.origin.canonicalize().unwrap(), fixture.repo.path.join(".git/config").canonicalize().unwrap());
    assert_eq!(fixture.git.hooks_path_setting().unwrap(), before);
    assert_eq!(fixture.read(0), None);
    assert_eq!(fixture.read(1), None);
    assert_eq!(fs::read(&foreign).unwrap(), USER);
    assert!(!config.exists());

    let again = guard_uninstall(&fixture.git).unwrap();
    assert!(again.removed.is_empty());
    assert_eq!(again.chain, None);
    assert_eq!(again.shared, None);
    assert_eq!(fixture.git.hooks_path_setting().unwrap(), before);
}

#[test]
fn uninstall_chained_hooks() {
    let fixture = Fixture::new();
    let chain = fixture.repo.path.join("repo-hooks");
    fs::create_dir(&chain).unwrap();
    for name in ["pre-commit", "commit-msg"] {
        fs::write(chain.join(name), USER).unwrap();
    }
    guard_install_chained(&fixture.git, &refs(), Some("repo-hooks"), &[]).unwrap();
    let removed = guard_uninstall(&fixture.git).unwrap();
    assert_eq!(removed.removed, vec!["commit-msg", "pre-commit", "pre-push", "reference-transaction"]);
    assert_eq!(removed.chain.as_deref(), Some("repo-hooks"));
    assert_eq!(removed.shared, None);
    for name in ["commit-msg", "pre-commit", "pre-push", "reference-transaction"] {
        assert!(!fixture.hooks.join(name).exists(), "{name}");
    }
    assert!(!fixture.repo.path.join(".git/wuji/guard.json").exists());
    for name in ["pre-commit", "commit-msg"] {
        assert_eq!(fs::read(chain.join(name)).unwrap(), USER);
    }
}

#[test]
fn uninstall_shared_hooks() {
    let home = TestRepo::new().unwrap();
    let config = home.path.join("external-config");
    let shared = home.path.join("shared-hooks");
    fs::create_dir(&shared).unwrap();
    fs::write(&config, format!("[core]\n\thooksPath = {}\n", shared.display())).unwrap();
    let output = test_child("uninstall::shared_worker").unwrap()
        .env("HOME", &home.path)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", &config)
        .env_remove("GIT_CONFIG_SYSTEM")
        .env("UNINSTALL_SHARED_CONFIG", &config)
        .env("UNINSTALL_SHARED_FOLDER", &shared)
        .output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success() && stdout.contains("1 passed"), "{stdout}{}", String::from_utf8_lossy(&output.stderr));
}

#[test]
#[ignore = "subprocess worker"]
fn shared_worker() {
    let repo = TestRepo::new().unwrap();
    let git = Git::new(&repo.path);
    let shared = std::path::PathBuf::from(std::env::var_os("UNINSTALL_SHARED_FOLDER").unwrap());
    let config = std::path::PathBuf::from(std::env::var_os("UNINSTALL_SHARED_CONFIG").unwrap());
    fs::write(shared.join("reference-transaction"), NEW[0]).unwrap();
    fs::write(shared.join("pre-push"), NEW[1]).unwrap();
    fs::write(shared.join("pre-commit"), USER).unwrap();
    let guard = repo.path.join(".git/wuji/guard.json");
    fs::create_dir_all(guard.parent().unwrap()).unwrap();
    let guard_bytes = b"{\"origin_branch\":\"main\",\"integration_branch\":\"integration\",\"remote\":\"origin\",\"chain\":\"repo-hooks\"}\n";
    fs::write(&guard, guard_bytes).unwrap();
    let before = git.hooks_path_setting().unwrap();
    let removed = guard_uninstall(&git).unwrap();
    assert!(removed.removed.is_empty());
    assert_eq!(removed.chain, None);
    assert_eq!(removed.hooks_path, None);
    let result = removed.shared.unwrap();
    assert_eq!(result.hooks, vec!["pre-push", "reference-transaction"]);
    assert_eq!(result.setting.scope, ConfigScope::Global);
    assert_eq!(result.setting.value, shared);
    assert_eq!(result.setting.origin.canonicalize().unwrap(), config.canonicalize().unwrap());
    assert_eq!(result.setting.folder.canonicalize().unwrap(), shared.canonicalize().unwrap());
    assert_eq!(fs::read(shared.join("reference-transaction")).unwrap(), NEW[0]);
    assert_eq!(fs::read(shared.join("pre-push")).unwrap(), NEW[1]);
    assert_eq!(fs::read(shared.join("pre-commit")).unwrap(), USER);
    assert_eq!(fs::read(guard).unwrap(), guard_bytes);
    assert_eq!(git.hooks_path_setting().unwrap(), before);
}

#[cfg(unix)]
#[test]
fn uninstall_undeletable_config_finishes_on_retry() {
    use std::os::unix::fs::PermissionsExt;
    let fixture = Fixture::new();
    guard_install_chained(&fixture.git, &refs(), None, &[]).unwrap();
    let dir = fixture.repo.path.join(".git/wuji");
    let config = dir.join("guard.json");
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o555)).unwrap();
    let result = guard_uninstall(&fixture.git);
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o755)).unwrap();
    assert!(matches!(result, Err(GuardError::Io { path, .. }) if path == config));
    assert_eq!(fixture.read(0), None);
    assert_eq!(fixture.read(1), None);
    assert!(config.exists());
    let retry = guard_uninstall(&fixture.git).unwrap();
    assert!(retry.removed.is_empty());
    assert_eq!(retry.chain, None);
    assert_eq!(retry.shared, None);
    assert!(!config.exists());
}

#[test]
fn uninstall_corrupt_config() {
    let fixture = Fixture::new();
    guard_install_chained(&fixture.git, &refs(), None, &[]).unwrap();
    let config = fixture.repo.path.join(".git/wuji/guard.json");
    fs::write(&config, b"not json\n").unwrap();

    let removed = guard_uninstall(&fixture.git).unwrap();
    assert_eq!(removed.removed, vec!["pre-push", "reference-transaction"]);
    assert_eq!(removed.chain, None);
    assert_eq!(removed.shared, None);
    assert_eq!(fixture.read(0), None);
    assert_eq!(fixture.read(1), None);
    assert!(!config.exists());

    let again = guard_uninstall(&fixture.git).unwrap();
    assert!(again.removed.is_empty());
    assert_eq!(again.chain, None);
}
