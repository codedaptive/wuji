use super::file_name::file_name;
use super::judged_lock::JudgedLock;
use super::lock_file_kind::LockFileKind;
use super::lock_member_kind::lock_member_kind;
use super::order::Order;
use super::predecessor::predecessor;
use super::read_lock_file::read_lock_file;
use super::ticket_order::ticket_order;
use wuji_types::{LockError, LockRecord};
use super::{decide_lock_staleness, takeover_guard_path, LockStaleness};
use std::path::Path;
use wuji_api::OplogStore;

pub(super) fn judge_lock(
    store: OplogStore<'_>, path: &Path, host: &str, ignore: Option<&str>,
) -> Result<JudgedLock, LockError> {
    let files = store.locks;
    let name = file_name(path)?;
    let listed = files.list()?;
    let mut dead = Vec::new();
    let mut guard_path = takeover_guard_path(path);
    let mut reaps = Vec::new();
    let mut tickets = Vec::new();
    for file in listed.iter().filter(|file| ignore != Some(file.as_str())) {
        match lock_member_kind(files, &listed, file, name)? {
            Some(LockFileKind::Takeover) => guard_path = files.path(file),
            Some(LockFileKind::Reap) => reaps.push(file.as_str()),
            Some(LockFileKind::Ticket) => tickets.push(file.as_str()),
            Some(LockFileKind::Lock) | None => (),
        }
    }
    inspect(store, host, path, LockFileKind::Lock, path, &mut dead)?;
    let guard = if Some(file_name(&guard_path)?) == ignore {
        None
    } else {
        inspect(store, host, &guard_path, LockFileKind::Takeover, path, &mut dead)?
    };
    for file in reaps {
        inspect(store, host, &files.path(file), LockFileKind::Reap, path, &mut dead)?;
    }
    judge_tickets(store, path, host, &tickets, &mut dead)?;
    for file in tickets {
        if !dead.iter().any(|(n, _)| n == file) {
            inspect(store, host, &files.path(file), LockFileKind::Ticket, path, &mut dead)?;
        }
    }
    dead.sort_unstable_by(|a, b| a.0.cmp(&b.0));
    Ok(JudgedLock { path: path.to_owned(), guard, dead })
}

fn judge_tickets(
    store: OplogStore<'_>, path: &Path, host: &str, tickets: &[&str],
    dead: &mut Vec<(String, LockRecord)>,
) -> Result<(), LockError> {
    let files = store.locks;
    let mut unread: Vec<(Order, &str)> = tickets.iter()
        .filter_map(|file| Some((ticket_order(file)?, *file))).collect();
    let queue = unread.iter().map(|(order, _)| *order).collect();
    let mut seen = Vec::new();
    let live = predecessor(
        (u64::MAX, u128::MAX), queue, host, store.pids,
        |order| {
            let Some(at) = unread.iter().position(|(next, _)| *next == order) else { return Ok(None) };
            let (_, file) = unread.remove(at);
            let record = read_lock_file(files, &files.path(file))?;
            seen.extend(record.iter().map(|record| (file.to_owned(), record.clone())));
            Ok(record)
        },
        |_| Ok(()),
    )?;
    if let Some(holder) = live {
        return Err(LockError::Held { path: path.to_owned(), holder, removed_guards: vec![] });
    }
    dead.extend(seen);
    Ok(())
}

fn inspect(
    store: OplogStore<'_>, host: &str, target: &Path, kind: LockFileKind,
    lock: &Path, dead: &mut Vec<(String, LockRecord)>,
) -> Result<Option<LockRecord>, LockError> {
    let Some(holder) = read_lock_file(store.locks, target)? else { return Ok(None) };
    if decide_lock_staleness(&holder, host, store.pids.pid_state(holder.pid)) == LockStaleness::Held {
        return Err(match kind {
            LockFileKind::Takeover => {
                LockError::TakeoverInProgress { path: target.to_owned(), holder, removed_guards: vec![] }
            }
            _ => LockError::Held { path: lock.to_owned(), holder, removed_guards: vec![] },
        });
    }
    dead.push((file_name(target)?.to_owned(), holder.clone()));
    Ok(Some(holder))
}
