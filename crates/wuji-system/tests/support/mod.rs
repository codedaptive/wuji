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
    #[cfg(windows)]
    detached: std::cell::Cell<bool>,
}

impl Owner {
    pub fn fresh() -> Self {
        let mut random = [0; 16];
        getrandom::fill(&mut random).unwrap();
        let root = std::env::temp_dir().join(format!("wuji-system-{:032x}", u128::from_le_bytes(random)));
        fs::create_dir(&root).unwrap();
        Self {
            root,
            system: System,
            #[cfg(windows)]
            detached: std::cell::Cell::new(false),
        }
    }
}

impl Drop for Owner {
    fn drop(&mut self) {
        #[cfg(unix)]
        restore_access(&self.root);
        #[cfg(windows)]
        if self.detached.get() {
            for _ in 0..100 {
                if fs::remove_dir_all(&self.root).is_ok() {
                    return;
                }
                std::thread::sleep(Duration::from_millis(50));
            }
        }
        let removed = fs::remove_dir_all(&self.root);
        if !std::thread::panicking() {
            removed.unwrap();
        }
    }
}

#[cfg(unix)]
fn restore_access(dir: &Path) {
    use std::os::unix::fs::PermissionsExt;

    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        if !entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            continue;
        }
        let path = entry.path();
        if let Ok(metadata) = fs::symlink_metadata(&path) {
            let mode = metadata.permissions().mode();
            if mode & 0o700 != 0o700 {
                let _ = fs::set_permissions(&path, fs::Permissions::from_mode(mode | 0o700));
            }
        }
        restore_access(&path);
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

    #[cfg(unix)]
    fn make_unreadable(&self, path: &Path) -> bool {
        use std::os::unix::fs::PermissionsExt;

        let permissions = fs::metadata(path).unwrap().permissions();
        fs::set_permissions(path, fs::Permissions::from_mode(0o000)).unwrap();
        if fs::read_dir(path).is_ok() {
            fs::set_permissions(path, permissions).unwrap();
            return false;
        }
        true
    }

    #[cfg(windows)]
    fn make_unreadable(&self, _path: &Path) -> bool {
        false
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

    #[cfg(unix)]
    fn sleeps_then_marks(&self, secs: u64, marker: &Path) -> (PathBuf, Vec<OsString>) {
        let (program, mut argv) = shell(format!("sleep {secs}; : > \"$0\"").into());
        argv.push(marker.as_os_str().to_owned());
        (program, argv)
    }

    #[cfg(windows)]
    fn sleeps_then_marks(&self, secs: u64, marker: &Path) -> (PathBuf, Vec<OsString>) {
        self.detached.set(true);
        let script = format!(
            "[Environment]::CurrentDirectory = [IO.Path]::GetTempPath(); \
             Start-Sleep -Seconds {secs}; New-Item -ItemType File -Path '{}'",
            marker.to_str().unwrap().replace('\'', "''"),
        );
        shell(script.into())
    }

    fn exits_with_input(&self) -> (PathBuf, Vec<OsString>) {
        #[cfg(unix)]
        let script = "read n; exit \"$n\"";
        #[cfg(windows)]
        let script = "exit ([int][Console]::In.ReadLine())";
        shell(script.into())
    }

    #[cfg(unix)]
    fn ends_by_signal(&self, signal: i32) -> (PathBuf, Vec<OsString>) {
        shell(format!("kill -{signal} $$").into())
    }

    fn runs_past(&self, _limit: Duration) -> (PathBuf, Vec<OsString>) {
        #[cfg(unix)]
        let script = "sleep 30";
        #[cfg(windows)]
        let script = "Start-Sleep -Seconds 30";
        shell(script.into())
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
