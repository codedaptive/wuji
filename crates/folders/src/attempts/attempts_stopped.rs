use crate::make::FolderError;

#[derive(Debug)]
pub struct AttemptsStopped {
    pub refusal: Option<FolderError>,
    pub checkouts: Vec<(u32, FolderError)>,
    pub made: u32,
}
