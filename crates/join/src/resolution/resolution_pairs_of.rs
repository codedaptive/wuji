//! resolution_pairs_of: the one decode of a resolve op's `resolution <key>` values into ResolutionPairs, used by
//! put_back_resolutions before it puts anything back and by check_restore_join_state's record step, so undo's
//! pre-check refuses exactly what the put back would. resolution_pairs_of_tests covers it.

use crate::resolution::decode_resolution_value::decode_resolution_value;
use crate::resolution::resolution_pair::ResolutionPair;
use wuji_types::{JoinRunError, ValuedRecord};

/// The pairs `op`'s resolution values decode to, in their order; values of other names are skipped. The first
/// resolution value that does not decode is RecordedStateCorrupt with `op`'s id and decode_resolution_value's reason.
pub(crate) fn resolution_pairs_of(op: &ValuedRecord) -> Result<Vec<ResolutionPair>, JoinRunError> {
    op.values
        .iter()
        .filter_map(|(name, value)| decode_resolution_value(name, value))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|reason| JoinRunError::RecordedStateCorrupt { op_id: op.record.op_id.clone(), reason })
}
