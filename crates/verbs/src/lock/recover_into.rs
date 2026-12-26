use wuji_api::LogOps;
use wuji_types::OpRecord;

use super::oplog_report;
use crate::report::Report;

pub fn recover_into<L: LogOps>(log: &L, recovered: &mut Vec<OpRecord>, verb: &str) -> Result<(), Report> {
    match log.recover() {
        Ok(records) => {
            *recovered = records;
            Ok(())
        }
        Err(stop) => {
            *recovered = stop.closed;
            Err(oplog_report(verb, &stop.error))
        }
    }
}
