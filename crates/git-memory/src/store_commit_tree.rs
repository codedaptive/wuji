use crate::{object::Object, store::Store};
use wuji_types::{CommitInfo, GitError, Oid, Person};

impl Store {
    pub(crate) fn commit_tree(
        &mut self, tree: &Oid, parents: &[Oid], message: &str,
        author: Option<&Person>, committer: Option<&Person>,
    ) -> Result<Oid, GitError> {
        if message.contains('\0') {
            return Err(GitError::refusal(vec![], "message contains NUL"));
        }
        if !matches!(self.object(tree)?, Object::Tree(_)) {
            return Err(GitError::refusal(vec![], format!("not a tree: {tree}")));
        }
        for parent in parents {
            self.commit_info(parent)?;
        }
        let info = CommitInfo {
            tree: tree.clone(), parents: parents.to_vec(),
            author: author.cloned().unwrap_or_else(identity), message: message.into(),
        };
        self.insert(Object::Commit(info, committer.cloned().unwrap_or_else(identity)))
    }
}

fn identity() -> Person {
    Person {
        name: "git-memory".into(), email: "git-memory@example.invalid".into(), date: Some("0 +0000".into()),
    }
}
