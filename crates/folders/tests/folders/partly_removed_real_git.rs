// codechi:test zit
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use folders::FolderSetup;
use gitio::Git;
use oplog_memory::LogMemory;
use wuji_api::{GitRepo, LogOps};
use wuji_system::System;
use wuji_types::{FolderError, HeldLockError, LockName, OpPhase, OpResult, SweepEstimate};

use super::maintenance_support::ACTOR;

struct TempRepo(PathBuf);

impl Drop for TempRepo {
    fn drop(&mut self) {
        let _ = fs::set_permissions(self.0.join("parent"), fs::Permissions::from_mode(0o755));
        let _ = fs::set_permissions(self.0.join("parent/removable/kit/zone"), fs::Permissions::from_mode(0o755));
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn git_command(repo: &Path, args: &[&str]) -> Vec<u8> {
    let output = Command::new("git").current_dir(repo).args(args).output().unwrap();
    assert!(output.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
    output.stdout
}

#[test]
fn partly_removed_real_git_preserves_refs_and_reports_remaining_entries() {
    let name = format!("wuji-partly-removed-{}-{}", std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos());
    let path = std::env::temp_dir().join(name);
    fs::create_dir(&path).unwrap();
    let mut base = TempRepo(path);
    base.0 = fs::canonicalize(&base.0).unwrap();
    let repo = base.0.join("repo");
    fs::create_dir(&repo).unwrap();
    git_command(&repo, &["init", "-q"]);
    fs::create_dir_all(repo.join("kit/zone")).unwrap();
    fs::create_dir_all(repo.join("kit/dependency")).unwrap();
    for (path, contents) in [("Cargo.toml", "root\n"), ("README", "root\n"),
        ("kit/zone/file", "zone\n"), ("kit/dependency/file", "dependency\n")] {
        fs::write(repo.join(path), contents).unwrap();
    }
    git_command(&repo, &["add", "."]);
    git_command(&repo, &["-c", "user.name=Test", "-c", "user.email=test@example.com", "commit", "-qm", "fixture"]);
    git_command(&repo, &["update-ref", "refs/heads/zone/red", "HEAD"]);
    let parent = base.0.join("parent");
    fs::create_dir(&parent).unwrap();
    let folder = parent.join("removable");
    let git = Git::new(&repo);
    let log = LogMemory::new(&git);
    let setup = FolderSetup {
        git: &git, path: folder.clone(), floor_bytes: 0,
        sweep: SweepEstimate { bytes: 0, reason: None }, fs: &System, actor: ACTOR.into(),
    };
    folders::make_request_folder_waiting(&setup, &log, "red", "one", &["kit/zone".into()], crate::FOLDERS_WAIT).unwrap();
    git_command(&repo, &["update-ref", "refs/wuji/snap/red/one", "HEAD"]);
    let admin = git.git_dir(&folder).unwrap();
    let before = git_command(&repo, &["for-each-ref", "--format=%(refname) %(objectname)"]);
    fs::set_permissions(folder.join("kit/zone"), fs::Permissions::from_mode(0o555)).unwrap();
    fs::set_permissions(&parent, fs::Permissions::from_mode(0o555)).unwrap();
    let result = log.with_lock_waiting(&LockName::Folders, "maintenance-integration", Duration::ZERO, || {
        log.recover().map_err(|stopped| FolderError::Oplog(stopped.error))?;
        folders::remove_set_aside(&git, &log, &System, &folder, true, &[], None,
            &|_: &Path| false, Some("refs/heads/zone/red"), ACTOR, crate::FOLDERS_WAIT)
    });
    let error = match result {
        Err(HeldLockError::Work(error)) => error,
        other => panic!("expected removal refusal: {other:?}"),
    };
    let FolderError::PartlyRemoved { path, left } = error else { panic!("expected PartlyRemoved: {error:?}") };
    assert_eq!(path, folder);
    let mut on_disk: Vec<PathBuf> =
        fs::read_dir(&folder).unwrap().map(|entry| PathBuf::from(entry.unwrap().file_name())).collect();
    on_disk.sort();
    assert_eq!(left, on_disk);
    assert!(left.contains(&PathBuf::from("kit")), "{left:?}");
    assert!(fs::symlink_metadata(&admin).is_err());
    assert_eq!(git_command(&repo, &["for-each-ref", "--format=%(refname) %(objectname)"]), before);
    let records = log.read_op_log().unwrap().records;
    let last = records.last().unwrap();
    assert_eq!(last.phase, OpPhase::Failed);
    assert!(matches!(&last.result, Some(OpResult::StepRefused { why }) if why.contains("was partly removed")));
}
