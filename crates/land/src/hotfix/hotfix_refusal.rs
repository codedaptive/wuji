use gitio::PushRefusal;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HotfixRefusal {
    Push(PushRefusal),
    Guard(String),
}
