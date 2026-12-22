use wuji_types::Oid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IntentClose {
    Done,
    Failed { refs: Vec<(String, Option<Oid>)> },
}
