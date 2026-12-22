use super::{new_change_id_in, ChangeId, ChangeIdError};

pub fn new_change_id() -> Result<ChangeId, ChangeIdError> {
    new_change_id_in(oplog_files::Files::at(std::path::Path::new("")).store())
}
