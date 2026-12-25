#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HistoryFilter {
    Ref(String),
    Key(String),
    Actor(String),
}
