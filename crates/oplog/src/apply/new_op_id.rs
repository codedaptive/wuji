pub fn new_op_id() -> String {
    super::new_op_id_in(oplog_files::Files::at(std::path::Path::new("")).store())
}
