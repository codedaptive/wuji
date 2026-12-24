use crate::after_publish::{
    changed_record, current_zone_records, record_moves, replay_records, zone_move_op, ZoneReplayState,
    ZoneResolveError,
};
use std::path::Path;
use wuji_api::{GitRefs, LogOps};
use wuji_types::{ApplyOutcome, Oid};

pub(crate) fn move_resolved_zone<G: ?Sized + GitRefs, L: ?Sized + LogOps>(
    git: &G,
    log: &L,
    state: &ZoneReplayState,
    new_tip: &Oid,
    state_path: &Path,
    actor: &str,
) -> Result<(), ZoneResolveError> {
    let pause = &state.pause;
    let records = current_zone_records(git, &pause.zone).map_err(ZoneResolveError::Git)?;
    if let Some((refname, expected, actual)) = changed_record(&pause.deletes, &records) {
        return Err(ZoneResolveError::StateStale { state: state_path.to_path_buf(), refname, expected, actual });
    }
    let zone_ref = format!("refs/heads/zone/{}", pause.zone);
    let moves = record_moves(pause.deletes.clone(), replay_records(&pause.zone, &pause.mapped, &records));
    let op = zone_move_op(&zone_ref, &pause.tip, new_tip, moves, log.new_op_id(), actor, log.unix_now());
    match log.apply(&op).map_err(ZoneResolveError::Oplog)? {
        ApplyOutcome::Done(_) => Ok(()),
        ApplyOutcome::Failed(record) | ApplyOutcome::Repeated(record) => Err(ZoneResolveError::Op(record)),
    }
}
