use wuji_types::CheckoutRecord;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CheckoutRead {
    pub record: CheckoutRecord,
    pub volume: Option<u64>,
}
