// codechi:test rit
//! A formatter that exits within its limit is reaped and listed Formatted; stderr past the pipe and the cap is drained
//! and only the first 4096 bytes reported. No elapsed-time assertions; no background children or process groups.
use crate::support::{assert_snapshot_written, blob, formatter_pid, formatter_script, write, Fixture, StopFormatterOnDrop};
use oplog::{KillPidProbe, PidProbe};
use snapshot::{snapshot_folder_formatted, FormatterResult, DEFAULT_SIZE_CAP};
use std::{fs, path::PathBuf};

#[test]
fn normal_formatter_exits_within_its_limit_and_is_reaped_without_timeout_result() {
    // Joins migrated required timeout -> real successful formatter -> normal wait/reap -> formatted snapshot/log.
    let f = Fixture::new(&[]);
    write(&f.repo.path, "root.txt", b"normal formatter input\n");
    let (formatter, trace) = formatter_script(&f, b"printf '%s\\n' \"$$\" >\"$trace.pid\"\nfor path in \"$@\"; do printf 'normal formatted output\\n' >\"$path\"; done\n");
    let _cleanup = StopFormatterOnDrop { pid_file: trace.with_extension("pid") };
    let saved = snapshot_folder_formatted(&f.repo.path, &f.target, &[], DEFAULT_SIZE_CAP, Some(&formatter)).unwrap();
    assert_snapshot_written(&f, &saved, &f.head);
    assert_eq!(saved.formatted.as_ref().unwrap().result, FormatterResult::Formatted);
    assert_eq!(saved.formatted.as_ref().unwrap().paths, vec![PathBuf::from("root.txt")]);
    let pid = formatter_pid(&trace.with_extension("pid"));
    assert_ne!(pid, std::process::id());
    assert_eq!(KillPidProbe.pid_state(pid), oplog::PidState::Dead, "normal formatter {pid} was not reaped");
    assert_eq!(blob(&f.git, &saved.tree, "root.txt"), b"normal formatted output\n");
    assert_eq!(fs::read(trace.with_extension("count")).unwrap(), b"run\n");
}

#[test]
fn stderr_larger_than_pipe_and_cap_is_drained_but_only_first_4096_bytes_are_reported() {
    // Joins real pipe backpressure -> capped concurrent drain -> Failed exit/stderr -> snapshot still written/logged.
    let f = Fixture::new(&[]);
    write(&f.repo.path, "root.txt", b"save after noisy failure\n");
    let (formatter, trace) = formatter_script(&f, b"cat \"$trace.payload\" >&2\nexit 1\n");
    let mut payload = vec![b'A'; 4096];
    payload.extend(vec![b'B'; 256 * 1024]);
    fs::write(trace.with_extension("payload"), payload).unwrap();
    let saved = snapshot_folder_formatted(&f.repo.path, &f.target, &[], DEFAULT_SIZE_CAP, Some(&formatter)).unwrap();
    assert_snapshot_written(&f, &saved, &f.head);
    assert_eq!(saved.formatted.as_ref().unwrap().result, FormatterResult::Failed { code: Some(1), stderr: "A".repeat(4096) });
    assert_eq!(blob(&f.git, &saved.tree, "root.txt"), b"save after noisy failure\n");
    assert_eq!(fs::read(trace.with_extension("count")).unwrap(), b"run\n");
}
