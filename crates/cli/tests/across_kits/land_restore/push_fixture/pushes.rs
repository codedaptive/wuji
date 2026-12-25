use super::Prepared;
use wuji_types::MarkedRecord;

impl Prepared {
    pub fn pushes(&self) -> Vec<MarkedRecord> {
        crate::support::with_store(&self.f.common, oplog::read_marked_log_in).unwrap().records.into_iter()
            .filter(|m| m.record.kind == "publish-push").collect()
    }
}
