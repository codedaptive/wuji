use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::Duration;

#[path = "keep_shape.rs"]
mod keep_shape;
use keep_shape::KeepShape;
use wuji_system::System;
use crate::support::{fixture_template, Config, OwnDir, RepoDir, ZoneConfig, with_op_log, with_store, write_fixture_config, CHILD_ENV};
use folders::FolderSetup;
use gitio::Git;
use wuji_api::{GitRefs, GitRepo, LogOps};
use wuji_types::{Oid, OpRecord, SweepEstimate, TRYSNAP_REF_PREFIX};
use testkit::{raw_git, RawGitOpts};
#[cfg(unix)]
use {
    crate::support::pass_testkit_real_git,
    std::os::unix::process::{CommandExt, ExitStatusExt},
    testkit::{path_with_first, run_with_kill_gate, test_child, write_git_path_kill_shim, KillPoint},
};

pub(crate) const ACTOR: &str = "harness";
pub(crate) const REQUEST: &str = "refs/heads/req/core/task";
pub(crate) const TRY_PREFIX: &str = "refs/heads/try/core/task/";

pub(crate) struct Fixture {
    pub(crate) repo: RepoDir,
    pub(crate) tmp: OwnDir,
    pub(crate) git: Git,
    pub(crate) common: PathBuf,
    pub(crate) request: PathBuf,
    dir: PathBuf,
    pub(crate) request_tip: Oid,
    pub(crate) tips: Vec<Oid>,
    trysnaps: Vec<Oid>,
}

impl Fixture {
    pub(crate) fn new() -> Self {
        fixture_template::<KeepShape>()
    }

    fn fresh() -> Self {
        let repo = RepoDir::test();
        let tmp = OwnDir::new();
        let git = Git::new(&repo.path);
        fs::create_dir_all(repo.path.join("src/a")).unwrap();
        fs::create_dir_all(repo.path.join("src/b")).unwrap();
        fs::write(repo.path.join("Cargo.toml"), b"[workspace]\n").unwrap();
        fs::write(repo.path.join("src/a/a.txt"), b"a\n").unwrap();
        fs::write(repo.path.join("src/b/b.txt"), b"b\n").unwrap();
        raw_git(&repo.path, &["add", "-A"], &RawGitOpts::default());
        raw_git(&repo.path, &["commit", "-qm", "base"], &RawGitOpts::default());
        let base = git.rev_parse("HEAD").unwrap().unwrap();
        raw_git(&repo.path, &["branch", "zone/core", base.as_str()], &RawGitOpts::default());
        let common = git.common_dir().unwrap();
        write_fixture_config(git.repo(), &Config {
            origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into(),
            zones: BTreeMap::from([("core".into(), ZoneConfig { paths: vec!["src".into()] })]),
            root_files: vec!["Cargo.toml".into()], build_dirs: vec![], cap_bytes: wuji_types::DEFAULT_SIZE_CAP,
            floor_bytes: 0, formatter: None,
        }).unwrap();
        let request = repo.path.join("request-folder");
        let dir = repo.path.join("tries");
        let paths: Vec<String> = vec!["src/a".into(), "Cargo.toml".into()];
        let request_tip = with_op_log(&git, &common, |log| {
            log.recover().unwrap();
            folders::make_request_folder_waiting(&setup(&git, &request), log, "core", "task", &paths, wuji_types::LockWait { bound: Duration::ZERO, notify: &|_, _| {} }).unwrap();
            save(&repo.path, &tmp.0, &request, "Start the task");
            let request_tip = git.read_ref(REQUEST).unwrap().unwrap();
            log.recover().unwrap();
            folders::make_attempts_waiting(&setup(&git, &dir), log, "core", "task", &paths, 2, wuji_types::LockWait { bound: Duration::ZERO, notify: &|_, _| {} }).unwrap();
            request_tip
        });
        let mut tips = Vec::new();
        let mut trysnaps = Vec::new();
        for (k, content) in [(1, "one\n"), (2, "two\n")] {
            let folder = dir.join(format!("try-{k}"));
            fs::write(folder.join("src/a/a.txt"), content).unwrap();
            save(&repo.path, &tmp.0, &folder, &format!("Attempt {k}"));
            let tip = git.read_ref(&format!("{TRY_PREFIX}{k}")).unwrap().unwrap();
            assert_ne!(tip, request_tip, "attempt {k}'s save commits on its try branch");
            tips.push(tip);
            trysnaps.push(git.read_ref(&format!("{TRYSNAP_REF_PREFIX}core/task/{k}")).unwrap().unwrap());
        }
        Self { repo, tmp, git, common, request, dir, request_tip, tips, trysnaps }
    }

    pub(crate) fn branch_only_attempt(&self, k: u32) {
        raw_git(self.git.repo(), &["update-ref", &format!("{TRY_PREFIX}{k}"), self.request_tip.as_str()],
            &RawGitOpts::default());
    }

    pub(crate) fn keep(&self, k: u32) -> Output {
        command(&self.repo.path, &self.tmp.0, &self.request)
            .args(["--actor", ACTOR, "--json", "folder", "keep", &k.to_string()]).output().unwrap()
    }

    pub(crate) fn try_folder(&self, k: usize) -> PathBuf {
        self.dir.join(format!("try-{k}"))
    }

    pub(crate) fn assert_kept_two(&self, out: &str) {
        assert_eq!(self.git.read_ref(REQUEST).unwrap(), Some(self.tips[1].clone()), "{out}");
        assert_eq!(fs::read(self.request.join("src/a/a.txt")).unwrap(), b"two\n", "{out}");
        assert!(!self.try_folder(1).exists(), "{out}");
        assert!(!self.try_folder(2).exists(), "{out}");
        assert!(self.git.list_refs(TRY_PREFIX).unwrap().is_empty(), "{out}");
        for k in 1..=2 {
            let trysnap = self.git.read_ref(&format!("{TRYSNAP_REF_PREFIX}core/task/{k}")).unwrap();
            assert_eq!(trysnap, Some(self.trysnaps[k - 1].clone()), "trysnap {k}: {out}");
        }
    }

    pub(crate) fn assert_nothing_changed(&self, before: usize, out: &str) {
        assert_eq!(self.git.read_ref(REQUEST).unwrap(), Some(self.request_tip.clone()), "{out}");
        for k in 1..=2 {
            assert!(self.try_folder(k).exists(), "try-{k}: {out}");
            let tip = self.git.read_ref(&format!("{TRY_PREFIX}{k}")).unwrap();
            assert_eq!(tip, Some(self.tips[k - 1].clone()), "try {k}: {out}");
        }
        assert_eq!(ops(&self.common).len(), before, "{out}");
    }
}

fn save(root: &Path, tmp: &Path, folder: &Path, sentence: &str) {
    let saved = command(root, tmp, folder).args(["save", sentence]).output().unwrap();
    assert!(saved.status.success(), "fixture save in {}: {}", folder.display(), text(&saved));
}

fn setup<'a>(git: &'a Git, path: &Path) -> FolderSetup<'a, Git> {
    FolderSetup {
        git, path: path.into(), floor_bytes: 0, sweep: SweepEstimate { bytes: 0, reason: None },
        fs: &System, actor: "fixture".into(),
    }
}

pub(crate) fn command(root: &Path, tmp: &Path, cwd: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_ccwuji"));
    command.current_dir(cwd).env_clear().envs(CHILD_ENV)
        .env("PATH", std::env::var_os("PATH").unwrap()).env("HOME", root).env("USERPROFILE", root).env("TMPDIR", tmp)
        .env("TMP", tmp).env("TEMP", tmp)
        .env("CODETEAM_SESSION", "folder-keep-test").stdin(Stdio::null());
    command
}

pub(crate) fn text(output: &Output) -> String {
    format!("{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr))
}

pub(crate) fn ops(common: &Path) -> Vec<OpRecord> {
    with_store(common, oplog::read_op_log_in).unwrap().records
}

#[cfg(unix)]
#[test]
#[ignore = "worker execs ccwuji under the kill gate"]
fn keep_worker() {
    let root = PathBuf::from(std::env::var_os("WUJI_TEST_ROOT").unwrap());
    let tmp = PathBuf::from(std::env::var_os("WUJI_TEST_TMP").unwrap());
    let request = PathBuf::from(std::env::var_os("WUJI_TEST_REQUEST").unwrap());
    let mut ccwuji = command(&root, &tmp, &request);
    ccwuji.args(["--actor", ACTOR, "--json", "folder", "keep", "2"]).env("PATH", std::env::var_os("WUJI_TEST_PATH").unwrap());
    for name in ["TESTKIT_GATE_RELEASE", "TESTKIT_GATE_ACK", "TESTKIT_GATE_ARMED"] {
        ccwuji.env(name, std::env::var_os(name).unwrap());
    }
    pass_testkit_real_git(&mut ccwuji);
    panic!("exec ccwuji: {}", ccwuji.exec());
}

#[cfg(unix)]
pub(crate) fn app(fx: &Fixture, args: &[&str]) -> Output {
    command(&fx.repo.path, &fx.tmp.0, &fx.request).args(args).output().unwrap()
}

#[cfg(unix)]
pub(crate) fn killed_keep(with_undo_step: bool) -> Fixture {
    let mut fx = Fixture::new();
    if with_undo_step {
        fs::write(fx.request.join("Cargo.toml"), b"[workspace]\n# request work\n").unwrap();
        let saved = app(&fx, &["save", "Save request work"]);
        assert_eq!(saved.status.code(), Some(0), "{saved:?}");
        fx.request_tip = fx.git.read_ref(REQUEST).unwrap().unwrap();
        for k in 1..=2 {
            let folder = fx.try_folder(k);
            raw_git(&folder, &["rebase", fx.request_tip.as_str()], &RawGitOpts::default());
            let saved = command(&fx.repo.path, &fx.tmp.0, &folder).args(["save", "Save rebased attempt"]).output().unwrap();
            assert_eq!(saved.status.code(), Some(0), "{saved:?}");
            fx.tips[k - 1] = fx.git.read_ref(&format!("refs/heads/try/core/task/{k}")).unwrap().unwrap();
        }
    }
    let shimbin = fx.repo.path.join("shimbin");
    fs::create_dir(&shimbin).unwrap();
    write_git_path_kill_shim(&shimbin, 1, KillPoint::After).unwrap();
    let mut worker = test_child("keep_fixture::keep_worker").unwrap();
    worker.env("WUJI_TEST_ROOT", &fx.repo.path).env("WUJI_TEST_TMP", &fx.tmp.0)
        .env("WUJI_TEST_REQUEST", &fx.request).env("WUJI_TEST_PATH", path_with_first(&shimbin));
    let killed = run_with_kill_gate(&mut worker, &fx.repo.path).unwrap();
    assert_eq!(killed.status.signal(), Some(9), "{killed:?}");
    assert_eq!(fx.git.read_ref(REQUEST).unwrap(), Some(fx.tips[1].clone()));
    assert_eq!(fs::read(fx.request.join("src/a/a.txt")).unwrap(), b"a\n");
    fx
}

#[cfg(unix)]
pub(crate) fn assert_finished(fx: &Fixture) {
    assert_eq!(fs::read(fx.request.join("src/a/a.txt")).unwrap(), b"two\n", "keep's folder move was not finished");
    assert_eq!(fx.git.read_ref(REQUEST).unwrap(), Some(fx.tips[1].clone()), "request branch moved off kept tip");
    let opts = RawGitOpts::default();
    let index = raw_git(&fx.request, &["write-tree"], &opts).stdout;
    let tree = raw_git(&fx.request, &["rev-parse", &format!("{}^{{tree}}", fx.tips[1])], &opts).stdout;
    assert_eq!(index, tree, "index does not match kept tip");
}
