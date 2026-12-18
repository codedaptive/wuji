use crate::{impl_git_refs::full_ref, store::Store};
use std::collections::BTreeSet;
use wuji_types::{GitError, Oid, OperationLabel, RefUpdate, UpdateRefsOutcome};

impl Store {
    pub(crate) fn apply_refs(
        &mut self, updates: &[RefUpdate], label: Option<&OperationLabel>,
    ) -> Result<UpdateRefsOutcome, GitError> {
        let mut seen = BTreeSet::new();
        for update in updates {
            let name = &update.refname;
            full_ref(name)?;
            if !seen.insert(name) {
                return Err(GitError::refusal(vec![], format!("repeated ref: {name}")));
            }
            if zero(&update.new) && expected(update).is_none() {
                return Err(GitError::refusal(vec![], format!("nothing to delete: {name} must not exist")));
            }
        }
        for update in updates {
            if self.refs.get(&update.refname) != expected(update) {
                return Ok(UpdateRefsOutcome::Stale { refname: update.refname.clone() });
            }
            if !zero(&update.new) {
                self.object(&update.new).map_err(|error| GitError { code: Some(128), ..error })?;
            }
        }
        for update in updates {
            if zero(&update.new) {
                self.refs.remove(&update.refname);
            } else {
                self.refs.insert(update.refname.clone(), update.new.clone());
            }
        }
        self.record_label(label);
        Ok(UpdateRefsOutcome::Updated)
    }
}

fn zero(id: &Oid) -> bool {
    id.as_str().bytes().all(|b| b == b'0')
}

fn expected(update: &RefUpdate) -> Option<&Oid> {
    update.old.as_ref().filter(|id| !zero(id))
}
