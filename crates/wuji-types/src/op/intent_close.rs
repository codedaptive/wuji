use crate::Oid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IntentClose {
    Done,
    Failed { refs: Vec<(String, Option<Oid>)> },
}
