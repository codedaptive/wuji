use std::fs;
use std::io;
use std::path::Path;

use super::io_error::io_error;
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
}
