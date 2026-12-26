use super::{RecordSeed, SeededRecords};
use crate::FolderRecords;

pub trait FolderRecordsOwner {
    type Records<'a>: FolderRecords where Self: 'a;

    fn seeded(&self, seed: &RecordSeed) -> SeededRecords<Self::Records<'_>>;
}
