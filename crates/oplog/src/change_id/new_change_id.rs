use wuji_types::{ChangeId, ChangeIdError};
use super::new_change_id_in;

pub fn new_change_id() -> Result<ChangeId, ChangeIdError> {
    new_change_id_in(oplog_files::Files::at(std::path::Path::new("")).store())
}
