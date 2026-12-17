//! The two tips and retained ref of a completed folder-restart op.

use gitio::Oid;

#[derive(Debug, PartialEq, Eq)]
pub struct Restarted {
    pub old_tip: Oid,
    pub kept_ref: String,
    pub new_base: Oid,
    pub op_id: String,
}
