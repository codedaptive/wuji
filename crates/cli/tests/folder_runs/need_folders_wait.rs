// codechi:test zit
use crate::{json::{check, read_allowing_stderr}, need_fixture::Need, observe::before};
use wuji_api::LogOps;
use std::io::{BufRead, BufReader, Read};
use std::process::ChildStderr;
use std::{fs, sync::mpsc, thread, time::Duration};
use wuji_types::LockName;

const BOUND: Duration = Duration::from_secs(10);

fn read_stderr(stderr: ChildStderr) -> (mpsc::Receiver<Vec<u8>>, thread::JoinHandle<Vec<u8>>) {
    let (send, receive) = mpsc::channel();
    let reader = thread::spawn(move || {
        let mut stderr = BufReader::new(stderr);
        let mut line = Vec::new();
        if stderr.read_until(b'\n', &mut line).is_err() || !line.ends_with(b"\n") {
            return line;
        }
        send.send(line).unwrap();
        let mut rest = Vec::new();
        stderr.read_to_end(&mut rest).unwrap();
        rest
    });
    (receive, reader)
}

#[test]
fn need_obeys_folders_wait_bound_on_child_binary() {
    for (bound, exit, outcome) in [("0", 4, "busy"), ("30", 0, "needed")] {
        let n = Need::new();
        crate::support::with_op_log(&n.f.git, &n.f.common, |log| log.recover()).unwrap();
        let old = before(&n.f, &n.folder);
        let holder = wuji_types::LockRecord {
            start: None,
            pid: std::process::id(), host: oplog_files::host_name().unwrap(),
            key: "held-for-need-wait".into(), since: 1700000000,
        };
        let held = crate::support::with_store(&n.f.common, |store| oplog::acquire_lock_in(store, &LockName::Folders, &holder)).unwrap();
        let mut command = n.f.command(&n.folder, &["--json", "need", "sub"]);
        command.env("WUJI_FOLDERS_WAIT_SECS", bound);
        let output = if exit == 4 {
            let output = command.output().unwrap();
            crate::support::release_held_lock(&held).unwrap();
            output
        } else {
            let mut child = command.spawn().unwrap();
            let (lines, reader) = read_stderr(child.stderr.take().unwrap());
            let Ok(mut stderr) = lines.recv_timeout(BOUND) else {
                if let Err(error) = child.kill() {
                    crate::support::release_held_lock(&held).unwrap();
                    panic!("missing folders wait line; kill failed: {error}");
                }
                child.wait().unwrap();
                crate::support::release_held_lock(&held).unwrap();
                let rest = reader.join().unwrap();
                let mut stderr = lines.try_recv().unwrap_or_default();
                stderr.extend(rest);
                panic!("missing folders wait line; stderr: {}", String::from_utf8_lossy(&stderr));
            };
            crate::support::release_held_lock(&held).unwrap();
            let mut output = child.wait_with_output().unwrap();
            stderr.extend(reader.join().unwrap());
            output.stderr = stderr;
            output
        };
        let report = if bound == "0" {
            check(output, "need", exit, outcome)
        } else {
            let stderr = output.stderr.clone();
            assert_eq!(
                stderr,
                format!("waiting for folders held by pid {} on {} for op held-for-need-wait since 1700000000 (unix seconds)\n", holder.pid, holder.host).as_bytes(),
            );
            let report = read_allowing_stderr(output, "need", exit);
            assert_eq!(report.text("outcome"), outcome);
            report
        };
        if exit == 4 {
            assert!(report.lines().contains(&holder.key));
            assert!(report.lines().contains(&holder.pid.to_string()));
            assert_eq!(before(&n.f, &n.folder), old);
            assert!(!n.folder.join("sub/keep").exists());
            assert!(!n.f.lock_path().exists());
        } else {
            assert_eq!(n.paths(), vec!["sub"]);
            assert_eq!(fs::read(n.folder.join("sub/keep")).unwrap(), b"keep\n");
        }
    }
}
