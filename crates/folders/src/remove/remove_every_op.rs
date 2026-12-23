//! remove_every_op: the oplog op that removes one folder for remove_every_folder, moving no ref.

use std::path::Path;

use wuji_types::Op;

/// Kind "folder-remove", key "folders:remove-every:<path>@<op_id>", reason "remove folder <path>", no moves: the op
/// journals one folder's teardown, and cli deletes the refs later in one transaction. The op id in the key makes each
/// key unique, so apply never answers Repeated. The caller supplies `op_id` and `at` (unix seconds), so this stays
/// pure.
pub(crate) fn remove_every_op(op_id: String, actor: String, at: u64, path: &Path) -> Op {
    Op {
        key: format!("folders:remove-every:{}@{op_id}", path.display()),
        op_id,
        kind: "folder-remove".to_string(),
        actor,
        reason: format!("remove folder {}", path.display()),
        at,
        moves: Vec::new(),
    }
}
