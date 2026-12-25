use super::file_name::file_name;
use super::orders::orders;
use super::predecessor::predecessor;
use super::read_lock_file::read_lock_file;
use super::ticket::Ticket;
use super::ticket_path::ticket_path;
use wuji_api::PidProbe;
use wuji_types::LockError;

impl Ticket<'_> {
    pub(super) fn check(&self, host: &str, probe: &dyn PidProbe) -> Result<(), LockError> {
        let first = predecessor(
            self.order,
            orders(self.files, &self.lock)?,
            host,
            probe,
            |order| read_lock_file(self.files, &ticket_path(&self.lock, order)),
            |order| self.files.remove(file_name(&ticket_path(&self.lock, order))?).map(|_| ()),
        )?;
        if first.is_none() {
            return Ok(());
        }
        let path = self.lock.clone();
        Err(match read_lock_file(self.files, &path)? {
            Some(holder) => LockError::Held { path, holder, removed_guards: vec![] },
            None => LockError::Contended { path, removed_guards: vec![] },
        })
    }
}
