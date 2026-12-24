use wuji_types::{GitError, Oid};

use super::CulpritError;

#[derive(Debug)]
pub enum BisectError {
    OriginMissing { refname: String },
    NotOnOrigin { failed: Oid, origin_branch: String },
    OffTheLine { last_pass: Oid, failed: Oid },
    ProbeCouldNotRun { commit: Oid, error: String },
    Git(GitError),
    Culprit(CulpritError),
}
