// codechi:test zit
use crate::support::{script, Fixture, FormatterConfig};
use oplog_files::KillPidProbe;
use wuji_api::PidProbe;
use std::{fs::{self, OpenOptions}, io::Write, path::{Path, PathBuf}, process::Command, sync::mpsc, thread, time::Duration};

#[test]
fn fifo_formatter_timeout_is_reported_and_save_still_commits_work_then_reaps_formatter() {
    let f = Fixture::new(); let fifo = f.common.join("formatter-blocked"); make_fifos(std::slice::from_ref(&fifo));
    let fired = f.common.join("timeout-guard-fired"); let mut guard = FifoGuard::new(vec![fifo.clone()], fired.clone());
    let pid_file = f.common.join("formatter.pid"); let _cleanup = StopPid(pid_file.clone()); let program = f.common.join("timeout.sh");
    script(&program, b"#!/bin/sh\nset -eu\nprintf '%s' \"$$\" >\"$1\"\nprintf 'blocked formatter\\n' >&2\nexec /bin/cat \"$2\"\n");
    let mut config = f.init_args.clone(); config.formatter = Some(FormatterConfig {
        command: vec![program.to_str().unwrap().into(), pid_file.to_str().unwrap().into(), fifo.to_str().unwrap().into()], timeout_seconds: 2 }); f.configure(&config);
    f.write("src/file", b"work saved after timeout\n");
    let report = f.report(&["--json", "save", "Save despite formatter timeout"], "save", 0, "saved"); guard.disarm();
    assert!(report.lines().contains("timeout of 2 s and was stopped")); assert!(!fired.exists(), "guard released a stuck process instead of product timeout");
    let pid = fs::read_to_string(pid_file).unwrap().parse().unwrap();
    assert_eq!(KillPidProbe.pid_state(pid), wuji_types::PidState::Dead, "formatter must be dead AND reaped");
    assert_eq!(f.blob(&f.head(), "src/file"), b"work saved after timeout\n"); assert!(!f.lock_path().exists());
}

fn make_fifos(paths: &[PathBuf]) {
    let result = Command::new("mkfifo").args(paths).output().unwrap(); assert!(result.status.success(), "{result:?}");
}
fn release_fifo(path: &Path, bytes: &[u8]) {
    if let Ok(mut fifo) = OpenOptions::new().read(true).write(true).open(path) { let _ = fifo.write_all(bytes); }
}
struct FifoGuard { cancel: Option<mpsc::Sender<()>>, thread: Option<thread::JoinHandle<()>>, fifos: Vec<PathBuf> }
impl FifoGuard {
    fn new(fifos: Vec<PathBuf>, marker: PathBuf) -> Self {
        let (send, recv) = mpsc::channel(); let paths = fifos.clone();
        let job = thread::spawn(move || { if recv.recv_timeout(Duration::from_secs(30)).is_err() {
            fs::write(marker, b"failure guard released FIFO\n").unwrap(); for path in paths { release_fifo(&path, b"WATCHDOG\n"); }
        } });
        Self { cancel: Some(send), thread: Some(job), fifos }
    }
    /// Ends the watch over the blocked window; the join lets a timer that already fired finish its marker first.
    fn disarm(&mut self) {
        if let Some(send) = self.cancel.take() { let _ = send.send(()); }
        if let Some(job) = self.thread.take() { let _ = job.join(); }
    }
}
impl Drop for FifoGuard { fn drop(&mut self) {
    for path in &self.fifos { release_fifo(path, b"STOP\n"); }
    self.disarm();
} }
struct StopPid(PathBuf);
impl Drop for StopPid { fn drop(&mut self) {
    if let Some(pid) = fs::read_to_string(&self.0).ok().and_then(|s| s.parse::<u32>().ok()) {
        if pid != std::process::id() && KillPidProbe.pid_alive(pid) { let _ = Command::new("kill").args(["-KILL", &pid.to_string()]).status(); }
    }
} }
