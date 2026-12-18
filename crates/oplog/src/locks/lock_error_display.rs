//! How a lock refusal reads: every refusal names its holder, path, zone or reason, and says what to do; a refusal
//! that removed dead takeover guards on the way also names each one, since a refused take of `oplog` cannot log
//! them (SPEC-oplog WO-oplog-5).

use std::fmt;

use super::{LockError, LockRecord};

/// "pid P on host H for op K since S (unix seconds)": the holder as each refusal over a held lock names it.
fn holder_text(holder: &LockRecord) -> String {
    format!(
        "pid {} on host {} for op {} since {} (unix seconds)",
        holder.pid, holder.host, holder.key, holder.since
    )
}

/// "; removed dead takeover guards on the way: G1, G2": each guard removed, in order, as holder_text names it;
/// empty when none was removed, so a refusal that removed none reads as it always has.
fn removed_text(removed_guards: &[LockRecord]) -> String {
    if removed_guards.is_empty() {
        return String::new();
    }
    let guards: Vec<String> = removed_guards.iter().map(holder_text).collect();
    format!("; removed dead takeover guards on the way: {}", guards.join(", "))
}

impl fmt::Display for LockError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LockError::Held { path, holder, removed_guards } => write!(
                f,
                "{} is held by {}; wait for it to finish{}",
                path.display(),
                holder_text(holder),
                removed_text(removed_guards)
            ),
            LockError::TakeoverInProgress { path, holder, removed_guards } => write!(
                f,
                "takeover guard {} is held by {}: a takeover is running or crashed; \
                 if no takeover is running, remove {} by hand{}",
                path.display(),
                holder_text(holder),
                path.display(),
                removed_text(removed_guards)
            ),
            LockError::NotOurs {
                path,
                holder: Some(holder),
            } => write!(
                f,
                "{} is not ours to release: it is held by {}; leave it, its holder releases it",
                path.display(),
                holder_text(holder)
            ),
            LockError::NotOurs { path, holder: None } => {
                write!(f, "{} is not ours to release: no lock file, so nothing to release", path.display())
            }
            LockError::Contended { path, removed_guards } => write!(
                f,
                "{} changed hands repeatedly while acquiring; try again{}",
                path.display(),
                removed_text(removed_guards)
            ),
            LockError::BadName(name) => write!(
                f,
                "bad lock name {name:?}: a zone is 1 to 100 ASCII letters, digits, '-', '_' or '.', \
                 not starting with '.'; a folder id is 1 to 100 ASCII bytes, not '.' or '..', with no \
                 '/', '\\' or control character"
            ),
            LockError::BadRecord(reason) => write!(f, "lock record refused: {reason}; fix the host or op key given to the lock"),
            LockError::Malformed {
                path: Some(path),
                reason,
                removed_guards,
            } => write!(
                f,
                "{} is not a lock record ({reason}); check no Wuji process holds it, then remove it by hand{}",
                path.display(),
                removed_text(removed_guards)
            ),
            LockError::Malformed { path: None, reason, removed_guards } => write!(
                f,
                "lock record is malformed: {reason}; Wuji did not write this text, so check what did{}",
                removed_text(removed_guards)
            ),
            #[cfg(unix)]
            LockError::HostUnknown(reason) => write!(
                f,
                "cannot read this host's name: {reason}; check that this machine's host name is set \
                 (gethostname gave no clean name)"
            ),
            #[cfg(not(unix))]
            LockError::HostUnknown(reason) => write!(
                f,
                "cannot read this host's name: {reason}; check that %SystemRoot%\\System32\\hostname.exe runs \
                 on this machine"
            ),
            LockError::Io { path, source, removed_guards } => write!(
                f,
                "{}: {source}; check that path's folder and its permissions, then run again{}",
                path.display(),
                removed_text(removed_guards)
            ),
        }
    }
}
