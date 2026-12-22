use std::fs;
use std::io;
use std::path::Path;

use super::io_error::io_error;
use super::next_ticket_order::next_ticket_order;
use super::orders::orders;
use super::ticket::Ticket;
use super::ticket_path::ticket_path;
use super::write_new_lock_file::write_new_lock_file;
use super::{lock_path, LockError, LockName, LockRecord};

impl Ticket {
    pub(super) fn enter(common: &Path, name: &LockName, me: &LockRecord) -> Result<Self, LockError> {
        let lock = lock_path(common, name)?;
        let dir = lock
            .parent()
            .ok_or_else(|| io_error(&lock, io::Error::other("lock path has no parent")))?;
        fs::create_dir_all(dir).map_err(|e| io_error(dir, e))?;
        let waiting = orders(&lock)?;
        let mut nonce = [0; 16];
        getrandom::fill(&mut nonce).map_err(|e| io_error(&lock, e.into()))?;
        let order = next_ticket_order(&waiting, nonce)
            .ok_or_else(|| io_error(&lock, io::Error::other("ticket overflow")))?;
        let path = ticket_path(&lock, order);
        if !write_new_lock_file(&path, me)? {
            return Err(io_error(&path, io::ErrorKind::AlreadyExists.into()));
        }
        Ok(Self { lock, order })
    }
}
