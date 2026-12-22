use std::fs;
use std::io;

use super::io_error::io_error;
use super::orders::orders;
use super::predecessor::predecessor;
use super::read_lock_file::read_lock_file;
use super::ticket::Ticket;
use super::ticket_path::ticket_path;
use super::{LockError, PidProbe};

impl Ticket {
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
