use wuji_types::GitError;

use crate::change_id::ChangeIdError;

#[derive(Debug)]
pub enum WujiTrailerError {
    Git(GitError),
    ChangeId(ChangeIdError),
}
