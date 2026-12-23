use std::path::Path;

use wuji_api::{FileSystem, LogOps};
use wuji_types::{Op, ProtectedRef, ValuedOutcome};

use super::{step_why, teardown_values, SetAside, Teardown};
use crate::make::{folder_id, with_folder_locks, FolderError, LockWait};

type TearStep<'a, G> = &'a dyn Fn(&G, &dyn FileSystem, &Path, &str, &str, &[Teardown]) -> Result<Vec<SetAside>, FolderError>;

#[allow(clippy::too_many_arguments)]
pub(crate) fn apply_teardown_with<G: ?Sized, L: LogOps>(
    git: &G,
    log: &L,
    fs: &dyn FileSystem,
    common: &Path,
    op: &Op,
    protected: &[ProtectedRef],
    folders: &[Teardown],
    extra: &[(String, String)],
    tear: TearStep<'_, G>,
    wait: LockWait<'_>,
) -> Result<(ValuedOutcome, Vec<SetAside>), FolderError> {
    let ids = folders.iter().map(|t| folder_id(&t.admin_dir)).collect::<Result<Vec<_>, _>>()?;
    with_folder_locks(
        log,
        &ids,
        &format!("folder:teardown:{}", op.key),
        wait,
        || {
            let mut refused: Option<FolderError> = None;
            let mut set_aside = Vec::new();
            let mut values = teardown_values(folders);
            values.extend_from_slice(extra);
            match log.apply_protected_with_step(op, protected, &values, || {
                match tear(git, fs, common, &op.op_id, &op.key, folders) {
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
