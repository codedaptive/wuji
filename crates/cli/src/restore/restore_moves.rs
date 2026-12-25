use gitio::Git;
use wuji_api::{check_restore_ref_names, read_ref_value, LogOps};
use wuji_types::{find_local_done_in, plan_restore, OpRecord, OplogError, RefMove};

use crate::local_valued_records;

pub fn restore_moves<L: LogOps>(
    git: &Git,
    log: &L,
    key: &str,
    op_id: &str,
    refs: &[String],
) -> Result<(Vec<RefMove>, bool), OplogError> {
    let marked = log.read_marked_log()?.records;
    if let Some(done) = find_local_done_in(&marked, key) {
        return Ok((done.record.moves.clone(), true));
    }
    check_restore_ref_names(git, refs)?;
    let current = refs
        .iter()
        .map(|refname| Ok((refname.clone(), read_ref_value(git, refname)?)))
        .collect::<Result<Vec<_>, OplogError>>()?;
    let records: Vec<OpRecord> = local_valued_records(&marked).into_iter().map(|valued| valued.record).collect();
    Ok((plan_restore(&records, op_id, &current)?, false))
}
