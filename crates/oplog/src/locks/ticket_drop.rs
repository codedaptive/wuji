use super::file_name::file_name;

use super::ticket::Ticket;
use super::ticket_path::ticket_path;

impl Drop for Ticket<'_> {
    fn drop(&mut self) {
        if let Ok(name) = file_name(&ticket_path(&self.lock, self.order)) {
            let _ = self.files.remove(name);
        }
    }
}
