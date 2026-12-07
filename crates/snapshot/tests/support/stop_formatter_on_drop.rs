use oplog::{KillPidProbe, PidProbe};
use std::{fs, path::PathBuf, process::Command};

/// Best-effort fixture cleanup if incorrect code returns without killing its still-live formatter.
pub struct StopFormatterOnDrop { pub pid_file: PathBuf }
impl Drop for StopFormatterOnDrop {
    fn drop(&mut self) {
        let Some(pid) = fs::read_to_string(&self.pid_file).ok().and_then(|s| s.trim().parse::<u32>().ok()) else { return; };
        if pid != std::process::id() && KillPidProbe.pid_alive(pid) {
            let _ = Command::new("kill").args(["-KILL", &pid.to_string()]).status();
        }
    }
}
