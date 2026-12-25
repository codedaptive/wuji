//! Git::object_bytes: the bytes of stored objects. It asks ccvcslib's question 14 (`stored_contents`) in the
//! repository and answers what it answers. It only asks git, so it has no unit tests; its integration test
//! (tests/typed/object_bytes.rs) reaches it.

use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::Git;
use ccvcslib::{GitVcs, Vcs};
use wuji_types::{GitError, Oid};

impl Git {
    /// The bytes of the object each of `ids` names, in the order given, a repeated id answered each time it appears.
    /// No ids is an empty answer and runs nothing; an id with no stored object is an error.
    pub fn object_bytes(&self, ids: &[Oid]) -> Result<Vec<Vec<u8>>, GitError> {
        let texts: Vec<String> = ids.iter().map(|id| id.as_str().to_string()).collect();
        GitVcs::default().stored_contents(&self.repo, &texts).map_err(git_error_from_vcs_error)
    }
}
