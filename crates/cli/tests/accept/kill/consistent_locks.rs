use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use super::{common_dir, lock_pid};
use crate::world::World;

pub fn consistent_locks(world: &World) -> (bool, String) {
    let folder = common_dir(world).join("wuji").join("locks");
    let entries = match fs::read_dir(&folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return (true, "no locks folder".to_string()),
        Err(error) => return (false, format!("{} could not be listed: {error}", folder.display())),
    };
    let mut held = false;
    let mut seen = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let text = match fs::read_to_string(entry.path()) {
            Ok(text) => text,
            Err(error) if error.kind() == ErrorKind::NotFound => continue,
            Err(error) => {
                held = true;
                seen.push(format!("{name}: unreadable: {error}"));
                continue;
            }
        };
        let Some(pid) = lock_pid(&text) else {
            held = true;
            seen.push(format!("{name}: no pid recorded"));
            continue;
        };
        let alive = pid_alive(world, pid);
        held |= alive;
        seen.push(format!("{name}: pid {pid} {}", if alive { "alive" } else { "not alive" }));
    }
    let saw = if seen.is_empty() { "the locks folder is empty".to_string() } else { seen.join(", ") };
    (!held, saw)
}

#[cfg(unix)]
fn pid_alive(world: &World, pid: u32) -> bool {
    world
        .command(Path::new("sh"), &world.root)
        .args(["-c", "kill -0 \"$0\" 2>/dev/null", &pid.to_string()])
        .output()
        .is_ok_and(|output| output.status.success())
}

#[cfg(not(unix))]
fn pid_alive(world: &World, pid: u32) -> bool {
    let Ok(output) = world
        .command(Path::new("tasklist"), &world.root)
        .args(["/FI", &format!("PID eq {pid}"), "/FO", "CSV", "/NH"])
        .output()
    else {
        return true;
    };
    if !output.status.success() {
        return true;
    }
    let quoted = format!("\"{pid}\"");
    let listed = String::from_utf8_lossy(&output.stdout);
    listed.lines().any(|line| line.split(',').any(|field| field.trim() == quoted))
}
