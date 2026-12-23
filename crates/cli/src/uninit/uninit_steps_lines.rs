use super::{set_aside_line, UninitRemoval};

pub fn uninit_steps_lines(removal: &UninitRemoval, tail: &str) -> Vec<String> {
    let mut lines = vec![format!(
        "removed the guard's {} hooks, {} folders, {} branches and {} hidden refs{tail}",
        removal.hooks.len(), removal.folders.len(), removal.branches.len(), removal.refs.len()
    )];
    lines.extend(removal.guard_line.iter().cloned());
    lines.extend(removal.set_aside_left.iter().map(set_aside_line));
    lines
}
