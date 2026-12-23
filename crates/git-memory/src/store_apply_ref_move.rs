use crate::{ref_move::RefMove, store::Store};

impl Store {
    pub(crate) fn apply_ref_move(&mut self, method: &str) {
        let Some(i) = self.ref_moves.iter().position(|m| m.method == method) else { return };
        if self.ref_moves[i].skip > 0 {
            self.ref_moves[i].skip -= 1;
            return;
        }
        let RefMove { refname, to, .. } = self.ref_moves.remove(i);
        match to {
            Some(id) => {
                self.refs.insert(refname, id);
            }
            None => {
                self.refs.remove(&refname);
            }
        }
    }
}
