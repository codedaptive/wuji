use crate::folder_head::FolderHead;
use wuji_types::{NestedPin, Oid};

#[derive(Clone, Debug)]
pub(crate) struct FolderState {
    pub admin: Option<String>,
    pub head: FolderHead,
    pub index: Option<Oid>,
    pub sparse: Option<Vec<String>>,
    pub ignored: Vec<String>,
    pub unmerged: Vec<String>,
    pub pins: Vec<NestedPin>,
}
