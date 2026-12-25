use super::Prepared;
use wuji_types::MarkedRecord;

impl Prepared {
    pub fn pushes(&self) -> Vec<MarkedRecord> {
        oplog::read_marked_log_in(oplog_files::Files::at(&self.f.common).store()).unwrap().records.into_iter()
            .filter(|m| m.record.kind == "publish-push").collect()
    }
}
