// codechi:test zit
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};
use wuji_api::contract::{FileSystemOwner, RunnerOwner};
use wuji_system::System;

pub struct Owner {
    pub root: PathBuf,
    pub system: System,
}

impl Owner {
    pub fn fresh() -> Self {
        let mut random = [0; 16];
        getrandom::fill(&mut random).unwrap();
        let root = std::env::temp_dir().join(format!("wuji-system-{:032x}", u128::from_le_bytes(random)));
        fs::create_dir(&root).unwrap();
        Self { root, system: System }
    }
}

impl Drop for Owner {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.root).unwrap();
    }
}

impl FileSystemOwner for Owner {
    fn file_system(&self) -> &dyn wuji_api::FileSystem {
        &self.system
    }

    fn root(&self) -> &Path {
        &self.root
    }

    fn make_link(&self, target: &Path, link: &Path) {
        #[cfg(unix)]
        std::os::unix::fs::symlink(target, link).unwrap();
        #[cfg(windows)]
        if link.parent().unwrap().join(target).is_dir() {
            std::os::windows::fs::symlink_dir(target, link).unwrap();
        } else {
            std::os::windows::fs::symlink_file(target, link).unwrap();
        }
    }

    fn clones(&self) -> bool {
        cfg!(any(target_os = "macos", windows))
    }

    fn set_mtime(&self, path: &Path, secs: u64) {
        fs::File::options()
            .write(true)
            .open(path)
            .unwrap()
            .set_modified(UNIX_EPOCH + Duration::from_secs(secs))
            .unwrap();
    }
}

impl RunnerOwner for Owner {
    fn runner(&self) -> &dyn wuji_api::Runner {
        &self.system
    }

    fn folder(&self) -> &Path {
        &self.root
    }

    fn exits_with(&self, code: i32, stderr: &str) -> (PathBuf, Vec<OsString>) {
        #[cfg(unix)]
        let script = format!("printf '%s' '{}' >&2; exit {code}", stderr.replace('\'', "'\\''"));
        #[cfg(windows)]
        let script = format!("[Console]::Error.Write('{}'); exit {code}", stderr.replace('\'', "''"));
        shell(script.into())
    }

    fn runs_past(&self, _limit: Duration) -> (PathBuf, Vec<OsString>) {
        #[cfg(unix)]
        let script = "sleep 30";
        #[cfg(windows)]
        let script = "Start-Sleep -Seconds 30";
        shell(script.into())
    }
}

#[cfg(windows)]
impl Owner {
    pub fn make_junction(&self, target: &Path, link: &Path) {
        let status = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(link)
            .arg(target)
            .status()
            .unwrap();
        assert!(status.success(), "mklink /J: {status}");
    }
}

#[cfg(unix)]
fn shell(script: OsString) -> (PathBuf, Vec<OsString>) {
    ("/bin/sh".into(), vec!["-c".into(), script])
}

#[cfg(windows)]
fn shell(script: OsString) -> (PathBuf, Vec<OsString>) {
    ("powershell.exe".into(), vec!["-NoProfile".into(), "-Command".into(), script])
}
