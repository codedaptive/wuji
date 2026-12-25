use wuji_types::HeldLockError;
use crate::LockRequest;

pub fn with_lock_notifying<T, E>(
    request: LockRequest<'_>,
    notify: impl FnOnce(&wuji_types::LockRecord),
    work: impl FnOnce() -> Result<T, E>,
) -> Result<T, HeldLockError<E>> {
    super::with_lock_notifying_in(wuji_api::OplogStore { pids: request.pids, ..oplog_files::Files::at(request.common).store() }, request.name, request.key, request.wait, notify, work)
}
