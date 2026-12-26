use super::{configure_main, fixture_template, main_repo, oid, raw, setup, stdin, with_op_log, with_store, write, write_fixture_config, zone_paths, Config, MainShape, OwnDir, CHILD_ENV, REQUEST, ZONE};
use crate::json::{check, Report};
use gitio::Git;
use std::{fs, path::{Path, PathBuf}, process::{Command, Output, Stdio}, time::Duration};
use testkit::{raw_git, RawGitOpts};
use wuji_api::{GitRefs, GitRepo, LogOps};
use wuji_system::System;
use wuji_types::{HeldLockError, LockName, Oid};

pub struct Fixture {
    pub root: PathBuf, pub git: Git, pub common: PathBuf, pub request: PathBuf, pub zone: PathBuf,
    pub base: Oid, pub init_args: Config, pub(super) _owned: OwnDir,
    pub tmp: OwnDir,
}
impl Fixture {
    pub fn new() -> Self {
        fixture_template::<MainShape>()
    }
    pub(crate) fn fresh() -> Self {
        let (owned, git, base) = main_repo(); let root = owned.0.clone(); let common = git.common_dir().unwrap();
        let request = root.join("request"); let zone = root.join("zone"); let paths = zone_paths();
        with_op_log(&git, &common, |log| {
            log.recover().unwrap();
            folders::make_zone_folder_waiting(&setup(&git, &zone), log, "core", &paths, Some(&base), wuji_types::LockWait { bound: Duration::ZERO, notify: &|_, _| {} }).unwrap();
            log.recover().unwrap();
            folders::make_request_folder_waiting(&setup(&git, &request), log, "core", "task", &paths, wuji_types::LockWait { bound: Duration::ZERO, notify: &|_, _| {} }).unwrap();
        });
        let init_args = configure_main(&git);
        Self { root, git, common, request, zone, base, init_args, _owned: owned, tmp: OwnDir::new() }
    }
    pub fn command(&self, cwd: &Path, args: &[&str]) -> Command {
        let mut c = Command::new(env!("CARGO_BIN_EXE_ccwuji"));
        c.current_dir(cwd).env_clear().envs(CHILD_ENV)
            .env("PATH", std::env::var_os("PATH").unwrap()).env("HOME", &self.root).env("USERPROFILE", &self.root).env("TMPDIR", &self.tmp.0)
            .env("TMP", &self.tmp.0).env("TEMP", &self.tmp.0)
            .env("CODETEAM_SESSION", "harness").args(args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
        c
    }
    pub fn app(&self, args: &[&str]) -> Output { self.command(&self.request, args).output().unwrap() }
    pub fn report(&self, args: &[&str], verb: &str, exit: i32, outcome: &str) -> Report { check(self.app(args), verb, exit, outcome) }
    pub fn configure(&self, config: &Config) { write_fixture_config(self.git.repo(), config).unwrap(); }
    pub fn status(&self) -> Report { crate::json::read(self.app(&["--json", "status"]), "status", 0) }
    pub fn last_move(&self) -> wuji_types::ValuedRecord {
        with_store(&self.common, |store| oplog::read_valued_log_in(store).unwrap().records.into_iter().rev().find(|r| {
            r.record.phase == wuji_types::OpPhase::Done && r.record.moves.iter().any(|m| m.refname == REQUEST)
        }).expect("a real request move in this fixture"))
    }
    pub fn local(&self) -> Git { Git::new(self.request.clone()) }
    pub fn head(&self) -> Oid { self.git.read_ref(REQUEST).unwrap().unwrap() }
    pub fn records(&self) -> Vec<wuji_types::OpRecord> {
        with_store(&self.common, |store| oplog::read_op_log_in(store).unwrap().records)
    }
    pub fn log(&self) -> Option<Vec<u8>> { fs::read(oplog_files::oplog_path(&self.common)).ok() }
    pub fn lock_path(&self) -> PathBuf { self.common.join("wuji/locks/join-core.lock") }
    pub fn write(&self, path: &str, bytes: &[u8]) { write(&self.request, path, bytes); }
    pub fn blob(&self, object: &Oid, path: &str) -> Vec<u8> { raw(&self.git, &["show", &format!("{object}:{path}")]) }
    pub fn save_topic(&self) -> Oid {
        self.write("src/file", b"topic work\n"); self.report(&["--json", "save", "Save topic"], "save", 0, "saved"); self.head()
    }
    pub fn advance_zone(&self, conflict: bool) -> Oid {
        let edits: &[(&str, &[u8])] = if conflict { &[("src/file", b"zone work\n")] } else { &[("src/upstream", b"upstream work\n")] };
        let next = self.commit(&self.base, edits, "zone advanced\n");
        raw(&self.git, &["update-ref", ZONE, next.as_str()]); next
    }
    pub fn commit(&self, parent: &Oid, edits: &[(&str, &[u8])], message: &str) -> Oid {
        let repo = self.git.repo();
        let index = RawGitOpts { env: vec![("GIT_INDEX_FILE".into(), self.common.join("validation-oracle-index").into())], ..Default::default() };
        raw_git(repo, &["read-tree", parent.as_str()], &index);
        for (path, bytes) in edits {
            let id = oid(&raw_git(repo, &["hash-object", "-w", "--stdin"], &stdin(bytes)).stdout);
            raw_git(repo, &["update-index", "--add", "--cacheinfo", "100644", id.as_str(), path], &index);
        }
        let tree = oid(&raw_git(repo, &["write-tree"], &index).stdout);
        oid(&raw_git(repo, &["commit-tree", tree.as_str(), "-p", parent.as_str()], &stdin(message.as_bytes())).stdout)
    }
    pub fn pending_rebase(&self) -> (Oid, Oid, Oid) {
        let old = self.save_topic(); let zone = self.advance_zone(false);
        let answer = with_op_log(&self.git, &self.common, |log| log.with_lock(&LockName::Join("core".into()), "validation-setup-rebase", || {
            log.recover().map_err(|stop| wuji_types::JoinRunError::Oplog(stop.error))?;
            join::join_settling(
                &self.git,
                log,
                &System,
                &self.request,
                "core",
                REQUEST,
                "core/task",
                &wuji_types::Receipts(&|_: &Path| false),
            )
            .map(|s| s.answer)
        }));
        let answer = match answer { Ok(a) => a, Err(HeldLockError::Work(e)) => panic!("setup rebase: {e:?}"), Err(e) => panic!("setup lock: {e:?}") };
        let wuji_types::JoinAnswer::Rebased { from, to, folder_tree: None, .. } = answer else { panic!("expected plain rebase") };
        assert_eq!(from, old); assert!(!self.request.join("src/upstream").exists());
        (old, to, zone)
    }
    pub fn observe(&self) -> (Vec<u8>, Vec<u8>, Option<Vec<u8>>, Vec<u8>) {
        (raw(&self.git, &["for-each-ref", "--format=%(refname) %(objectname)"]),
         raw(&self.local(), &["ls-files", "--stage", "-z"]), self.log(), fs::read(self.request.join("src/file")).unwrap())
    }
}
