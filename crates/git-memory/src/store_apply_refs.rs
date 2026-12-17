use crate::{impl_git_refs::full_ref, store::Store};
use std::collections::BTreeSet;
use wuji_types::{GitError, OperationLabel, RefUpdate, UpdateRefsOutcome};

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
            if self.refs.get(name) != update.old.as_ref() {
                return Ok(UpdateRefsOutcome::Stale { refname: name.clone() });
            }
        }
        for update in updates {
            if update.new.as_str().bytes().all(|b| b == b'0') {
                self.refs.remove(&update.refname);
            } else {
                self.refs.insert(update.refname.clone(), update.new.clone());
            }
        }
        self.record_label(label);
        Ok(UpdateRefsOutcome::Updated)
    }
}
