// codechi:test zut
use std::ffi::OsString;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::Duration;
use system_memory::{Answer, Memory};
use wuji_api::contract::{FileSystemOwner, RunnerOwner};
use wuji_api::{FileSystem, Runner};

struct Owner {
    memory: Memory,
    root: PathBuf,
}

fn fresh() -> Owner {
    let memory = Memory::new();
    let root = PathBuf::from(if cfg!(windows) { r"C:\root" } else { "/root" });
    memory.create_dir_all(&root).unwrap();
    Owner { memory, root }
}

impl FileSystemOwner for Owner {
    fn file_system(&self) -> &dyn FileSystem {
        &self.memory
    }

    fn root(&self) -> &Path {
        &self.root
    }

    fn make_link(&self, target: &Path, link: &Path) {
        self.memory.make_link(target, link);
    }

    fn clones(&self) -> bool {
        true
    }

    fn set_mtime(&self, path: &Path, secs: u64) {
        self.memory.set_mtime(path, secs);
    }

    fn make_unreadable(&self, path: &Path) -> bool {
        self.memory.fail_entry_at(path, ErrorKind::PermissionDenied);
        true
    }
}

impl RunnerOwner for Owner {
    fn runner(&self) -> &dyn Runner {
        &self.memory
    }

    fn folder(&self) -> &Path {
        &self.root
    }

    fn exits_with(&self, code: i32, stderr: &str) -> (PathBuf, Vec<OsString>) {
        let program = self.root.join(format!("exit-{code}"));
        self.memory.set_answer(&program, Answer::Exited {
            code: Some(code), stderr: stderr.as_bytes().to_vec(),
        });
        (program, Vec::new())
    }

    fn runs_past(&self, _limit: Duration) -> (PathBuf, Vec<OsString>) {
        let program = self.root.join("timeout");
        self.memory.set_answer(&program, Answer::TimedOut { stderr: Vec::new() });
        (program, Vec::new())
    }

    fn sleeps_then_marks(&self, _secs: u64, _marker: &Path) -> (PathBuf, Vec<OsString>) {
        let program = self.root.join("sleeper");
        self.memory.set_answer(&program, Answer::Exited { code: Some(0), stderr: Vec::new() });
        (program, Vec::new())
    }

    fn exits_with_input(&self) -> (PathBuf, Vec<OsString>) {
        self.exits_with(7, "")
    }

    #[cfg(unix)]
    fn ends_by_signal(&self, signal: i32) -> (PathBuf, Vec<OsString>) {
        let program = self.root.join(format!("signal-{signal}"));
        self.memory.set_answer(&program, Answer::Signal(signal));
        (program, Vec::new())
    }
}

wuji_api::contract_cases!(file_system, fresh);
wuji_api::contract_cases!(runner, fresh);
