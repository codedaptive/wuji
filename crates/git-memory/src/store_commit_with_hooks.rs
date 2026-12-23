use crate::store::Store;
use wuji_types::{GitError, HookedCommitOutcome, Oid, Person};

impl Store {
    pub(crate) fn commit_with_hooks(
        &mut self, tree: &Oid, parents: &[Oid], message: &str, author: Option<&Person>, committer: Option<&Person>,
    ) -> Result<HookedCommitOutcome, GitError> {
        Ok(HookedCommitOutcome::Committed {
            commit: self.commit_tree(tree, parents, message, author, committer)?,
            message: message.to_string(),
        })
    }
}
