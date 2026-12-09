//! put_back_resolutions: undo's one call that puts the remembered-resolutions store back as it was before a resolve
//! op (SPEC-join WO-join-5). No unit test: it reads, writes and removes real files; decide_put_back_tests covers the
//! decision, and the integration tests in tests/resolution/put_back.rs cover it: an entry absent before, one holding
//! a previous blob, one written since, a second call, and two keys from two resolve rounds.

use crate::decide_put_back::decide_put_back;
use crate::decode_resolution_value::decode_resolution_value;
use crate::put_back_step::PutBackStep;
use crate::read_resolution::read_resolution;
use crate::resolution_path::resolution_path;
use crate::write_resolution::write_resolution;
use crate::{JoinRunError, ResolutionsPutBack};
use gitio::Git;
use oplog::ValuedRecord;
use std::io::ErrorKind;

/// Puts back each key `op`'s resolution values name, in their order, as decide_put_back decides: a key holding its
/// after is set to its before, or its entry removed when before is none (an entry already gone counts as removed);
/// a key holding anything else is kept. Every value is decoded before anything is read: one that does not decode is
/// RecordedStateCorrupt and nothing is written. An op with no resolution values puts nothing back and runs no git.
/// It takes no lock and does not check the op's kind: the caller holds join-<zone> and passes the op it undoes.
/// A failed write or removal is StateWrite naming the path that failed; the keys before it are already put back.
pub fn put_back_resolutions(git: &Git, op: &ValuedRecord) -> Result<ResolutionsPutBack, JoinRunError> {
    let pairs = op
        .values
        .iter()
        .filter_map(|(name, value)| decode_resolution_value(name, value))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|reason| JoinRunError::RecordedStateCorrupt { op_id: op.record.op_id.clone(), reason })?;
    let mut answer = ResolutionsPutBack::default();
    if pairs.is_empty() {
        return Ok(answer);
    }
    let common = git.common_dir().map_err(JoinRunError::Git)?;
    for pair in pairs {
        match decide_put_back(&pair, read_resolution(&common, &pair.key).as_ref()) {
            PutBackStep::SetTo(before) => {
                write_resolution(&common, &pair.key, &before)?;
                answer.put_back.push(pair.key);
            }
            PutBackStep::Remove => {
                let path = resolution_path(&common, &pair.key);
                match std::fs::remove_file(&path) {
                    Err(source) if source.kind() != ErrorKind::NotFound => {
                        return Err(JoinRunError::StateWrite { path, source })
                    }
                    _ => answer.put_back.push(pair.key),
                }
            }
            PutBackStep::Kept => answer.kept.push(pair.key),
            PutBackStep::Back => {}
        }
    }
    Ok(answer)
}
