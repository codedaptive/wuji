use wuji_types::{GitError, OplogError};

use crate::release::policy::PolicyRefusal;

#[derive(Debug)]
pub enum ReleaseError {
    Git(GitError),
    Oplog(OplogError),
    Policy(PolicyRefusal),
    RefMissing { refname: String },
}
