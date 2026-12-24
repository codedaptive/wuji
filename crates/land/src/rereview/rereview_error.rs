use wuji_types::{ChangeId, GitError, Oid, WujiTrailerError};

#[derive(Debug)]
pub enum RereviewError {
    Git(GitError),
    Trailers(WujiTrailerError),
    NotSameChange { reviewed: Oid, reviewed_id: Option<ChangeId>, new: Oid, new_id: Option<ChangeId> },
    NoParent { commit: Oid },
}
