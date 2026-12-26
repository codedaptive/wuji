// codechi:test rit
use super::guard_world::{GuardWorld, OLD_PRE_PUSH, PRE_PUSH, REFERENCE_TRANSACTION, USER};
use gitio::Git;
use land::guard_uninstall;
use std::{fs, path::PathBuf};
use testkit::{raw_git, test_child, RawGitOpts, TestRepo};
use wuji_api::GitRepo;
use wuji_system::System;
use wuji_types::ConfigScope;

#[test]
fn uninstall_installed_hooks_and_repeat() {
    let world = GuardWorld::new();
    world.install(None).unwrap();
    fs::write(world.hooks.join("pre-push"), OLD_PRE_PUSH).unwrap();
    let foreign = world.hooks.join("pre-commit");
    fs::write(&foreign, USER).unwrap();
    let before = world.git.hooks_path_setting().unwrap();

    let removed = guard_uninstall(&world.git, &System).unwrap();
    assert_eq!(removed.removed, vec!["pre-push", "reference-transaction"]);
    assert_eq!(removed.chain, None);
    assert_eq!(removed.shared, None);
    let setting = removed.hooks_path.unwrap();
    assert_eq!(setting.value, world.hooks.to_str().unwrap());
    assert_eq!(setting.scope, ConfigScope::Local);
    assert_eq!(
        setting.origin.canonicalize().unwrap(),
        world.repo.path.join(".git/config").canonicalize().unwrap()
    );
    assert_eq!(world.git.hooks_path_setting().unwrap(), before);
    for name in ["reference-transaction", "pre-push"] {
        assert!(!world.hooks.join(name).exists(), "{name}");
    }
    assert_eq!(fs::read(&foreign).unwrap(), USER);
    assert!(!world.config().exists());

    let again = guard_uninstall(&world.git, &System).unwrap();
    assert!(again.removed.is_empty());
    assert_eq!(again.chain, None);
    assert_eq!(again.shared, None);
    assert_eq!(world.git.hooks_path_setting().unwrap(), before);
}

#[test]
fn uninstall_shared_hooks() {
    let home = TestRepo::new().unwrap();
    let config = home.path.join("external-config");
    let shared = home.path.join("shared-hooks");
    fs::create_dir(&shared).unwrap();
    raw_git(
        &home.path,
        &["config", "--file", config.to_str().unwrap(), "core.hooksPath", shared.to_str().unwrap()],
        &RawGitOpts::default(),
    );
    let config_bytes = fs::read(&config).unwrap();
    let output = test_child("land_restore::guard_hooks_path_uninstall::uninstall_shared_worker").unwrap()
        .env("HOME", &home.path)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", &config)
        .env_remove("GIT_CONFIG_SYSTEM")
        .env("UNINSTALL_SHARED_CONFIG", &config)
        .env("UNINSTALL_SHARED_FOLDER", &shared)
        .output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success() && stdout.contains("1 passed"), "{stdout}{}",
        String::from_utf8_lossy(&output.stderr));
    assert_eq!(fs::read(&config).unwrap(), config_bytes);
}

#[test]
#[ignore = "subprocess worker"]
fn uninstall_shared_worker() {
    let repo = TestRepo::new().unwrap();
    let git = Git::new(&repo.path);
    let shared = PathBuf::from(std::env::var_os("UNINSTALL_SHARED_FOLDER").unwrap());
    let config = PathBuf::from(std::env::var_os("UNINSTALL_SHARED_CONFIG").unwrap());
    fs::write(shared.join("reference-transaction"), REFERENCE_TRANSACTION).unwrap();
    fs::write(shared.join("pre-push"), PRE_PUSH).unwrap();
    fs::write(shared.join("pre-commit"), USER).unwrap();
    let guard = repo.path.join(".git/wuji/guard.json");
    fs::create_dir_all(guard.parent().unwrap()).unwrap();
    let guard_bytes = b"{\"origin_branch\":\"main\",\"integration_branch\":\"integration\",\"remote\":\"origin\",\
        \"chain\":\"repo-hooks\"}\n";
    fs::write(&guard, guard_bytes).unwrap();
    let before = git.hooks_path_setting().unwrap();
    let removed = guard_uninstall(&git, &System).unwrap();
    assert!(removed.removed.is_empty());
    assert_eq!(removed.chain, None);
    assert_eq!(removed.hooks_path, None);
    let result = removed.shared.unwrap();
    assert_eq!(result.hooks, vec!["pre-push", "reference-transaction"]);
    assert_eq!(result.setting.scope, ConfigScope::Global);
    assert_eq!(result.setting.value, shared);
    assert_eq!(result.setting.origin.canonicalize().unwrap(), config.canonicalize().unwrap());
    assert_eq!(result.setting.folder.canonicalize().unwrap(), shared.canonicalize().unwrap());
    assert_eq!(fs::read(shared.join("reference-transaction")).unwrap(), REFERENCE_TRANSACTION);
    assert_eq!(fs::read(shared.join("pre-push")).unwrap(), PRE_PUSH);
    assert_eq!(fs::read(shared.join("pre-commit")).unwrap(), USER);
    assert_eq!(fs::read(guard).unwrap(), guard_bytes);
    assert_eq!(git.hooks_path_setting().unwrap(), before);
}
