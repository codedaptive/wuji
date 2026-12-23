use crate::folder_head::FolderHead;
use wuji_types::Oid;

#[derive(Clone, Debug)]
pub(crate) struct FolderState {
    pub head: FolderHead,
    pub index: Option<Oid>,
    pub sparse: Option<Vec<String>>,
}
