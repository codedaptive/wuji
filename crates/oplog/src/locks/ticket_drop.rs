use std::fs;

use super::ticket::Ticket;
use super::ticket_path::ticket_path;

impl Drop for Ticket {
    fn drop(&mut self) {
        let _ = fs::remove_file(ticket_path(&self.lock, self.order));
    }
}
