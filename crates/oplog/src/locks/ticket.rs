//! FIFO admission to the existing join and folders locks. A ticket is an ordinary, atomically
//! published lock record. Only the front of the queue attempts the real lock, including takeover.
//! A published ticket stays visible until acquisition, timeout or error. A later arrival therefore
//! chooses a larger number. Concurrent registrations can pick the same number; the nonce breaks
//! ties and makes stale-ticket removal safe even when the numbers start over in an empty queue.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::read_lock_file::read_lock_file;
use super::write_new_lock_file::write_new_lock_file;
use super::{decide_lock_staleness, lock_path, LockError, LockName, LockRecord, LockStaleness, PidProbe};

type Order = (u64, u128);

pub(super) struct Ticket {
    lock: PathBuf,
    order: Order,
}

impl Ticket {
    pub(super) fn enter(common: &Path, name: &LockName, me: &LockRecord) -> Result<Self, LockError> {
        let lock = lock_path(common, name)?;
        let dir = lock.parent().unwrap();
        fs::create_dir_all(dir).map_err(|e| io_error(dir, e))?;
        let last = orders(&lock)?.into_iter().map(|(n, _)| n).max().unwrap_or(0);
        let next = last
            .checked_add(1)
            .ok_or_else(|| io_error(&lock, io::Error::other("ticket overflow")))?;
        let mut nonce = [0; 16];
        getrandom::fill(&mut nonce).map_err(|e| io_error(&lock, e.into()))?;
        let order = (next, u128::from_be_bytes(nonce));
        let path = ticket_path(&lock, order);
        if !write_new_lock_file(&path, me)? {
            return Err(io_error(&path, io::ErrorKind::AlreadyExists.into()));
        }
        Ok(Self { lock, order })
    }

    pub(super) fn check(&self, host: &str, probe: &dyn PidProbe) -> Result<(), LockError> {
        let first = predecessor(
            self.order,
            orders(&self.lock)?,
            host,
            probe,
            |order| read_lock_file(&ticket_path(&self.lock, order)),
            |order| {
                let path = ticket_path(&self.lock, order);
                match fs::remove_file(&path) {
                    Ok(()) => Ok(()),
                    Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
                    Err(e) => Err(io_error(&path, e)),
                }
            },
        )?;
        if let Some(first) = first {
            // Prefer the current owner for diagnostics. In the release/acquire gap the
            // earlier waiter owns the next turn, even if it hasn't woken up yet.
            let holder = read_lock_file(&self.lock)?.unwrap_or(first);
            return Err(LockError::Held {
                path: self.lock.clone(),
                holder,
                removed_guards: vec![],
            });
        }
        Ok(())
    }
}

/// Ignore later arrivals, cancelled tickets and crash debris. A foreign host remains live.
pub(super) fn predecessor(
    mine: Order,
    mut queue: Vec<Order>,
    host: &str,
    probe: &dyn PidProbe,
    mut read: impl FnMut(Order) -> Result<Option<LockRecord>, LockError>,
    mut remove: impl FnMut(Order) -> Result<(), LockError>,
) -> Result<Option<LockRecord>, LockError> {
    queue.sort_unstable();
    for order in queue.into_iter().take_while(|order| *order < mine) {
        let Some(first) = read(order)? else { continue };
        if decide_lock_staleness(&first, host, probe.pid_state(first.pid)) == LockStaleness::Held {
            return Ok(Some(first));
        }
        remove(order)?;
    }
    Ok(None)
}

impl Drop for Ticket {
    fn drop(&mut self) {
        let _ = fs::remove_file(ticket_path(&self.lock, self.order));
    }
}

fn ticket_path(lock: &Path, (number, nonce): Order) -> PathBuf {
    lock.with_added_extension(format!("wait-{number}-{nonce:032x}"))
}

fn orders(lock: &Path) -> Result<Vec<Order>, LockError> {
    let dir = lock.parent().unwrap();
    let name = lock.file_name().unwrap().to_string_lossy();
    let mut orders = Vec::new();
    for entry in fs::read_dir(dir).map_err(|e| io_error(dir, e))? {
        let file = entry.map_err(|e| io_error(dir, e))?.file_name();
        let Some((prefix, id)) = file.to_str().and_then(|s| s.rsplit_once(".wait-")) else {
            continue;
        };
        if !prefix.eq_ignore_ascii_case(&name) {
            continue;
        }
        let Some((n, nonce)) = id.split_once('-') else { continue };
        if nonce.len() != 32 {
            continue;
        } // includes private .tmp files
        let (Ok(n), Ok(nonce)) = (n.parse(), u128::from_str_radix(nonce, 16)) else {
            continue;
        };
        // Resolve through our spelling, so case variants share turns only on case-folding volumes.
        if prefix == name
            || ticket_path(lock, (n, nonce))
                .try_exists()
                .map_err(|e| io_error(lock, e))?
        {
            orders.push((n, nonce));
        }
    }
    Ok(orders)
}

fn io_error(path: &Path, source: io::Error) -> LockError {
    LockError::Io {
        path: path.to_owned(),
        source,
        removed_guards: vec![],
    }
}
