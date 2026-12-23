use super::Fixture;
use wuji_api::LogOps;
use wuji_types::OpRecord;

pub fn op_records(f: &Fixture) -> Vec<OpRecord> {
    f.log.read_op_log().unwrap().records
}
