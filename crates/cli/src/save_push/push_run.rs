use wuji_types::Oid;

use crate::join::PendingMove;
use crate::save::SavedLocal;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PushRun {
    pub local: Option<SavedLocal>,
    pub finished: Option<PendingMove>,
    pub checkout: Option<String>,
    pub remote: String,
    pub refname: String,
    pub tip: Oid,
    pub unsaved: Vec<String>,
}
