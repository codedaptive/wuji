use std::path::Path;

use gitio::Git;
use oplog::{apply_protected_with_step, Op, ProtectedRef, ValuedOutcome};

use super::{step_why, teardown_values, SetAside, Teardown};
use crate::make::FolderError;

type TearStep<'a> = &'a dyn Fn(&Git, &Path, &str, &str, &[Teardown]) -> Result<Vec<SetAside>, FolderError>;

pub(crate) fn apply_teardown_with(
    git: &Git,
    common: &Path,
    op: &Op,
    protected: &[ProtectedRef],
    folders: &[Teardown],
    extra: &[(String, String)],
    tear: TearStep<'_>,
) -> Result<(ValuedOutcome, Vec<SetAside>), FolderError> {
    let mut refused: Option<FolderError> = None;
    let mut set_aside = Vec::new();
    let mut values = teardown_values(folders);
    values.extend_from_slice(extra);
    match apply_protected_with_step(git, common, op, protected, &values, || {
        match tear(git, common, &op.op_id, &op.key, folders) {
            Ok(done) => {
                set_aside = done;
                Ok(())
            }
            Err(e) => {
                let why = step_why(&e);
                refused = Some(e);
                Err(why)
            }
        }
    }) {
        Ok(valued) => Ok((valued, set_aside)),
        Err(e) => Err(refused.take().unwrap_or(FolderError::Oplog(e))),
    }
}
