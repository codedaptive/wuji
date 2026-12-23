use crate::{ref_move::RefMove, GitMemory};
use wuji_types::Oid;

impl GitMemory {
    pub fn move_ref_before(&self, method: &str, skip: usize, refname: &str, to: Option<Oid>) {
        self.lock().ref_moves.push(RefMove { method: method.to_owned(), skip, refname: refname.to_owned(), to });
    }
}
