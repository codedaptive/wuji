// codechi:test rit
//! CLI run_guard_install -> Land check_hooks_path/guard_install_chained -> Gitio, then Git's installed
//! reference-transaction hook -> CLI run_guard_hook -> Land guard_decide_with_packs from a different linked worktree.
//! The actual Cargo binary folder is first on install's PATH, and a folder whose `ccwuji` is this build is first on
//! git's; the fixture owns every repository, worktree and hook.

use crate::child_env_report::child_env_report;
use crate::json::check;
use crate::hook_bin::hook_bin;
use crate::support::{raw, Fixture, OwnDir, CHILD_ENV};
use std::path::Path;
use std::process::{Command, Stdio};
use testkit::path_with_first;
use wuji_api::GitRepo;

fn git(fixture: &Fixture, bin: &Path, cwd: &Path, args: &[&str]) -> Command {
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(cwd).args(args)
        .env_clear().envs(CHILD_ENV)
        .env("LC_ALL", "C").env("PATH", path_with_first(bin))
        .env("HOME", &fixture.root).env("USERPROFILE", &fixture.root).env("TMPDIR", &fixture.tmp.0)
        .env("TMP", &fixture.tmp.0).env("TEMP", &fixture.tmp.0)
        .stdin(Stdio::null());
    cmd
}

fn git_ok(fixture: &Fixture, bin: &Path, cwd: &Path, args: &[&str]) -> (String, String) {
    let mut cmd = git(fixture, bin, cwd, args);
    let output = cmd.output().unwrap();
    let env = child_env_report(&cmd);
    assert!(output.status.success(), "git {args:?}: {output:?}\n{env}");
    (String::from_utf8(output.stdout).unwrap().trim_end_matches('\n').to_string(), env)
}

#[test]
fn absolute_hooks_installed_from_one_linked_worktree_guard_a_second_linked_worktree() {
    let tmp = OwnDir::new();
    let bin = hook_bin(&tmp.0);
    let fixture = Fixture::new();
    let old = fixture.base.as_str();
    let new = fixture.commit(&fixture.base, &[("src/file", b"second commit\n")], "second\n");
    assert_ne!(new, fixture.base);
    raw(&fixture.git, &["update-ref", "refs/heads/integration", old]);
    raw(&fixture.git, &["update-ref", "refs/heads/probe", old]);
    let hooks = fixture.root.join("shared hooks");
    assert!(hooks.is_absolute());
    raw(&fixture.git, &["config", "core.hooksPath", hooks.to_str().unwrap()]);

    let binary = Path::new(env!("CARGO_BIN_EXE_ccwuji")).canonicalize().unwrap();
    let mut install = fixture.command(&fixture.zone, &["--actor", "harness", "--json", "guard", "install"]);
    install.env("PATH", path_with_first(binary.parent().unwrap()));
    let installed = install.output().unwrap();
    let install_env = child_env_report(&install);
    assert_eq!(installed.status.code(), Some(0), "{installed:?}\n{install_env}");
    let report = check(installed, "guard", 0, "installed");
    assert_eq!(report.text("hooks_dir"), hooks.to_str().unwrap(), "{install_env}");
    assert_eq!(std::fs::read_to_string(hooks.join("reference-transaction")).unwrap(),
        "#!/bin/sh\nexec ccwuji guard-hook reference-transaction \"$@\"\n");
    assert!(!fixture.common.join("hooks/reference-transaction").exists());

    let second = fixture.root.join("second linked worktree");
    git_ok(&fixture, &bin, fixture.git.repo(), &["worktree", "add", "-b", "second", second.to_str().unwrap()]);
    assert!(fixture.zone.join(".git").is_file());
    assert!(second.join(".git").is_file());
    assert_ne!(fixture.zone, second);
    let (common, env) = git_ok(&fixture, &bin, &second, &["rev-parse", "--path-format=absolute", "--git-common-dir"]);
    assert_eq!(Path::new(&common), fixture.common, "{env}");
    let (configured, env) = git_ok(&fixture, &bin, &second, &["config", "--type=path", "--get", "core.hooksPath"]);
    assert_eq!(configured, hooks.to_str().unwrap(), "{env}");
    let (integration, env) = git_ok(&fixture, &bin, &second, &["rev-parse", "refs/heads/integration"]);
    assert_eq!(integration, old, "{env}");

    git_ok(&fixture, &bin, &second, &["update-ref", "refs/heads/probe", new.as_str(), old]);
    let (probe, env) = git_ok(&fixture, &bin, &second, &["rev-parse", "refs/heads/probe"]);
    assert_eq!(probe, new.as_str(), "{env}");
    let mut refused_cmd = git(&fixture, &bin, &second, &["update-ref", "refs/heads/integration", new.as_str(), old]);
    let refused = refused_cmd.output().unwrap();
    let env = child_env_report(&refused_cmd);
    assert!(!refused.status.success(), "unguarded second-worktree move: {refused:?}\n{env}");
    let stderr = String::from_utf8(refused.stderr).unwrap();
    assert!(stderr.starts_with(concat!(
        "only Wuji moves refs/heads/integration\n",
        "owner: the landing surface: ccwuji land and ccwuji publish\n",
        "next: bring your work in with `ccwuji join`, or ask for a landing\n",
    )), "{stderr}\n{env}");
    for cwd in [&second, &fixture.zone] {
        let (integration, env) = git_ok(&fixture, &bin, cwd, &["rev-parse", "refs/heads/integration"]);
        assert_eq!(integration, old, "{cwd:?}\n{env}");
    }
}
