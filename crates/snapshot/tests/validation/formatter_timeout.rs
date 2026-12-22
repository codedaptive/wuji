// codechi:test rit
//! A formatter blocked on a FIFO at a real 20 s limit is listed TimedOut with its limit and stderr, is killed and
//! reaped, and the snapshot is written.
use crate::support::{assert_snapshot_written, blob, fifo_hang_guard, formatter_pid, write, Fixture, StopFormatterOnDrop};
use oplog::{KillPidProbe, PidProbe};
use snapshot::{snapshot_folder_formatted, Formatter, FormatterResult, DEFAULT_SIZE_CAP};
use std::{fs, path::PathBuf, process::Command, time::Duration};
use testkit::write_git_shim;

#[test]
fn fifo_blocked_formatter_is_timed_out_with_limit_and_stderr_killed_reaped_and_snapshot_logged() {
    // Joins snapshot_folder_formatted -> actual blocked child -> timeout kill/wait -> PID probe -> real gitio/oplog save.
    let f = Fixture::new(&[]);
    write(&f.repo.path, "root.txt", b"save after timeout\n");
    let fifo = f.common.join("never-released-fifo");
    let made = Command::new("mkfifo").arg(&fifo).output().unwrap();
    assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
    let guard_fired = f.common.join("fifo-hang-guard-fired");
    // Allow startup under load to reach the hang; the FIFO, not the clock, holds it.
    let limit = Duration::from_secs(20);
    let _hang_guard = fifo_hang_guard(vec![fifo.clone()], guard_fired.clone(), limit + Duration::from_secs(30));
    let pid_file = f.common.join("timeout-formatter.pid");
    let _cleanup = StopFormatterOnDrop { pid_file: pid_file.clone() };
    let program = f.common.join("block-on-fifo.sh");
    // exec retains the recorded PID. No child/grandchild is left holding stderr: cat itself blocks
    // opening a FIFO with no writer until the product kills it, rather than a fixture sleeping on a clock.
    write_git_shim(&program, b"#!/bin/sh\nset -eu\nprintf '%s\\n' \"$$\" >\"$1\"\nprintf 'formatter stalled on FIFO\\n' >&2\nexec /bin/cat \"$2\"\n").unwrap();
    let formatter = Formatter { program, args: vec![pid_file.clone().into_os_string(), fifo.into_os_string(), "--".into()], timeout: limit };
    let index_before = fs::read(f.common.join("index")).unwrap();
    let saved = snapshot_folder_formatted(&f.repo.path, &f.target, &[], DEFAULT_SIZE_CAP, Some(&formatter)).unwrap();
    assert_snapshot_written(&f, &saved, &f.head);
    let run = saved.formatted.as_ref().unwrap();
    assert_eq!(run.program, formatter.program);
    assert_eq!(run.args, formatter.args);
    assert_eq!(run.paths, vec![PathBuf::from("root.txt")]);
    assert!(!guard_fired.exists(), "hang guard had to unblock the FIFO: kill/reap regressed");
    assert_eq!(run.result, FormatterResult::TimedOut { limit, stderr: "formatter stalled on FIFO\n".into() });
    let pid = formatter_pid(&pid_file);
    assert_ne!(pid, std::process::id());
    // kill(pid,0) sees zombies as alive, so absence proves both termination and reaping, not just signal delivery.
    assert_eq!(KillPidProbe.pid_state(pid), oplog::PidState::Dead, "formatter {pid} is still running or unreaped");
    assert_eq!(blob(&f.git, &saved.tree, "root.txt"), b"save after timeout\n");
    assert_eq!(fs::read(f.repo.path.join("root.txt")).unwrap(), b"save after timeout\n");
    assert_eq!(fs::read(f.common.join("index")).unwrap(), index_before);
}
