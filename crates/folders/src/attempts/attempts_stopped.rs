use crate::make::FolderError;

#[derive(Debug)]
pub struct AttemptsStopped {
    pub refusal: FolderError,
    pub checkouts: Vec<(u32, FolderError)>,
}
