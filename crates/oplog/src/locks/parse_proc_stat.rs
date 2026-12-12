//! Linux /proc/<pid>/stat. The parenthesized name can contain spaces, ')' and non-UTF-8 bytes.

use super::PidState;

/// Field 3 is the process state. Field 22 counts clock ticks from boot to process start.
pub(super) fn parse_proc_stat(stat: &[u8], pid: u32) -> Option<PidState> {
    let prefix = stat.strip_prefix(pid.to_string().as_bytes())?.strip_prefix(b" (")?;
    let end = prefix.iter().rposition(|&b| b == b')')?;
    let tail = &prefix[end + 1..];
    let mut fields = tail.strip_prefix(b" ")?.split(|&b| b == b' ');
    let state = fields.next()?;
    if state == b"Z" {
        return Some(PidState::Zombie);
    }
    if !matches!(state, [b'R' | b'S' | b'D' | b'T' | b't' | b'X' | b'x' | b'K' | b'W' | b'P' | b'I']) {
        return None;
    }
    let start = std::str::from_utf8(fields.nth(18)?).ok()?.trim_end().parse().ok()?;
    Some(PidState::Alive(Some(start)))
}
