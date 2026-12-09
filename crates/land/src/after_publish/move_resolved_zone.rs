//! move_resolved_zone: the one op that moves a resolved zone and its replay records. No unit test: it runs git and
//! writes the op log; changed_record_tests, replay_records_tests and record_moves_tests cover its decisions.
//! tests/after_publish_zit (resolving.rs) covers it:
//! resolve_writes_markers_refuses_them_then_moves_and_records_every_commit reads every move of its op,
//! resolve_two_conflicts_preserves_earlier_resolutions_in_folder_tree the records of both rounds, and
//! resolve_publishing_zone_deletes_consumed_record_in_its_move_op the deletes in the same op.

use crate::after_publish::{
    changed_record, current_zone_records, record_moves, replay_records, zone_move_op, ZoneReplayState,
    ZoneResolveError,
};
use gitio::{Git, Oid};
use oplog::{apply, new_op_id, unix_now, ApplyOutcome};
use std::path::Path;

/// Rereads the zone's records; a record one of the pause's deletes no longer describes is StateStale naming
/// `state_path`, with nothing moved. Otherwise applies one op (zone_move_op) moving `refs/heads/zone/<zone>` from the
/// tip the pause read to `new_tip`, with the pause's deletes and the records a clean replay of the full mapping
/// writes and carries over the records read now (record_moves; the pause's own writes are never added). An apply
/// error is Oplog; Failed or Repeated is Op with its record, nothing moved.
pub(crate) fn move_resolved_zone(
    git: &Git,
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
    let op = zone_move_op(&zone_ref, &pause.tip, new_tip, moves, new_op_id(), actor, unix_now());
    let common = git.common_dir().map_err(ZoneResolveError::Git)?;
    match apply(git, &common, &op).map_err(ZoneResolveError::Oplog)? {
        ApplyOutcome::Done(_) => Ok(()),
        ApplyOutcome::Failed(record) | ApplyOutcome::Repeated(record) => Err(ZoneResolveError::Op(record)),
    }
}
