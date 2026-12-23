use wuji_api::OplogStore;
use std::io;


use super::io_error::io_error;
use super::next_ticket_order::next_ticket_order;
use super::orders::orders;
use super::ticket::Ticket;
use super::ticket_path::ticket_path;
use super::write_new_lock_file::write_new_lock_file;
use wuji_types::LockName;
use super::{lock_path_in, LockError, LockRecord};

impl<'a> Ticket<'a> {
    pub(super) fn enter(store: OplogStore<'a>, name: &LockName, me: &LockRecord) -> Result<Self, LockError> {
        let lock = lock_path_in(store, name)?;
        let waiting = orders(store.locks, &lock)?;
        let mut nonce = [0; 16];
        store.entropy.fill(&mut nonce).map_err(|e| io_error(&lock, e))?;
        let order = next_ticket_order(&waiting, nonce)
            .ok_or_else(|| io_error(&lock, io::Error::other("ticket overflow")))?;
        let path = ticket_path(&lock, order);
        if !write_new_lock_file(store.locks, &path, me)? {
            return Err(io_error(&path, io::ErrorKind::AlreadyExists.into()));
        }
        Ok(Self { files: store.locks, lock, order })
    }
}
