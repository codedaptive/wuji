use std::{collections::BTreeMap, fs, path::{Path, PathBuf}, process::{Command, Output, Stdio}, time::Duration};
use wuji_system::System;
use crate::support::{Config, OwnDir, ZoneConfig, write_fixture_rule, CHILD_ENV};
use folders::FolderSetup;
use gitio::Git;
use testkit::{raw_git, RawGitOpts, TestRepo};
use wuji_api::GitRepo;
use wuji_types::SweepEstimate;

pub struct Fixture {
    pub repo: TestRepo,
    pub tmp: OwnDir,
    pub git: Git,
    pub common: PathBuf,
    pub request: PathBuf,
    pub tries: PathBuf,
}

impl Fixture {
    pub fn new(receipts: bool) -> Self {
        Self::with_cap(receipts, wuji_types::DEFAULT_SIZE_CAP)
    }

    pub fn with_cap(receipts: bool, cap_bytes: u64) -> Self {
        let repo = TestRepo::new().unwrap();
        let tmp = OwnDir::new();
        fs::create_dir_all(repo.path.join("src/build")).unwrap();
        fs::write(repo.path.join("src/file"), "base\n").unwrap();
        fs::write(repo.path.join("src/build/tracked"), "base\n").unwrap();
        fs::write(repo.path.join("check.receipt"), "base\n").unwrap();
        git(&repo.path, &["add", "-A"]);
        git(&repo.path, &["commit", "-qm", "base"]);
        git(&repo.path, &["branch", "zone/core"]);
        let git = Git::new(&repo.path);
        let common = git.common_dir().unwrap();
        let config = Config {
            origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into(),
            zones: BTreeMap::from([("core".into(), ZoneConfig { paths: vec!["src".into()] })]),
            root_files: vec!["check.receipt".into()], build_dirs: vec!["build".into()],
            cap_bytes, floor_bytes: 0, formatter: None,
        };
        let rule: &[&str] = if receipts { &["--require-none", "--receipts", "check.receipt"] } else { &["--require-none"] };
        write_fixture_rule(&repo.path, &config, rule).unwrap();
        let request = repo.path.join("request-folder");
        let tries = repo.path.join("tries");
        oplog::recover(&git, &common).unwrap();
        let setup = FolderSetup { git: &git, path: request.clone(), floor_bytes: 0,
            sweep: SweepEstimate { bytes: 0, reason: None }, fs: &System, actor: "fixture".into() };
        let files = oplog::Files::at(&common);
        let log = oplog::Log::new(&git, files.store());
        folders::make_request_folder_waiting(&setup, &log, "core", "task", &paths(), wuji_types::LockWait { bound: Duration::ZERO, notify: &|_, _| {} }).unwrap();
        let f = Self { repo, tmp, git, common, request, tries };
        let saved = f.run(&f.request, &["save", "Start task"]);
        assert!(saved.status.success(), "{saved:?}");
        f
    }

    pub fn attempts(&self) {
        oplog::recover(&self.git, &self.common).unwrap();
        let setup = FolderSetup { git: &self.git, path: self.tries.clone(), floor_bytes: 0,
            sweep: SweepEstimate { bytes: 0, reason: None }, fs: &System, actor: "fixture".into() };
        let files = oplog::Files::at(&self.common);
        let log = oplog::Log::new(&self.git, files.store());
        folders::make_attempts_waiting(&setup, &log, "core", "task", &paths(), 2, wuji_types::LockWait { bound: Duration::ZERO, notify: &|_, _| {} }).unwrap();
        for n in 1..=2 {
            let dir = self.tries.join(format!("try-{n}"));
            fs::write(dir.join("src/file"), format!("attempt {n}\n")).unwrap();
            let saved = self.run(&dir, &["save", "Save attempt"]);
            assert!(saved.status.success(), "{saved:?}");
        }
    }

    pub fn run(&self, cwd: &Path, args: &[&str]) -> Output {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ccwuji"));
        cmd.current_dir(cwd).env_clear().envs(CHILD_ENV)
            .env("PATH", std::env::var_os("PATH").unwrap()).env("HOME", &self.repo.path)
            .env("USERPROFILE", &self.repo.path).env("TMPDIR", &self.tmp.0).env("TMP", &self.tmp.0)
            .env("TEMP", &self.tmp.0).env("CODETEAM_SESSION", "set-aside-test").stdin(Stdio::null())
            .arg("--json");
        if !matches!(args.first(), Some(&"save" | &"join")) { cmd.args(["--actor", "harness"]); }
        cmd.args(args).output().unwrap()
    }

    #[cfg(unix)]
    pub fn run_lock_lost(&self, cwd: &Path, args: &[&str], lock: &Path) -> Output {
        use crate::support::pass_testkit_real_git;
        use testkit::{path_with_first, write_git_path_shim};

        let bin = self.tmp.0.join("git-shim");
        fs::create_dir_all(&bin).unwrap();
        write_git_path_shim(&bin, b"rm -f \"$WUJI_TEST_LOCK\"\nexec \"$real_git\" \"$@\"\n").unwrap();
        let mut command = Command::new(env!("CARGO_BIN_EXE_ccwuji"));
        command.current_dir(cwd).env_clear().envs(CHILD_ENV)
            .env("PATH", path_with_first(&bin)).env("WUJI_TEST_LOCK", lock)
            .env("HOME", &self.repo.path).env("USERPROFILE", &self.repo.path)
            .env("TMPDIR", &self.tmp.0).env("TMP", &self.tmp.0).env("TEMP", &self.tmp.0)
            .env("CODETEAM_SESSION", "set-aside-test").stdin(Stdio::null())
            .args(["--json", "--actor", "harness"]).args(args);
        pass_testkit_real_git(&mut command);
        command.output().unwrap()
    }

    pub fn assert_clean(&self, path: &Path) {
        assert!(!path.exists(), "{} still exists", path.display());
        let prefix = format!(".{}.wuji-set-aside.", path.file_name().unwrap().to_string_lossy());
        assert!(!fs::read_dir(path.parent().unwrap()).unwrap().any(|e| e.unwrap().file_name().to_string_lossy().starts_with(&prefix)));
        let records = self.common.join("wuji/set-aside");
        assert!(!records.exists() || fs::read_dir(records).unwrap().next().is_none());
    }
}

fn paths() -> Vec<String> { vec!["src".into(), "check.receipt".into()] }
pub fn git(path: &Path, args: &[&str]) { raw_git(path, args, &RawGitOpts::default()); }
pub fn stdout(out: &Output) -> String { String::from_utf8_lossy(&out.stdout).into_owned() }
