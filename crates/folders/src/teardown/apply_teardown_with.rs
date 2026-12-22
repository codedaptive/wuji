use std::path::Path;
use std::time::Duration;

use gitio::Git;
use oplog::{apply_protected_with_step, Op, PidProbe, ProtectedRef, ValuedOutcome};

use super::{step_why, teardown_values, SetAside, Teardown};
use crate::make::{folder_id, with_folder_locks, FolderError};

type TearStep<'a> = &'a dyn Fn(&Git, &Path, &str, &str, &[Teardown]) -> Result<Vec<SetAside>, FolderError>;

#[allow(clippy::too_many_arguments)]
pub(crate) fn apply_teardown_with(
    git: &Git,
    common: &Path,
    op: &Op,
    protected: &[ProtectedRef],
    folders: &[Teardown],
    extra: &[(String, String)],
    tear: TearStep<'_>,
    pids: &dyn PidProbe,
    folders_wait: Duration,
) -> Result<(ValuedOutcome, Vec<SetAside>), FolderError> {
    let ids = folders.iter().map(|t| folder_id(&t.admin_dir)).collect::<Result<Vec<_>, _>>()?;
    with_folder_locks(
        git,
        common,
        &ids,
        &format!("folder:teardown:{}", op.key),
        folders_wait,
        pids,
        || {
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
        },
    )
}
