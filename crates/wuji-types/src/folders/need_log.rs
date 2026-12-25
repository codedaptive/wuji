use super::NeedRecord;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct NeedLog {
    pub records: Vec<NeedRecord>,
    pub unreadable: usize,
}
