use super::decide_formatter_end::decide_formatter_end;
use super::decide_formatter_wait::decide_formatter_wait;
#[cfg(unix)]
use super::{decide_group_kill::decide_group_kill, kill_process_group::kill_process_group};
#[cfg(windows)]
use super::{decide_job_end::decide_job_end, job::Job};
use super::formatter_end::FormatterEnd;
use super::kept_bytes::kept_bytes;
use super::peek_leader_exit::peek_leader_exit;
use super::leader_state::LeaderState;
use super::read_capped::read_capped;
use std::ffi::OsString;
use std::io;
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use wuji_types::ChildExit;

const POLL_INTERVAL: Duration = Duration::from_millis(10);

pub(crate) fn run_child(
    program: &Path,
    argv: &[OsString],
    folder: &Path,
    limit: Duration,
) -> io::Result<ChildExit> {
    let mut command = Command::new(program);
    command.args(argv).current_dir(folder).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::piped());
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    #[cfg(not(windows))]
    let mut child = command.spawn()?;
    #[cfg(unix)]
    let pid = child.id();
    #[cfg(windows)]
    let (mut child, job) = Job::start(&mut command)?;
    let start = Instant::now();
    let kept = Arc::new(Mutex::new(Vec::new()));
    let pipe = child.stderr.take();
    let reader = {
        let kept = Arc::clone(&kept);
        thread::spawn(move || pipe.map_or(Ok(()), |pipe| read_capped(pipe, &kept)))
    };
    let mut status = None;
    let mut group_killed = false;
    loop {
        let leader = observe_leader(&mut child, &mut status).inspect_err(|_| {
            let _ = child.kill();
            let _ = child.wait();
        })?;
        let step = decide_formatter_wait(start.elapsed(), limit, leader == LeaderState::Reaped && reader.is_finished());
        #[cfg(unix)]
        if decide_group_kill(leader, group_killed, step) {
            let _ = kill_process_group(pid);
            group_killed = true;
        }
        #[cfg(windows)]
        if decide_job_end(leader, group_killed, step) {
            job.terminate();
            group_killed = true;
        }
        if leader == LeaderState::ExitedUnreaped {
            status = Some(child.wait()?);
        }
        match (decide_formatter_end(step, status.is_some()), status) {
            (None, _) => thread::sleep(POLL_INTERVAL),
            (Some(FormatterEnd::Exited), Some(exit)) => {
                reader.join().map_err(|_| io::Error::other("the formatter's stderr reader panicked"))??;
                return Ok(ChildExit::Exited { code: exit.code(), stderr: kept_bytes(&kept) });
            }
            (Some(FormatterEnd::ExitedPipeHeld), Some(exit)) => {
                return Ok(ChildExit::Exited { code: exit.code(), stderr: kept_bytes(&kept) });
            }
            (Some(_), _) => {
                let _ = child.kill();
                child.wait()?;
                return Ok(ChildExit::TimedOut { limit, stderr: kept_bytes(&kept) });
            }
        }
    }
}

fn observe_leader(child: &mut Child, status: &mut Option<ExitStatus>) -> io::Result<LeaderState> {
    if status.is_some() {
        return Ok(LeaderState::Reaped);
    }
    match peek_leader_exit(child.id())? {
        Some(true) => Ok(LeaderState::ExitedUnreaped),
        Some(false) => Ok(LeaderState::Running),
        None => {
            *status = child.try_wait()?;
            Ok(if status.is_some() { LeaderState::Reaped } else { LeaderState::Running })
        }
    }
}
