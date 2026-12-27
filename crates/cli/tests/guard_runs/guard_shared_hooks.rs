// codechi:test rit
use std::{collections::BTreeMap, fs, path::{Path, PathBuf}, process::{Command, Output, Stdio}};

use crate::guard_host_env::GuardHostEnv;
use crate::{json::{check, Value}, support::{Config, OwnDir, ZoneConfig, write_fixture_config, ChildEnv}};
use testkit::{raw_git, RawGitOpts, TestRepo};

fn repo() -> (TestRepo, PathBuf, PathBuf, PathBuf) {
    let repo = TestRepo::new().unwrap();
    let root = wuji_types::git_path(&repo.path.canonicalize().unwrap());
    write_fixture_config(&root, &Config {
        origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into(),
        zones: BTreeMap::from([("core".into(), ZoneConfig { paths: vec!["src/a".into()] })]),
        root_files: vec!["Cargo.toml".into()], build_dirs: vec![], cap_bytes: wuji_types::DEFAULT_SIZE_CAP,
        floor_bytes: 0, formatter: None,
    }).unwrap();
    let folder = root.join("shared-hooks");
    fs::create_dir(&folder).unwrap();
    let folder = wuji_types::git_path(&folder.canonicalize().unwrap());
    let global = root.join("global-config");
    raw_git(&root, &["config", "--file", global.to_str().unwrap(), "core.hooksPath", folder.to_str().unwrap()], &RawGitOpts::default());
    let global = wuji_types::git_path(&global.canonicalize().unwrap());
    (repo, root, folder, global)
}

fn guard(root: &Path, global: Option<&Path>, sub: &str) -> Output {
    let tmp = OwnDir::new();
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_ccwuji"));
    cmd.current_dir(root).env_clear().envs(GuardHostEnv).envs(ChildEnv)
        .env("PATH", std::env::var_os("PATH").unwrap()).env("HOME", root).env("USERPROFILE", root)
        .env("TMPDIR", &tmp.0).env("TMP", &tmp.0).env("TEMP", &tmp.0)
        .env("CODETEAM_SESSION", "guard-shared-test").stdin(Stdio::null())
        .args(["--actor", "harness", "--json", "guard", sub]);
    if let Some(global) = global { cmd.env("GIT_CONFIG_GLOBAL", global); }
    cmd.output().unwrap()
}

fn shared_fields(folder: &Path, global: &Path, own: &Path) -> Vec<(String, Value)> {
    [("hooks_path", folder), ("origin", global), ("folder", folder), ("own_folder", own)]
        .into_iter().map(|(k, v)| (k.into(), Value::Text(v.to_str().unwrap().into())))
        .chain([("scope".into(), Value::Text("global".into()))]).collect()
}

fn lines(folder: &Path, global: &Path) -> [String; 3] {
    [
        format!("core.hooksPath is \"{}\", set in the global git config ({}): every repository that uses that config shares the hooks folder {}", folder.display(), global.display(), folder.display()),
        "the guard's hooks there would run in each of those repositories, and in each one where Wuji is not set up git would refuse every ref update, every commit and even git init".into(),
        "to guard this repository alone, give it a hooks folder of its own; --chain <folder> keeps the shared folder's hooks running here after the guard allows a move".into(),
    ]
}

fn next(folder: &Path, own: &Path) -> String {
    format!("git config core.hooksPath {}, then ccwuji guard install --actor <name> --chain {}", own.display(), folder.display())
}

#[test]
fn guard_install_shared_hooks_refuses_without_writing() {
    let (_repo, root, folder, global) = repo();
    let own = root.join(".git").join("hooks");
    let report = check(guard(&root, Some(&global), "install"), "guard", 3, "shared-hooks-folder");
    let [first, second, guidance] = lines(&folder, &global);
    assert_eq!(report.strings("lines"), [first, second, "nothing was written".into(), guidance,
        "more: \"Using Wuji across many repositories\" in Wuji's README".into()]);
    assert_eq!(report.text("owner"), format!("the global git config ({})", global.display()));
    assert_eq!(report.text("next"), next(&folder, &own));
    for (key, value) in shared_fields(&folder, &global, &own) {
        let Value::Text(value) = value else { unreachable!() };
        assert_eq!(report.text(&key), value);
    }
    for dir in [&folder, &own] {
        for hook in ["reference-transaction", "pre-push"] { assert!(!dir.join(hook).exists()); }
    }
    assert!(!root.join(".git/wuji/guard.json").exists());
}

fn assert_status(root: &Path, folder: &Path, global: &Path, installed: bool) {
    let own = root.join(".git").join("hooks");
    let report = check(guard(root, Some(global), "status"), "guard", 0, "shared-hooks-folder");
    let [first, second, guidance] = lines(folder, global);
    let last = if installed { "the guard's hooks are in that shared folder now" }
        else { "ccwuji guard install will refuse it until this repository has a hooks folder of its own" };
    // The fixture config's evidence rule has both lists empty, so status ends with that line (SPEC-cli 06).
    assert_eq!(report.strings("lines"), [first, second, guidance, last.into(),
        "no evidence required by this repository's rule".into()]);
    let mut expected_next = next(folder, &own);
    if installed { expected_next.push_str(&format!(", then delete the hooks whose last line is exec ccwuji guard-hook from {} once no other guarded repository uses it", folder.display())); }
    assert_eq!(report.text("next"), expected_next);
    let fields = report.object("shared");
    let expected = shared_fields(folder, global, &own);
    assert_eq!(fields.len(), expected.len());
    for field in expected { assert!(fields.contains(&field), "missing {field:?}: {fields:?}"); }
    assert!(report.is_null("relative"));
    assert_eq!(report.text("hooks_dir"), folder.to_str().unwrap());
    assert_eq!(report.text("reference_transaction"), if installed { "wuji" } else { "missing" });
    assert_eq!(report.text("pre_push"), if installed { "wuji" } else { "missing" });
    if !installed {
        assert!(report.is_null("origin_branch"));
        assert!(report.is_null("integration_branch"));
        assert!(report.is_null("remote"));
    }
}

#[test]
fn guard_status_shared_hooks_without_guard() {
    let (_repo, root, folder, global) = repo();
    assert_status(&root, &folder, &global, false);
}

#[test]
fn guard_status_shared_hooks_with_guard() {
    let (_repo, root, folder, global) = repo();
    raw_git(&root, &["config", "core.hooksPath", folder.to_str().unwrap()], &RawGitOpts::default());
    check(guard(&root, None, "install"), "guard", 0, "installed");
    raw_git(&root, &["config", "--unset", "core.hooksPath"], &RawGitOpts::default());
    assert_status(&root, &folder, &global, true);
}
